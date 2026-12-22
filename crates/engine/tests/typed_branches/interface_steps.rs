use super::{slice_steps, Engine, Ret, WORD};
use engine_typed::interface::INTERFACE;

const CHOOSE_SCREENS: u32 = 0x0078_adc0;
const MAKE_LIST: u32 = 0x0078_a5a0;
const SWAP_BACKGROUND: u32 = 0x0078_aa90;
const TOGGLE_SAFE_ZONE: u32 = 0x0071_5ec0;
const CHOOSE_PRESET: u32 = 0x007b_5180;

const GUARD_BEGIN: u32 = 0x0040_4eb0;
const GUARD_END: u32 = 0x0040_4ee0;
const FLAG_TEST: u32 = 0x0045_8110;
const FORM_NAME: u32 = 0x0040_8da0;
const SETTING_INT: u32 = 0x0043_d4d0;
const LIST_COUNT: u32 = 0x005a_e380;
const RANDOM_INDEX: u32 = 0x005a_00a0;
const LIST_ADD: u32 = 0x0090_5820;
const REMOVE: u32 = 0x009a_4320;
const COMPARE_NAMES: u32 = 0x0040_8b20;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const HEAD: u32 = 0x0055_9450;
const WORD_AT_FOUR: u32 = 0x0072_6070;
const ARRAY_COUNT: u32 = 0x0044_ddc0;
const ARRAY_SLOT: u32 = 0x0087_7a30;
const FORM_KIND: u32 = 0x0040_1170;
const NODE_ITEM: u32 = 0x0068_15c0;
const SCREEN_LIST: u32 = 0x1d0;
const MENU_SIZE: u32 = 0x5c0;
const INITIAL_LOAD: u32 = 0x011a_0294;
const DATA: u32 = WORD;
const COUNT: u32 = 2 * WORD;
const SCREEN_COUNT: u32 = 2;

fn interface_engine(spec: &str) -> Engine {
    let mut e = Engine::new_untyped_for_test();
    e.typed_apply_for_test(&[&INTERFACE], spec);
    e
}

fn assert_dispatch(e: &Engine, spec: &str, caller: u32) {
    assert_eq!(e.typed_direct(INTERFACE.id, caller), spec == "interface");
}

