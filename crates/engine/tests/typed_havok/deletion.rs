//! A destructor can change the stored size before the allocator sees it.
use super::{agent_world, hk_router, object, ret, Diff, Input};
use engine_core::{entry, Ptr};
use engine_typed::havok::{deletion, HAVOK};

const OBJECT_BYTES: u32 = 0x240;
const SIZE: u32 = 4;
const AFTER_DESTRUCTION: u16 = 0x8123;
const ALLOCATOR: u32 = 0x10;

#[derive(Clone, Copy)]
enum Base {
    Body(u32),
    Native,
    Simulation,
    Entity,
    Socket,
    Contact,
    VersionPatchManager,
    DataWorld,
    ResourceHandle,
    ResourceContainer,
    Statistics(u32),
    Listener,
    PairFilter,
    Jump(u32),
}

trait DeletionDiff {
    fn with_delete(self, adjustment: u32, base: Base) -> Self;
}

impl DeletionDiff for Diff {
    fn with_delete(self, adjustment: u32, base: Base) -> Self {
        let diff = match base {
            Base::Simulation | Base::Statistics(_) | Base::PairFilter => {
                self.family(&HAVOK).goes_by_address(&[0x00a2_9680])
            }
            Base::Contact
            | Base::Entity
            | Base::Native
            | Base::VersionPatchManager
            | Base::DataWorld
            | Base::ResourceHandle
            | Base::ResourceContainer
            | Base::Socket
            | Base::Listener => self.family(&HAVOK),
            Base::Jump(target) | Base::Body(target) => self.goes_by_address(&[target, 0x00c8_5750]),
        };
        diff.inputs(&[Input::Of(&[0, 1, 2, 0xffff_ff81])])
            .setup(move |e, c| {
                agent_world(e);
                let router = hk_router(e);
                const FREE: u32 = 0x00ff_ab08;
                let heap = object(e, 8, &[(8, FREE), (0x10, FREE)], &[0]);
                e.register(FREE, |_, _| ret(0));
                e.mem.set_u32(router + ALLOCATOR, heap);
                let this = if matches!(base, Base::Entity) {
                    super::destructible_body(e)
                } else {
                    e.mem.alloc(OBJECT_BYTES)
                };
                e.mem.set_u16(this + SIZE, 0x3456);
                match base {
                    Base::Body(address) => {
                        e.register(address, |e, a| {
                            e.mem.set_u16(a[0] + SIZE, AFTER_DESTRUCTION);
                            ret(0x8910)
                        });
                    }
                    Base::Contact
                    | Base::Entity
                    | Base::Native
                    | Base::Simulation
                    | Base::Socket
                    | Base::VersionPatchManager
                    | Base::DataWorld
                    | Base::ResourceHandle
                    | Base::ResourceContainer
                    | Base::Statistics(_)
                    | Base::Listener
                    | Base::PairFilter => {
                        if matches!(base, Base::DataWorld) {
                            const CLASS_MAP: u32 = 0x10;
                            const HASH_MOD: u32 = 8;
                            e.mem.set_u32(this + CLASS_MAP + HASH_MOD, u32::MAX);
                        }
                        if matches!(base, Base::ResourceHandle | Base::ResourceContainer) {
                            const ARRAY_CAPACITY: u32 = 0x18;
                            const CHILD_CAPACITY: u32 = 0x24;
                            const NOT_OWNED: u32 = 0x8000_0000;
                            e.mem.set_u32(this + ARRAY_CAPACITY, NOT_OWNED);
                            if matches!(base, Base::ResourceContainer) {
                                e.mem.set_u32(this + CHILD_CAPACITY, NOT_OWNED);
                            }
                        }
                        if matches!(base, Base::Simulation) {
                            e.register(0x00fd_f058, |_, _| ret(0));
                            e.register(0x00cb_1a60, |_, _| ret(0));
                            e.mem.set_u32(this + 0x44, u32::MAX);
                        }
                        if matches!(base, Base::Socket) {
                            const SOCKET: u32 = 0x20;
                            const CLOSE: u32 = 0x00fd_f33c;
                            e.mem.set_u32(
                                this + SOCKET,
                                if c.word(0) & 1 == 0 { u32::MAX } else { 0x452 },
                            );
                            e.register(CLOSE, |_, _| ret(0));
                        }
                        if matches!(base, Base::Contact) {
                            const CONTACT_ATOM: u32 = 0x3c;
                            const POINT_COUNT: u32 = 4;
                            const WORLD: u32 = 0xc;
                            const OWNER: u32 = 0x4c;
                            const WORLD_BYTES: u32 = 0x350;
                            const ISLAND_BYTES: u32 = 0x80;
                            const REMOVE: u32 = 0x00d2_7820;

                            let atom = e.mem.alloc(POINT_COUNT + 2);
                            e.mem.set_u32(this + CONTACT_ATOM, atom);
                            e.mem.set_u16(atom + POINT_COUNT, (c.word(0) & 1) as u16);
                            let world = e.mem.alloc(WORLD_BYTES);
                            let owner = e.mem.alloc(ISLAND_BYTES);
                            e.mem.set_u32(this + WORLD, world);
                            e.mem.set_u32(this + OWNER, owner);
                            e.register(REMOVE, |_, _| ret(0));
                        }
                        if matches!(base, Base::VersionPatchManager) {
                            const PATCH_MAP: u32 = 0x18;
                            const HASH_MOD: u32 = 8;
                            e.mem.set_u32(this + PATCH_MAP + HASH_MOD, u32::MAX);
                        }
                        if let Base::Statistics(member) = base {
                            const MAP: u32 = 0x20;
                            const HASH_MOD: u32 = 8;
                            e.mem.set_u32(this + member + MAP + HASH_MOD, u32::MAX);
                        }
                        if matches!(base, Base::PairFilter) {
                            // 00def192 clears the map at +0x30 (00cb1e40): 00cb1e00 marks its
                            // hash mod + 1 slots empty, then the slots go back unless not owned.
                            const MAP: u32 = 0x30;
                            const ELEMENTS: u32 = 4;
                            const HASH_MOD: u32 = 8;
                            const SLOTS: u32 = 2;
                            const SLOT_BYTES: u32 = 0x10;
                            const NOT_OWNED: u32 = 0x8000_0000;
                            let slots = e.mem.alloc(SLOTS * SLOT_BYTES);
                            e.mem.set_u32(this + MAP, slots);
                            e.mem.set_u32(
                                this + MAP + ELEMENTS,
                                if c.word(0) & 1 == 0 { 0 } else { NOT_OWNED },
                            );
                            e.mem.set_u32(this + MAP + HASH_MOD, SLOTS - 1);
                        }
                        if matches!(base, Base::Listener) {
                            const WORLD: u32 = 0x1c;
                            const LISTENERS_END: u32 = 0x140;
                            let world = e.mem.alloc(LISTENERS_END);
                            e.mem.set_u32(this + WORLD, world);
                            const ENTITY_LISTENERS: u32 = 0x128;
                            const PHANTOM_LISTENERS: u32 = 0x134;
                            const ENTITY_BASE: u32 = 0x14;
                            const PHANTOM_BASE: u32 = 0x18;
                            const WORD: u32 = 4;
                            for (list, listener) in [
                                (ENTITY_LISTENERS, ENTITY_BASE),
                                (PHANTOM_LISTENERS, PHANTOM_BASE),
                            ] {
                                let slot = e.mem.alloc(WORD);
                                e.mem.set_u32(slot, this + listener);
                                e.mem.set_u32(world + list, slot);
                                e.mem.set_u32(world + list + WORD, 1);
                            }
                        }
                        // 00ca4a90 frees the strips block (00aa10f0, from 00ca4490) and the
                        // object itself (00aa4060).
                        for helper in [
                            0x00aa_10f0,
                            0x00aa_4060,
                            0x00c9_05b0,
                            0x00c9_9590,
                            0x00cd_2210,
                            0x00db_df60,
                        ] {
                            e.register(helper, |_, _| ret(0));
                        }
                    }
                    Base::Jump(address) => {
                        e.register(address, |_, a| ret(a[0].rotate_left(11) ^ a[1]));
                    }
                }
                vec![this + adjustment, c.word(0)]
            })
    }
}

