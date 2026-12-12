//! Both low-bit states of the deleting destructors, with live upper bits.
//! The body dirties the object before it goes to the allocator.
use engine as _;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{Engine, Ret};
use engine_typed::{crt::CRT, draw_f::DRAW_F};

const NI_ALLOCATOR_REF: u32 = 0x011f_6080;
const FREE_SLOT: u32 = 8;
const NI_FREE: u32 = 0x00ff_ab84;
const MANAGER_FREE: u32 = 0x00aa_4060;
const WORD: u32 = 4;
const BODY_MARK: u32 = 0xf15e_ce11;

fn allocator(e: &mut Engine) {
    e.map(NI_ALLOCATOR_REF, WORD);
    let slot = e.mem.alloc(WORD);
    let allocator = e.mem.alloc(WORD);
    let table = e.mem.alloc(FREE_SLOT + WORD);
    e.mem.set_u32(NI_ALLOCATOR_REF, slot);
    e.mem.set_u32(slot, allocator);
    e.mem.set_u32(allocator, table);
    e.mem.set_u32(table + FREE_SLOT, NI_FREE);
    for address in [MANAGER_FREE, NI_FREE] {
        e.register_double(address, |e, a| {
            assert_eq!(e.mem.u32(a[1]), BODY_MARK);
            e.mem.set_u32(a[1], 0);
            Ret::default()
        });
    }
}
trait DestroyDiff {
    fn with_destroy(self, body: u32) -> Self;
}

impl DestroyDiff for Diff {
    fn with_destroy(self, body: u32) -> Self {
        self.family(&DRAW_F)
            .goes_by_address(&[body])
            .family(&CRT)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe, u32::MAX])])
            .setup(move |e, c| {
                allocator(e);
                e.register_double(body, |e, a| {
                    e.mem.set_u32(a[0], BODY_MARK);
                    Ret::default()
                });
                vec![e.mem.alloc(WORD), c.word(0)]
            })
    }
}

#[path = "typed_destroy/ai.rs"]
mod ai;
#[path = "typed_destroy/cell_refs.rs"]
mod cell_refs;
#[path = "typed_destroy/forms.rs"]
mod forms;
#[path = "typed_destroy/havok.rs"]
mod havok;
#[path = "typed_destroy/interface.rs"]
mod interface;
#[path = "typed_destroy/magic.rs"]
mod magic;
#[path = "typed_destroy/misc.rs"]
mod misc;