fn returns(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

fn ignore(e: &mut Engine, addresses: &[u32]) {
    for &addr in addresses {
        returns(e, addr, 0);
    }
}

fn candidates(e: &mut Engine, list: u32) {
    const KIND_OFFSET: u32 = WORD;
    const LOAD_SCREEN: u8 = 0x4b;
    const NAME: u32 = 0x18;
    let data = e.mem.alloc(SCREEN_COUNT * WORD);
    for index in 0..SCREEN_COUNT {
        let screen = e.mem.alloc(NAME + WORD);
        e.mem.set_u8(screen + KIND_OFFSET, LOAD_SCREEN);
        e.mem.set_u32(data + WORD * index, screen);
    }
    e.mem.set_u32(list + DATA, data);
    e.mem.set_u32(list + COUNT, SCREEN_COUNT);
}

fn loading_menu(e: &mut Engine) -> u32 {
    let menu = e.mem.alloc(MENU_SIZE);
    let limit = e.mem.alloc(WORD);
    e.mem.set_u32(limit, SCREEN_COUNT);
    returns(e, SETTING_INT, limit);
    ignore(e, &[FLAG_TEST, LIST_COUNT]);
    e.register(RANDOM_INDEX, |_, a| Ret {
        eax: a[0] - 1,
        ..Ret::default()
    });
    e.register(FORM_NAME, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register(COMPARE_NAMES, |_, a| Ret {
        eax: u32::from(a[0] != a[1]),
        ..Ret::default()
    });
    e.register(LIST_ADD, |e, a| {
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        Ret::default()
    });
    e.register(REMOVE, |e, a| {
        assert_eq!(a[1] + 1, e.mem.u32(a[0] + COUNT));
        e.mem.set_u32(a[0] + COUNT, a[1]);
        Ret::default()
    });
    menu
}

// Ordered from the fork base, including the name comparison on the second screen.
fn selection_steps() -> Vec<u32> {
    let pick = [
        ARRAY_COUNT,
        ARRAY_COUNT,
        RANDOM_INDEX,
        ARRAY_SLOT,
        FORM_KIND,
        NODE_ITEM,
    ];
    let accept = [ARRAY_SLOT, LIST_ADD, REMOVE];
    let mut steps = vec![SETTING_INT, FLAG_TEST, LIST_COUNT];
    steps.extend(pick);
    steps.extend(accept);
    steps.extend(pick);
    steps.extend([FORM_NAME, FORM_NAME, COMPARE_NAMES, WORD_AT_FOUR]);
    steps.extend(accept);
    steps
}

#[test]
fn checking_two_candidates_keeps_the_calls_inside_each_check_stepped() {
    const LIST_SIZE: u32 = 4 * WORD;
    for spec in ["off", "interface"] {
        let mut e = interface_engine(spec);
        let menu = loading_menu(&mut e);
        let list = e.mem.alloc(LIST_SIZE);
        candidates(&mut e, list);
        assert_dispatch(&e, spec, CHOOSE_SCREENS);
        let steps = slice_steps(&mut e, CHOOSE_SCREENS, &[menu, list]).1;
        assert_eq!(e.mem.u32(list + COUNT), 0);
        assert_eq!(
            e.mem.u32(menu + SCREEN_LIST),
            e.mem.u32(e.mem.u32(list + DATA))
        );
        let mut expected = vec![CHOOSE_SCREENS];
        expected.extend(selection_steps());
        assert_eq!(steps, expected, "{spec}");
    }
}

#[test]
fn making_the_list_keeps_the_candidate_loop_inline() {
    const LIST_EMPTY: u32 = 0x0082_56d0;
    const XUI_IS_UP: u32 = 0x0070_edf0;
    const OVERLAY_TEST: u32 = 0x0067_8ce0;
    const OVERLAY_OWNER: u32 = 0x011d_ea0c;
    const SET_FLAG: u32 = 0x0045_8080;
    const CREATE: u32 = 0x0078_d880;
    const BUILD: u32 = 0x0078_ac60;
    const DESTROY: u32 = 0x0078_d8b0;
    const CALC_FACES: u32 = 0x0078_bb40;
    const ARRAY_INIT: u32 = 0x006b_3eb0;
    const UPDATE_FACES: u32 = 0x0078_bb60;
    const SHOW_SCREEN: u32 = 0x0078_b3f0;
    const CURRENT: u32 = 0x1dc;
    for spec in ["off", "interface"] {
        let mut e = interface_engine(spec);
        let menu = loading_menu(&mut e);
        e.map(INITIAL_LOAD, WORD);
        e.mem.set_u8(INITIAL_LOAD, 0);
        e.map(OVERLAY_OWNER, WORD);
        ignore(
            &mut e,
            &[XUI_IS_UP, OVERLAY_TEST, SET_FLAG, ARRAY_INIT, ARRAY_CLEAR],
        );
        e.register(BUILD, |e, a| {
            candidates(e, a[1]);
            Ret::default()
        });
        assert_dispatch(&e, spec, CHOOSE_SCREENS);
        let steps = slice_steps(&mut e, MAKE_LIST, &[menu]).1;
        assert_ne!(e.mem.u32(menu + CURRENT), 0);
        let mut expected = vec![
            MAKE_LIST,
            LIST_EMPTY,
            XUI_IS_UP,
            OVERLAY_TEST,
            SET_FLAG,
            CREATE,
            ARRAY_INIT,
            BUILD,
        ];
        expected.extend(selection_steps());
        expected.extend([
            DESTROY,
            ARRAY_CLEAR,
            LIST_EMPTY,
            SET_FLAG,
            NODE_ITEM,
            CALC_FACES,
            UPDATE_FACES,
            FLAG_TEST,
            SHOW_SCREEN,
            FLAG_TEST,
        ]);
        assert_eq!(steps, expected, "{spec}");
    }
}

#[test]
fn swapping_the_initial_background_only_charges_the_work_inside_the_swap() {
    const MODEL_READY: u32 = 0x0078_a1f0;
    const FORMAT: u32 = 0x0040_6f60;
    const POINTER_NEW: u32 = 0x0063_3c90;
    const LOAD_TEXTURE: u32 = 0x0045_68c0;
    const SET_POINTER: u32 = 0x0066_b0d0;
    const DROP_POINTER: u32 = 0x0045_cec0;
    const TICK_COUNT: u32 = 0x0045_7fe0;
    const TEXTURE_OWNER: u32 = 0x011d_ea10;
    const MODEL_TILE: u32 = 0x28;
    const SEQUENCE: u32 = 0x3c;
    const NEXT_SCREEN: u32 = 0x1d8;
    const SWAP_TIME: u32 = 0x1e0;
    const FADE_TILE: u32 = 0xa8;
    const PROPERTY_SLOT: u32 = 0x20;
    const PROPERTY: u32 = super::METHODS + PROPERTY_SLOT;
    const NOW: u32 = 73;

    for spec in ["off", "interface"] {
        let mut e = interface_engine(spec);
        let menu = e.mem.alloc(MENU_SIZE);
        e.map(INITIAL_LOAD, WORD);
        e.mem.set_u8(INITIAL_LOAD, 1);
        e.map(TEXTURE_OWNER, WORD);
        let tile = e.mem.alloc(WORD);
        let table = e.mem.alloc(PROPERTY_SLOT + WORD);
        e.mem.set_u32(menu + FADE_TILE, tile);
        e.mem.set_u32(tile, table);
        e.mem.set_u32(table + PROPERTY_SLOT, PROPERTY);
        let model = e.mem.alloc(SEQUENCE + WORD);
        e.mem.set_u32(menu + MODEL_TILE, model);
        let node = menu + SCREEN_LIST;
        e.mem.set_u32(menu + NEXT_SCREEN, node);
        let screen = e.mem.alloc(WORD);
        e.mem.set_u32(node, screen);
        ignore(
            &mut e,
            &[
                FLAG_TEST,
                GUARD_BEGIN,
                FORM_NAME,
                FORMAT,
                POINTER_NEW,
                LOAD_TEXTURE,
                SET_POINTER,
                PROPERTY,
                DROP_POINTER,
                GUARD_END,
            ],
        );
        returns(&mut e, TICK_COUNT, NOW);
        assert_dispatch(&e, spec, SWAP_BACKGROUND);
        let (swapped, steps) = slice_steps(&mut e, SWAP_BACKGROUND, &[menu]);
        assert!(swapped.bool());
        assert_eq!(e.mem.u32(menu + SWAP_TIME), NOW);
        assert_eq!(
            steps,
            [
                SWAP_BACKGROUND,
                FLAG_TEST,
                MODEL_READY,
                WORD_AT_FOUR,
                GUARD_BEGIN,
                NODE_ITEM,
                FORM_NAME,
                FORMAT,
                POINTER_NEW,
                HEAD,
                LOAD_TEXTURE,
                HEAD,
                HEAD,
                SET_POINTER,
                PROPERTY,
                DROP_POINTER,
                GUARD_END,
                TICK_COUNT
            ],
            "{spec}"
        );
    }
}

#[test]
fn safe_zone_fade_keeps_both_guard_calls_stepped() {
    const MENUS_ROOT: u32 = 0x0058_6150;
    const READ_FILE: u32 = 0x00a0_1b00;
    const SET_INT: u32 = 0x0070_0320;
    const IMAGE_NODE: u32 = 0x0056_c7f0;
    const SAFE_ZONE: u32 = 0xb8;
    const SHOW: u32 = 1;

    for spec in ["off", "interface"] {
        let mut e = interface_engine(spec);
        let manager = e.mem.alloc(SAFE_ZONE + WORD);
        let zone = e.mem.alloc(WORD);
        returns(&mut e, READ_FILE, zone);
        ignore(
            &mut e,
            &[MENUS_ROOT, SET_INT, IMAGE_NODE, GUARD_BEGIN, GUARD_END],
        );
        assert_dispatch(&e, spec, TOGGLE_SAFE_ZONE);
        let steps = slice_steps(&mut e, TOGGLE_SAFE_ZONE, &[manager, SHOW]).1;
        assert_eq!(e.mem.u32(manager + SAFE_ZONE), zone);
        assert_eq!(
            steps,
            [
                TOGGLE_SAFE_ZONE,
                MENUS_ROOT,
                READ_FILE,
                SET_INT,
                IMAGE_NODE,
                GUARD_BEGIN,
                GUARD_END
            ],
            "{spec}"
        );
    }
}

const PREPARE: u32 = 0x007a_f610;
const LIST_ADVANCE: u32 = 0x0057_cbe0;
const GET_FLOAT: u32 = 0x00a0_11b0;
const FTOL: u32 = 0x00ec_62c0;
const GET_SEX: u32 = 0x005f_0cc0;
const GET_RACE: u32 = 0x004a_c110;
const FILL_HEADS: u32 = 0x0060_3280;
const FIND_OPTION: u32 = 0x007b_4210;
const EMPTY: u32 = 0x0076_b610;
const SET_ENABLED: u32 = 0x007b_3970;
const ADD_TRAIT: u32 = 0x00a0_0940;
const SET_TRAIT: u32 = 0x0070_0320;
const MENU_TILE: u32 = WORD;
const CURRENT_LIST: u32 = 0x007d_cc00;
const PRESSED_OPTION: u32 = 0xc4;
const OPTION_ID: u32 = WORD;

fn preset_menu(e: &mut Engine) -> u32 {
    const OPTIONS: u32 = 0x30;
    const PRESET: u32 = 0x18;
    const PRESET_HEADS: u32 = 0xdc;
    const ARRAY_SIZE: u32 = 4 * WORD;
    let menu = e.mem.alloc(PRESET_HEADS + ARRAY_SIZE);
    let list = e.mem.alloc(WORD);
    let option = e.mem.alloc(OPTION_ID + WORD);
    let tile = e.mem.alloc(WORD);
    e.mem.set_u32(menu + OPTIONS, list);
    e.mem.set_u32(list, option);
    e.mem.set_u32(option, tile);
    e.mem.set_u32(option + OPTION_ID, PRESET);
    let menu_tile = e.mem.alloc(WORD);
    e.mem.set_u32(menu + MENU_TILE, menu_tile);
    ignore(
        e,
        &[
            ARRAY_CLEAR,
            GET_SEX,
            GET_RACE,
            FILL_HEADS,
            ADD_TRAIT,
            SET_TRAIT,
            GET_FLOAT,
            FTOL,
        ],
    );
    returns(e, EMPTY, 1);
    e.register(LIST_ADVANCE, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    menu
}

fn preset_steps_before_release() -> Vec<u32> {
    const RANGE_ENDPOINTS: usize = 2;
    const CURRENT_VALUE: usize = 1;
    let mut expected = vec![
        CHOOSE_PRESET,
        PREPARE,
        ARRAY_CLEAR,
        GET_SEX,
        GET_RACE,
        FILL_HEADS,
        FIND_OPTION,
        HEAD,
        LIST_ADVANCE,
        EMPTY,
        SET_ENABLED,
        ADD_TRAIT,
        SET_TRAIT,
        HEAD,
        LIST_ADVANCE,
    ];
    expected.extend([GET_FLOAT, FTOL].repeat(RANGE_ENDPOINTS + CURRENT_VALUE + RANGE_ENDPOINTS));
    expected
}

#[test]
fn choosing_a_preset_keeps_lookup_range_and_release_inline() {
    for spec in ["off", "interface"] {
        let mut e = interface_engine(spec);
        let menu = preset_menu(&mut e);
        e.register_double(GET_FLOAT, move |e, a| {
            // Change selection as release reads the menu page so it need not rebuild the face.
            if a[0] == e.mem.u32(menu + MENU_TILE) {
                let option = e.mem.u32(menu + PRESSED_OPTION);
                e.mem.set_u32(option + OPTION_ID, 0);
            }
            Ret::default()
        });
        assert_dispatch(&e, spec, CHOOSE_PRESET);
        let steps = slice_steps(&mut e, CHOOSE_PRESET, &[menu]).1;
        assert_eq!(e.mem.u32(menu + PRESSED_OPTION), 0);
        let mut expected = preset_steps_before_release();
        expected.extend([
            CURRENT_LIST,
            GET_FLOAT,
            WORD_AT_FOUR,
            WORD_AT_FOUR,
            WORD_AT_FOUR,
            WORD_AT_FOUR,
        ]);
        assert_eq!(steps, expected, "{spec}");
    }
}

#[test]
fn preset_release_honors_the_override_without_charging_an_extra_step() {
    const RELEASE: u32 = 0x007b_4b50;

    for spec in ["off", "interface"] {
        let mut e = interface_engine(spec);
        let menu = preset_menu(&mut e);
        let seen = e.mem.alloc(WORD);
        e.register_double(RELEASE, move |e, a| {
            assert_eq!(a, [menu]);
            assert_ne!(e.mem.u32(menu + PRESSED_OPTION), 0);
            e.mem.set_u32(seen, e.mem.u32(seen) + 1);
            Ret::default()
        });
        assert_dispatch(&e, spec, CHOOSE_PRESET);
        let steps = slice_steps(&mut e, CHOOSE_PRESET, &[menu]).1;
        assert_eq!(e.mem.u32(seen), 1, "{spec}");
        assert_eq!(steps, preset_steps_before_release(), "{spec}");
    }
}