#[test]
fn deletion_from_00c68bc0() {
    Diff::new(entry!(0x00c6_8bc0,deletion::bhk_world_cinfo_delete(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x0055_3540))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c7_e970,deletion::bhkragdollcontroller_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_9fb0,deletion::hkdebugdisplay_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00c9_9f10))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_d160,deletion::hkpentity_deleting_destructor_1(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d1_dff0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_d460,deletion::hkpentity_deleting_destructor_2(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_d490,deletion::hkpentity_deleting_destructor_3(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Entity)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_e1b0,deletion::deleting_destructor_1(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_eb00,deletion::hkpshapephantom_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00ca_40f0,deletion::hkpackednitristripsshape_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00ca_3b90))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00ca_9b10,deletion::bhkmalleableconstraint_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_17b0,deletion::deleting_destructor_2(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00cc_00e0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_9220,deletion::hkplimitedhingeconstraintdata_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Body(0x00cb_8b40)).run().assert_same();
    Diff::new(
        entry!(0x00cb_c520,deletion::hkpcharacterstatemanager_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00cb_c4a0))
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_07f0,deletion::hkostream_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0dd0,deletion::hkphavoksnapshot_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00cc_0ae0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_9d80,deletion::bhkmoppbvtreeshape_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d5_4960))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_1e40,deletion::hkvisualdebugger_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00cd_1970))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_2900,deletion::deleting_destructor_3(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00cd_2690))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ce_29b0,deletion::hkaragdollinstance_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00ce_2600))
        .run()
        .assert_same();
    Diff::new(entry!(0x00ce_4ab0,deletion::hkaskeletonmapper_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_2f60,deletion::hkpaabbphantom_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cf_4160,deletion::hkpconstraintinstance_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_5890,deletion::deleting_destructor_4(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00cf_5750))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_a7a0,deletion::deleting_destructor_5(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
}

#[test]
fn deletion_from_00cfcc30() {
    Diff::new(entry!(0x00cf_cc30,deletion::deleting_destructor_6(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_dae0,deletion::hkpsimpleconstraintcontactmgr_deleting_destructor_1(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00cf_db10,deletion::hkpsimpleconstraintcontactmgr_deleting_destructor_2(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Contact).run().assert_same();
    Diff::new(
        entry!(0x00d0_4320,deletion::hkpmultithreadedsimulation_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Simulation)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_6c00,deletion::hkpphysicssystem_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_7070,deletion::deleting_destructor_7(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_78e0,deletion::hkpsimulationisland_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a240,deletion::deleting_destructor_8(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d0_8e80))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_adc0,deletion::deleting_destructor_9(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Listener)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_bbf0,deletion::deleting_destructor_10(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d1_f9c0,deletion::hkpsimpleshapephantom_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d2_62e0,deletion::hkpsampledheightfieldshape_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_6880,deletion::deleting_destructor_11(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d2_7570,deletion::hkbufferedstreamwriter_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_b710,deletion::hkdefaulterror_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d2_b6b0))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d2_bca0,deletion::hkbufferedstreamreader_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_be00,deletion::hkstdiostreamreader_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d2_bda0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bfd0,deletion::hkstdiostreamwriter_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_d3b0,deletion::hkcpujobthreadpool_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d2_cf00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_f430,deletion::hkpmoppagent_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d2_f380))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6cc0,deletion::hkarraystreamwriter_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_8370,deletion::hkpphysicsdataclass_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d4_c250))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_9630,deletion::hkpstoragesampledheightfieldshapeclass_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Body(0x00d4_96d0)).run().assert_same();
    Diff::new(entry!(0x00d4_ad20,deletion::hkpstorageextendedmeshshape_deleting_destructor_1(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
}

#[test]
fn deletion_from_00d4aec0() {
    Diff::new(entry!(0x00d4_aec0,deletion::hkpstorageextendedmeshshape_deleting_destructor_2(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00d4_9cb0)).run().assert_same();
    Diff::new(entry!(0x00d4_b120,deletion::hkpstorageextendedmeshshape_deleting_destructor_3(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00d4_af60)).run().assert_same();
    Diff::new(entry!(0x00d4_bd30,deletion::hkpstoragemeshshape_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_be00,deletion::deleting_destructor_12(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d4_b400))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_c8e0,deletion::hkpphysicsdata_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00dc_ecc0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_d950,deletion::deleting_destructor_13(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d2_b2b0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_de00,deletion::hkpspringaction_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00cf_4de0))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d4_ffd0,deletion::hkpprismaticconstraintdata_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Body(0x00d4_f8d0))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d5_16f0,deletion::hkpgenericconstraintdata_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00d5_0c50))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d5_4150,deletion::hkpballsocketchaindata_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Body(0x00d5_3e30))
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_4930,deletion::hkpmoppbvtreeshape_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d5_43e0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_7120,deletion::deleting_destructor_14(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d5_6e00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_8ce0,deletion::hkdisplaysphere_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00da_2560))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e850,deletion::deleting_destructor_15(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d5_e7c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_1260,deletion::deleting_destructor_16(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_10e0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_2ec0,deletion::hkpweldingviewer_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_2720))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3250,deletion::deleting_destructor_17(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3450,deletion::deleting_destructor_18(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Statistics(0x28))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3e10,deletion::deleting_destructor_19(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_3cb0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_49c0,deletion::deleting_destructor_20(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_5220,deletion::hkpsimulationislandviewer_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00d6_4ae0))
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_6220,deletion::deleting_destructor_21(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d6_6080))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6b60,deletion::deleting_destructor_22(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_6490))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6f00,deletion::deleting_destructor_23(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
}

#[test]
fn deletion_from_00d67930() {
    Diff::new(entry!(0x00d6_7930,deletion::deleting_destructor_24(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_7250))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8230,deletion::deleting_destructor_25(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_7fa0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8740,deletion::deleting_destructor_26(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_8350))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8910,deletion::deleting_destructor_27(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00de_2a40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_91d0,deletion::deleting_destructor_28(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d6_90d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_9af0,deletion::hkpconstraintviewer_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_9920))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a1f0,deletion::deleting_destructor_29(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a8b0,deletion::hkpmidphaseviewer_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_a750))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_ada0,deletion::hkpbroadphaseviewer_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00d6_ac40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_f060,deletion::hkgpconvexhull_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_8000,deletion::hkpconstraintcollisionfilter_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::PairFilter).run().assert_same();
    Diff::new(entry!(0x00d9_7100,deletion::hkpbroadphase_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00d9_70c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_ee20,deletion::deleting_destructor_30(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_fc70,deletion::deleting_destructor_31(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0860,deletion::hklocalframeclass_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00df_67d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2d70,deletion::deleting_destructor_32(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00da_2930))
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_33d0,deletion::hkbsdsocket_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Socket)
        .goes_by_address(&[0x00ee_6d44])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00db_a580,deletion::hkversionpatchmanager_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::VersionPatchManager)
    .goes_by_address(&[0x00a2_9680])
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_c640,deletion::hkdataobjectnative_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::DataWorld)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00db_d7f0,deletion::hkbinarypackfilewriter_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_e760,deletion::hkpackfilewriter_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00db_df60))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dc_0f80,deletion::hknativepackfileutils_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_9a20,deletion::hkdataobjectdict_deleting_destructor_1(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_a190,deletion::hkdataobjectdict_deleting_destructor_2(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
}

#[test]
fn deletion_from_00dca720() {
    Diff::new(entry!(0x00dc_a720,deletion::hkdataobjectdict_deleting_destructor_3(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00dc_a6b0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_b960,deletion::hkdataobjectdict_deleting_destructor_4(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00dc_b890))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_bf90,deletion::hkdataobjectdict_deleting_destructor_5(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_c100,deletion::hkdataobjectdict_deleting_destructor_6(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00dc_bfc0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_ca30,deletion::hkistream_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00dc_c160))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_d480,deletion::deleting_destructor_33(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dc_e9e0,deletion::hkpsavecontactpointsutil_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00dd_0630,deletion::hkpconstraintchaininstance_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00dd_05c0))
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_55a0,deletion::deleting_destructor_34(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dd_5de0,deletion::hkpmoppcachedshapemediator_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Body(0x00dd_5d90))
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_9210,deletion::deleting_destructor_35(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00dd_91f0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_9580,deletion::hkprocessfactory_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Body(0x00dd_94c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_a660,deletion::deleting_destructor_36(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_abb0,deletion::deleting_destructor_37(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_bed0,deletion::deleting_destructor_38(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00dd_b670))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_c840,deletion::hkstatisticsprocess_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00dd_c0b0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_cc10,deletion::deleting_destructor_39(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_cd70,deletion::deleting_destructor_40(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_fb40,deletion::hkstreamstatisticscollector_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Statistics(0)).run().assert_same();
    Diff::new(entry!(0x00de_ef10,deletion::hkppointtopathconstraintdata_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Body(0x00de_e7d0)).run().assert_same();
    Diff::new(entry!(0x00de_f500,deletion::deleting_destructor_41(Ptr,u8) -> Ptr))
        .with_delete(0, Base::PairFilter)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b7b0,deletion::hkawaveletcompressedanimationclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00df_b720)).run().assert_same();
    Diff::new(entry!(0x00df_b8e0,deletion::hkasplinecompressedanimationclass_deleting_destructor(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Body(0x00e3_45a0)).run().assert_same();
    Diff::new(entry!(0x00df_bd40,deletion::deleting_destructor_42(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
}

#[test]
fn deletion_from_00dfbd80() {
    Diff::new(entry!(0x00df_bd80,deletion::hkpvehiclelinearcastwheelcollideclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e3_6b80)).run().assert_same();
    Diff::new(
        entry!(0x00df_be50,deletion::hkpvehicleinstanceclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_bff0,deletion::hkpvehicledefaultsuspensionclass_deleting_destructor(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_c1e0,deletion::hkpvehicledataclass_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_c330,deletion::hkptyremarksinfoclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00e3_a360))
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c490,deletion::hkpserializeddisplayrbtransformsclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e3_a3d0)).run().assert_same();
    Diff::new(
        entry!(0x00df_c540,deletion::hkppoweredchainmapperclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00e3_ad80))
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_d080,deletion::deleting_destructor_43(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d8d0,deletion::hkxnodeclass_deleting_destructor_1(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d900,deletion::hkxnodeclass_deleting_destructor_2(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e3_ed80))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d9e0,deletion::hkxmaterialclass_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e3_f110))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_dc10,deletion::hkxsparselyanimatedenumclass_deleting_destructor_1(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_dcf0,deletion::hkxsparselyanimatedenumclass_deleting_destructor_2(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Body(0x00df_dc40)).run().assert_same();
    Diff::new(entry!(0x00df_e050,deletion::hkmonitorstreamanalyzerclass_deleting_destructor(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Body(0x00df_dfe0)).run().assert_same();
    Diff::new(entry!(0x00df_e3e0,deletion::hkainterleaveduncompressedanimationclass_deleting_destructor(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_e4b0,deletion::hkafootstepanalysisinfoclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e4_0fd0)).run().assert_same();
    Diff::new(entry!(0x00df_e6b0,deletion::hkaanimationpreviewcolorclass_deleting_destructor(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(
        entry!(0x00df_e940,deletion::hkaanimationcontainerclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00df_e720))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_ea70,deletion::hkaanimationbindingclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_eb10,deletion::hkpvehicleraycastwheelcollideclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e4_1fc0)).run().assert_same();
    Diff::new(entry!(0x00df_eb80,deletion::hkpvehicleraycastbatchingmanagerclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e4_2740)).run().assert_same();
    Diff::new(entry!(0x00df_edb0,deletion::hkpvehicledefaulttransmissionclass_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_f080,deletion::hkpserializeddisplaymarkerlistclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00df_f010)).run().assert_same();
    Diff::new(entry!(0x00df_f810,deletion::hkpdisplaybindingdataclass_deleting_destructor_1(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00df_f6a0)).run().assert_same();
}

#[test]
fn deletion_from_00dff840() {
    Diff::new(entry!(0x00df_f840,deletion::hkpdisplaybindingdataclass_deleting_destructor_2(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00df_f730)).run().assert_same();
    Diff::new(entry!(0x00df_f930,deletion::hkpdisableentitycollisionfilterclass_deleting_destructor(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e4_6900)).run().assert_same();
    Diff::new(entry!(0x00df_fb00,deletion::hkpconstrainedsystemfilterclass_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_fd50,deletion::hkpconvexpiecestreamdataclass_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0, Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_0070,deletion::hkplinearparametriccurveclass_deleting_destructor_1(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_08e0,deletion::hkpshapeinfoclass_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e0_0830))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0990,deletion::hkplinearparametriccurveclass_deleting_destructor_2(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_0c40,deletion::deleting_destructor_44(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0e40,deletion::hkpconvexverticesconnectivityclass_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0, Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_1010,deletion::hkplinearparametriccurveclass_deleting_destructor_3(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_12f0,deletion::deleting_destructor_45(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e4_9f40))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_14d0,deletion::hkmemorymeshshapeclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00e4_a460))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_17a0,deletion::hkxtextureinplaceclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Body(0x00e0_1750))
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_19a0,deletion::hkxsparselyanimatedstringclass_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0, Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_1ac0,deletion::hkxsparselyanimatedboolclass_deleting_destructor(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_1be0,deletion::hkxskinbindingclass_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1ca0,deletion::hkxsceneclass_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e4_a750))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_1dd0,deletion::hkxnodeselectionsetclass_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00e0_1d40))
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_2090,deletion::hkplinearparametriccurveclass_deleting_destructor_4(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e0_1f70)).run().assert_same();
    Diff::new(entry!(0x00e0_2230,deletion::hkplinearparametriccurveclass_deleting_destructor_5(Ptr,u8) -> Ptr)).with_delete(0, Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_2430,deletion::hkplinearparametriccurveclass_deleting_destructor_6(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(
        entry!(0x00e0_2e40,deletion::hkplatformobjectwriter_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Native)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_49d0,deletion::hkobjectcopier_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_5090,deletion::hkplinearparametriccurveclass_deleting_destructor_7(Ptr,u8) -> Ptr)).with_delete(0, Base::Native).run().assert_same();
}

#[test]
fn deletion_from_00e05970() {
    Diff::new(entry!(0x00e0_5970,deletion::hkplinearparametriccurveclass_deleting_destructor_8(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e0_57c0)).run().assert_same();
    Diff::new(
        entry!(0x00e0_5bf0,deletion::hkmemorystreamreader_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Body(0x00e0_5bb0))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_66c0,deletion::hkpmoppcodegenerator_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Body(0x00e0_6650))
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_9640,deletion::hkplinearparametriccurveclass_deleting_destructor_9(Ptr,u8) -> Ptr)).with_delete(0,
        Base::Body(0x00e0_9450)).run().assert_same();
    Diff::new(entry!(0x00e0_ac80,deletion::deleting_destructor_46(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_4f70,deletion::hkgpmesh_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_f210,deletion::hkresourcehandle_deleting_destructor_1(Ptr,u8) -> Ptr))
        .with_delete(0, Base::ResourceHandle)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_f240,deletion::hkresourcehandle_deleting_destructor_2(Ptr,u8) -> Ptr))
        .with_delete(0, Base::ResourceContainer)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_4920,deletion::hkplinearparametriccurveclass_deleting_destructor_10(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e3_4820)).run().assert_same();
    Diff::new(
        entry!(0x00e3_b4a0,deletion::hkpstiffspringchaindata_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .with_delete(0, Base::Body(0x00e3_b0a0))
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_c210,deletion::hkppoweredchaindata_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e3_b9a0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_deb0,deletion::deleting_destructor_47(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e3_dc50))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_e7b0,deletion::hkxvertexbuffer_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_f8a0,deletion::hkxenvironment_deleting_destructor(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_1050,deletion::hkplinearparametriccurveclass_deleting_destructor_11(Ptr,u8) -> Ptr))
.with_delete(0,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00e4_50c0,deletion::hkpprojectilegun_deleting_destructor_1(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_50f0,deletion::hkpprojectilegun_deleting_destructor_2(Ptr,u8) -> Ptr))
        .with_delete(0, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_6750,deletion::hkplinearparametriccurveclass_deleting_destructor_12(Ptr,u8) -> Ptr)).family(&HAVOK)
.with_delete(0,
        Base::Body(0x00e4_66e0)).run().assert_same();
    Diff::new(entry!(0x00e4_73c0,deletion::hkpmountedballgun_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e4_7020))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_ae20,deletion::hkxmesh_deleting_destructor(Ptr,u8) -> Ptr))
        .family(&HAVOK)
        .with_delete(0, Base::Body(0x00e4_ad10))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e4_af10,deletion::hkxmaterialshaderset_deleting_destructor(Ptr,u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_delete(0, Base::Body(0x00e4_ae90))
    .run()
    .assert_same();
}

#[test]
fn adjustment_from_00ca4510() {
    Diff::new(entry!(0x00ca_4510,deletion::delete_from_secondary_base_1(Ptr,u32) -> u32))
        .with_delete(0x10, Base::Native)
        .goes_by_address(&[0x00aa_10f0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_fc00,deletion::delete_from_secondary_base_2(Ptr,u32) -> u32))
        .with_delete(0x10, Base::Jump(0x00df_f470))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_28a0,deletion::delete_from_secondary_base_3(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x58, Base::Body(0x00cd_2690))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_28b0,deletion::delete_from_secondary_base_4(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x5c, Base::Body(0x00cd_2690))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_28c0,deletion::delete_from_secondary_base_5(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x60, Base::Body(0x00cd_2690))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_28d0,deletion::delete_from_secondary_base_6(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x64, Base::Body(0x00cd_2690))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_28e0,deletion::delete_from_secondary_base_7(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00cd_2690))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_28f0,deletion::delete_from_secondary_base_8(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x68, Base::Body(0x00cd_2690))
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_5820,deletion::delete_from_secondary_base_9(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x10, Base::Body(0x00cf_5750))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a1d0,deletion::delete_from_secondary_base_10(Ptr,u32) -> u32))
        .with_delete(0x4, Base::Jump(0x00d0_a1a0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a200,deletion::delete_from_secondary_base_11(Ptr,u32) -> u32))
        .with_delete(0x14, Base::Body(0x00d0_8e80))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a210,deletion::delete_from_secondary_base_12(Ptr,u32) -> u32))
        .with_delete(0x18, Base::Body(0x00d0_8e80))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a220,deletion::delete_from_secondary_base_13(Ptr,u32) -> u32))
        .with_delete(0x1c, Base::Body(0x00d0_8e80))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a230,deletion::delete_from_secondary_base_14(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Body(0x00d0_8e80))
        .goes_by_address(&[0x00d0_a240])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_ada0,deletion::delete_from_secondary_base_15(Ptr,u32) -> u32))
        .with_delete(0x14, Base::Listener)
        .goes_by_address(&[0x00d0_adc0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_adb0,deletion::delete_from_secondary_base_16(Ptr,u32) -> u32))
        .with_delete(0x18, Base::Listener)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_b1c0,deletion::delete_from_secondary_base_17(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_b1d0,deletion::delete_from_secondary_base_18(Ptr,u32) -> u32))
        .with_delete(0xc, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_bbc0,deletion::delete_from_secondary_base_19(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_bbd0,deletion::delete_from_secondary_base_20(Ptr,u32) -> u32))
        .with_delete(0xc, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_bbe0,deletion::delete_from_secondary_base_21(Ptr,u32) -> u32))
        .with_delete(0x10, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_6870,deletion::delete_from_secondary_base_22(Ptr,u32) -> u32))
        .with_delete(0x10, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_ad50,deletion::hkpstorageextendedmeshshape_delete_from_secondary_base(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x10,
        Base::Body(0x00d4_9cb0)).run().assert_same();
    Diff::new(entry!(0x00d4_bdf0,deletion::delete_from_secondary_base_23(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x10, Base::Body(0x00d4_b400))
        .run()
        .assert_same();
}

#[test]
fn adjustment_from_00d57110() {
    Diff::new(entry!(0x00d5_7110,deletion::delete_from_secondary_base_24(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x10, Base::Body(0x00d5_6e00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e840,deletion::delete_from_secondary_base_25(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x14, Base::Body(0x00d5_e7c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_1220,deletion::delete_from_secondary_base_26(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0xc, Base::Body(0x00d6_10e0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_1230,deletion::delete_from_secondary_base_27(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00d6_10e0))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_2e90,deletion::hkpweldingviewer_delete_from_secondary_base_1(Ptr,u32) -> u32),
    )
    .family(&HAVOK)
    .with_delete(0x20, Base::Body(0x00d6_2720))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_2ea0,deletion::hkpweldingviewer_delete_from_secondary_base_2(Ptr,u32) -> u32),
    )
    .family(&HAVOK)
    .with_delete(0x8, Base::Body(0x00d6_2720))
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_2eb0,deletion::hkpweldingviewer_delete_from_secondary_base_3(Ptr,u32) -> u32),
    )
    .family(&HAVOK)
    .with_delete(0x28, Base::Body(0x00d6_2720))
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_3230,deletion::delete_from_secondary_base_28(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3240,deletion::delete_from_secondary_base_29(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3430,deletion::delete_from_secondary_base_30(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Statistics(0x28))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3440,deletion::delete_from_secondary_base_31(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Statistics(0x28))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3dd0,deletion::delete_from_secondary_base_32(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x20, Base::Body(0x00d6_3cb0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3de0,deletion::delete_from_secondary_base_33(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00d6_3cb0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3df0,deletion::delete_from_secondary_base_34(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x28, Base::Body(0x00d6_3cb0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3e00,deletion::delete_from_secondary_base_35(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x2c, Base::Body(0x00d6_3cb0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_4980,deletion::delete_from_secondary_base_36(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_4990,deletion::delete_from_secondary_base_37(Ptr,u32) -> u32))
        .with_delete(0x28, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_49a0,deletion::delete_from_secondary_base_38(Ptr,u32) -> u32))
        .with_delete(0x2c, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_49b0,deletion::delete_from_secondary_base_39(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_51f0,deletion::hkpsimulationislandviewer_delete_from_secondary_base_1(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x20,
        Base::Body(0x00d6_4ae0)).run().assert_same();
    Diff::new(entry!(0x00d6_5200,deletion::hkpsimulationislandviewer_delete_from_secondary_base_2(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x8,
        Base::Body(0x00d6_4ae0)).run().assert_same();
    Diff::new(entry!(0x00d6_5210,deletion::hkpsimulationislandviewer_delete_from_secondary_base_3(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x28,
        Base::Body(0x00d6_4ae0)).run().assert_same();
    Diff::new(entry!(0x00d6_61e0,deletion::delete_from_secondary_base_40(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_6220])
        .with_delete(0x20, Base::Body(0x00d6_6080))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_61f0,deletion::delete_from_secondary_base_41(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_6220])
        .with_delete(0x8, Base::Body(0x00d6_6080))
        .run()
        .assert_same();
}

#[test]
fn adjustment_from_00d66200() {
    Diff::new(entry!(0x00d6_6200,deletion::delete_from_secondary_base_42(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_6220])
        .with_delete(0x28, Base::Body(0x00d6_6080))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6210,deletion::delete_from_secondary_base_43(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_6220])
        .with_delete(0x2c, Base::Body(0x00d6_6080))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6b20,deletion::delete_from_secondary_base_44(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x20, Base::Body(0x00d6_6490))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6b30,deletion::delete_from_secondary_base_45(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00d6_6490))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6b40,deletion::delete_from_secondary_base_46(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x28, Base::Body(0x00d6_6490))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6b50,deletion::delete_from_secondary_base_47(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x2c, Base::Body(0x00d6_6490))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6ee0,deletion::delete_from_secondary_base_48(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6ef0,deletion::delete_from_secondary_base_49(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_78f0,deletion::delete_from_secondary_base_50(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x2c, Base::Body(0x00d6_7250))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7900,deletion::delete_from_secondary_base_51(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x20, Base::Body(0x00d6_7250))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7910,deletion::delete_from_secondary_base_52(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00d6_7250))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7920,deletion::delete_from_secondary_base_53(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x28, Base::Body(0x00d6_7250))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_81e0,deletion::delete_from_secondary_base_54(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x20, Base::Body(0x00d6_7fa0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_81f0,deletion::delete_from_secondary_base_55(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00d6_7fa0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8200,deletion::delete_from_secondary_base_56(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x28, Base::Body(0x00d6_7fa0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8210,deletion::delete_from_secondary_base_57(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x2c, Base::Body(0x00d6_7fa0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8220,deletion::delete_from_secondary_base_58(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x30, Base::Body(0x00d6_7fa0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8710,deletion::hkptoicontactpointviewer_delete_from_secondary_base_1(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x20,
        Base::Body(0x00d6_8350)).run().assert_same();
    Diff::new(entry!(0x00d6_8720,deletion::hkptoicontactpointviewer_delete_from_secondary_base_2(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x8,
        Base::Body(0x00d6_8350)).run().assert_same();
    Diff::new(entry!(0x00d6_8730,deletion::delete_from_secondary_base_59(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x28, Base::Body(0x00d6_8350))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8830,deletion::delete_from_secondary_base_60(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00de_2a40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8900,deletion::delete_from_secondary_base_61(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x20, Base::Body(0x00de_2a40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_9190,deletion::delete_from_secondary_base_62(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_91d0])
        .with_delete(0x20, Base::Body(0x00d6_90d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_91a0,deletion::delete_from_secondary_base_63(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_91d0])
        .with_delete(0x8, Base::Body(0x00d6_90d0))
        .run()
        .assert_same();
}

#[test]
fn adjustment_from_00d691b0() {
    Diff::new(entry!(0x00d6_91b0,deletion::delete_from_secondary_base_64(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_91d0])
        .with_delete(0x28, Base::Body(0x00d6_90d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_91c0,deletion::delete_from_secondary_base_65(Ptr,u32) -> u32))
        .goes_by_address(&[0x00d6_91d0])
        .with_delete(0x2c, Base::Body(0x00d6_90d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_9ac0,deletion::hkpconstraintviewer_delete_from_secondary_base_1(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x20,
        Base::Body(0x00d6_9920)).run().assert_same();
    Diff::new(entry!(0x00d6_9ad0,deletion::hkpconstraintviewer_delete_from_secondary_base_2(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x8,
        Base::Body(0x00d6_9920)).run().assert_same();
    Diff::new(entry!(0x00d6_9ae0,deletion::hkpconstraintviewer_delete_from_secondary_base_3(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x28,
        Base::Body(0x00d6_9920)).run().assert_same();
    Diff::new(entry!(0x00d6_a1b0,deletion::delete_from_secondary_base_66(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a1c0,deletion::delete_from_secondary_base_67(Ptr,u32) -> u32))
        .with_delete(0x28, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a1d0,deletion::delete_from_secondary_base_68(Ptr,u32) -> u32))
        .with_delete(0x2c, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a1e0,deletion::delete_from_secondary_base_69(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a880,deletion::hkpmidphaseviewer_delete_from_secondary_base_1(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x20,
        Base::Body(0x00d6_a750)).run().assert_same();
    Diff::new(entry!(0x00d6_a890,deletion::hkpmidphaseviewer_delete_from_secondary_base_2(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x8,
        Base::Body(0x00d6_a750)).run().assert_same();
    Diff::new(entry!(0x00d6_a8a0,deletion::hkpmidphaseviewer_delete_from_secondary_base_3(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x28,
        Base::Body(0x00d6_a750)).run().assert_same();
    Diff::new(entry!(0x00d6_ad70,deletion::hkpbroadphaseviewer_delete_from_secondary_base_1(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x20,
        Base::Body(0x00d6_ac40)).run().assert_same();
    Diff::new(entry!(0x00d6_ad80,deletion::hkpbroadphaseviewer_delete_from_secondary_base_2(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x8,
        Base::Body(0x00d6_ac40)).run().assert_same();
    Diff::new(entry!(0x00d6_ad90,deletion::hkpbroadphaseviewer_delete_from_secondary_base_3(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x28,
        Base::Body(0x00d6_ac40)).run().assert_same();
    Diff::new(entry!(0x00d8_7fc0,deletion::hkpconstraintcollisionfilter_delete_from_secondary_base_1(Ptr,u32) -> u32)).with_delete(0x14,
        Base::PairFilter).run().assert_same();
    Diff::new(entry!(0x00d8_7fd0,deletion::hkpconstraintcollisionfilter_delete_from_secondary_base_2(Ptr,u32) -> u32)).with_delete(0x8,
        Base::PairFilter).run().assert_same();
    Diff::new(entry!(0x00d8_7fe0,deletion::hkpconstraintcollisionfilter_delete_from_secondary_base_3(Ptr,u32) -> u32)).with_delete(0xc,
        Base::PairFilter).run().assert_same();
    Diff::new(entry!(0x00d8_7ff0,deletion::hkpconstraintcollisionfilter_delete_from_secondary_base_4(Ptr,u32) -> u32)).with_delete(0x10,
        Base::PairFilter).run().assert_same();
    Diff::new(entry!(0x00d8_8030,deletion::delete_from_secondary_base_70(Ptr,u32) -> u32))
        .with_delete(0x40, Base::PairFilter)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_ee10,deletion::delete_from_secondary_base_71(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_d470,deletion::delete_from_secondary_base_72(Ptr,u32) -> u32))
        .with_delete(0x10, Base::Native)
        .goes_by_address(&[0x00dc_d480])
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_a650,deletion::delete_from_secondary_base_73(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_bec0,deletion::delete_from_secondary_base_74(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00dd_b670))
        .run()
        .assert_same();
}

#[test]
fn adjustment_from_00ddc830() {
    Diff::new(entry!(0x00dd_c830,deletion::hkstatisticsprocess_delete_from_secondary_base(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x8,
        Base::Body(0x00dd_c0b0)).run().assert_same();
    Diff::new(entry!(0x00dd_cbf0,deletion::delete_from_secondary_base_75(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_cc00,deletion::delete_from_secondary_base_76(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_cd50,deletion::delete_from_secondary_base_77(Ptr,u32) -> u32))
        .with_delete(0x20, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_cd60,deletion::delete_from_secondary_base_78(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_3040,deletion::delete_from_secondary_base_79(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x28, Base::Body(0x00de_2a40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_f4c0,deletion::delete_from_secondary_base_80(Ptr,u32) -> u32))
        .with_delete(0x8, Base::PairFilter)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_f4d0,deletion::delete_from_secondary_base_81(Ptr,u32) -> u32))
        .with_delete(0xc, Base::PairFilter)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_f4e0,deletion::delete_from_secondary_base_82(Ptr,u32) -> u32))
        .with_delete(0x10, Base::PairFilter)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_f4f0,deletion::delete_from_secondary_base_83(Ptr,u32) -> u32))
        .with_delete(0x14, Base::PairFilter)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6db0,deletion::delete_from_secondary_base_84(Ptr,u32) -> u32))
        .with_delete(0x4, Base::Jump(0x00df_6dd0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6dc0,deletion::delete_from_secondary_base_85(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Jump(0x00df_6dd0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_7190,deletion::delete_from_secondary_base_86(Ptr,u32) -> u32))
        .with_delete(0x4, Base::Jump(0x00df_71d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_71a0,deletion::delete_from_secondary_base_87(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Jump(0x00df_71d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_8930,deletion::delete_from_secondary_base_88(Ptr,u32) -> u32))
        .with_delete(0xc, Base::Jump(0x00df_9470))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_8940,deletion::delete_from_secondary_base_89(Ptr,u32) -> u32))
        .with_delete(0x4, Base::Jump(0x00df_9470))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_8950,deletion::delete_from_secondary_base_90(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Jump(0x00df_9470))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f440,deletion::delete_from_secondary_base_93(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Jump(0x00df_f470))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f450,deletion::delete_from_secondary_base_94(Ptr,u32) -> u32))
        .with_delete(0xc, Base::Jump(0x00df_f470))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f960,deletion::hkpdisableentitycollisionfilter_delete_from_secondary_base_1(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x8,
        Base::Body(0x00e4_6900)).run().assert_same();
    Diff::new(entry!(0x00df_f970,deletion::hkpdisableentitycollisionfilterclass_delete_from_secondary_base(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0xc,
        Base::Body(0x00e4_6900)).run().assert_same();
    Diff::new(entry!(0x00df_f980,deletion::hkpdisableentitycollisionfilter_delete_from_secondary_base_2(Ptr,u32) -> u32)).family(&HAVOK)
.with_delete(0x10,
        Base::Body(0x00e4_6900)).run().assert_same();
    Diff::new(entry!(0x00df_f990,deletion::delete_from_secondary_base_95(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x30, Base::Body(0x00e4_6900))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f9a0,deletion::delete_from_secondary_base_96(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x14, Base::Body(0x00e4_6900))
        .run()
        .assert_same();
}

#[test]
fn adjustment_from_00dffb30() {
    Diff::new(entry!(0x00df_cfc0, deletion::delete_from_secondary_base_92(Ptr, u32) -> Ptr))
        .with_delete(0x10, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bd70, deletion::delete_from_secondary_base_91(Ptr, u32) -> Ptr))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fb30,deletion::hkpconstrainedsystemfilter_delete_from_secondary_base_1(Ptr,u32) -> u32)).with_delete(0x8,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_fb40,deletion::hkpconstrainedsystemfilterclass_delete_from_secondary_base(Ptr,u32) -> u32)).with_delete(0xc,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_fb50,deletion::hkpconstrainedsystemfilter_delete_from_secondary_base_2(Ptr,u32) -> u32)).with_delete(0x10,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00df_fb60,deletion::delete_from_secondary_base_97(Ptr,u32) -> u32))
        .with_delete(0x30, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fb70,deletion::delete_from_secondary_base_98(Ptr,u32) -> u32))
        .with_delete(0x14, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0980,deletion::hkplinearparametriccurveclass_delete_from_secondary_base_1(Ptr,u32) -> u32))
.with_delete(0x8,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_0c00,deletion::delete_from_secondary_base_99(Ptr,u32) -> u32))
        .with_delete(0x10, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0c10,deletion::delete_from_secondary_base_100(Ptr,u32) -> u32))
        .with_delete(0x14, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0c20,deletion::delete_from_secondary_base_101(Ptr,u32) -> u32))
        .with_delete(0x8, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0c30,deletion::delete_from_secondary_base_102(Ptr,u32) -> u32))
        .with_delete(0xc, Base::Native)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1040,deletion::hkplinearparametriccurveclass_delete_from_secondary_base_2(Ptr,u32) -> u32)).with_delete(0x10,
        Base::Native).run().assert_same();
    Diff::new(entry!(0x00e0_12b0,deletion::delete_from_secondary_base_103(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x8, Base::Body(0x00e4_9f40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_12c0,deletion::delete_from_secondary_base_104(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0xc, Base::Body(0x00e4_9f40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_12d0,deletion::delete_from_secondary_base_105(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x10, Base::Body(0x00e4_9f40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_12e0,deletion::delete_from_secondary_base_106(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x14, Base::Body(0x00e4_9f40))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_dc40,deletion::delete_from_secondary_base_107(Ptr,u32) -> u32))
        .family(&HAVOK)
        .with_delete(0x10, Base::Body(0x00e3_dc50))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e4_50a0,deletion::hkpprojectilegun_delete_from_secondary_base(Ptr,u32) -> u32),
    )
    .with_delete(0x8, Base::Native)
    .run()
    .assert_same();
}
