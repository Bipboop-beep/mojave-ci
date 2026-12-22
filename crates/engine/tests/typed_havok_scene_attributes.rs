//! Differential fixtures for Havok scene attributess.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkvisualdebugger_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkvisualdebugger_agent;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;

    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const ERROR_HANDLER: u32 = 0x0126_8360;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const OSTREAM_INT: u32 = 0x00cc_0280;

    const OSTREAM_TEXT: u32 = 0x00cc_01c0;

    const SERVER_FACTORY: u32 = 0x011b_3df0;

    const DOUBLES: u32 = 0x0067_0000;

    type Events = crate::Observations<(&'static str, Vec<u32>)>;

    const SERVER_TABLE: u32 = 0x0065_0000;

    fn install_world(e: &mut Engine, events: &Events) -> u32 {
        e.map(ERROR_HANDLER, 4);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(ERROR_HANDLER, handler);
        e.mem.set_u32(handler, HANDLER_TABLE);
        let mut table = vec![0u32; 9];
        table[3] = DOUBLES;
        table[7] = DOUBLES + 0x10;
        table[8] = DOUBLES + 0x20;
        e.put_vtable(HANDLER_TABLE, &table);
        tag_calls(e, events, DOUBLES, "report", 0);
        tag_calls(e, events, DOUBLES + 0x10, "begin", 0);
        tag_calls(e, events, DOUBLES + 0x20, "end", 0);
        tag_calls(e, events, OSTREAM_CONSTRUCT, "construct", 0);
        for (address, tag) in [(OSTREAM_TEXT, "text"), (OSTREAM_INT, "int")] {
            let kept = events.clone();
            e.register_double(address, move |_, a| {
                kept.borrow_mut().push((tag, a.to_vec()));
                Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                }
            });
        }
        tag_calls(e, events, OSTREAM_DESTRUCT, "destruct", 0);

        e.map(ALLOCATOR_OBJECT, 0x100);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES + 0x30;
        table[3] = DOUBLES + 0x40;
        table[4] = DOUBLES + 0x50;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        let kept = events.clone();
        e.register_double(DOUBLES + 0x30, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let kept = events.clone();
        e.register_double(DOUBLES + 0x40, move |e, a| {
            kept.borrow_mut().push(("buf_alloc", a.to_vec()));
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x50, "free", 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let writer = e.mem.alloc(8);
        e.mem.set_u32(writer, WRITER_TABLE);
        let mut table = vec![0u32; 6];
        table[5] = DOUBLES + 0x60;
        e.put_vtable(WRITER_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x60, "flush", 0);
        tag_calls(e, events, ARCHIVE_STREAM_WRITER, "stream_writer", writer);
        tag_calls(e, events, ARCHIVE_WRITE32U, "write32u", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLAG, "write_flag", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLOAT32, "write_float", 0);
        handler
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    const ALLOCATOR_OBJECT: u32 = 0x0062_0000;

    const ALLOCATOR_TABLE: u32 = 0x0062_1000;

    const HANDLER_TABLE: u32 = 0x0061_0000;

    const WRITER_TABLE: u32 = 0x0064_0000;

    const DEFAULT_STEP: u32 = 0x0101_e57c;

    const DIVIDE64: u32 = 0x00d6_0550;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STEP_EPSILON: u32 = 0x0104_da4c;

    const THOUSAND: u32 = 0x0101_7b70;

    const TICKS_PER_SECOND: u32 = 0x00d6_0580;

    const TICK_COUNTER: u32 = 0x00d6_0570;

    type Lives = Rc<RefCell<HashMap<u32, VecDeque<bool>>>>;

    fn debugger_with(e: &mut Engine, clients: &[(u32, u32)]) -> u32 {
        let this = e.mem.alloc(0x90);
        let data = e.mem.alloc(8 * clients.len() as u32 + 8);
        for (index, (id, client)) in clients.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *id);
            e.mem.set_u32(data + 8 * index as u32 + 4, *client);
        }
        e.mem.set_u32(this + 0x10, data);
        e.mem.set_u32(this + 0x14, clients.len() as u32);
        e.mem
            .set_u32(this + 0x18, 0x4000_0000 + clients.len() as u32 + 4);
        this
    }

    fn install_client(e: &mut Engine, lives: &Lives, answers: &[bool]) -> u32 {
        let client = e.mem.alloc(0x50);
        e.mem.set_u32(client + 0xc, EMBEDDED_TABLE);
        e.mem.set_u32(client + 0x18, client + 0x40);
        lives
            .borrow_mut()
            .insert(client + 0xc, answers.iter().copied().collect());
        client
    }

    fn install_clock(e: &mut Engine, events: &Events) {
        let ticks = Rc::new(RefCell::new(1000u64));
        e.register_double(TICK_COUNTER, move |_, _| {
            let mut now = ticks.borrow_mut();
            let value = *now;
            *now += 100;
            Ret {
                eax: value as u32,
                edx: (value >> 32) as u32,
                ..Ret::default()
            }
        });
        e.register(TICKS_PER_SECOND, |_, _| Ret {
            eax: 10,
            ..Ret::default()
        });
        let kept = events.clone();
        e.register_double(DIVIDE64, move |_, a| {
            kept.borrow_mut().push(("divide", a.to_vec()));
            Ret {
                st0: 0.25,
                ..Ret::default()
            }
        });
        e.map(THOUSAND, 8);
        e.mem.set_f64(THOUSAND, 1000.0);
        e.map(DEFAULT_STEP, 4);
        e.mem.set_f32(DEFAULT_STEP, 16.0);
        e.map(STEP_EPSILON, 4);
        e.mem.set_f32(STEP_EPSILON, 1.0e-6);
    }

    fn install_embedded_table(e: &mut Engine, events: &Events, lives: &Lives) {
        let mut table = vec![0u32; 7];
        table[2] = DOUBLES + 0x70;
        table[4] = DOUBLES + 0x80;
        table[6] = DOUBLES + 0x90;
        e.put_vtable(EMBEDDED_TABLE, &table);
        let lives = lives.clone();
        let kept = events.clone();
        e.register_double(DOUBLES + 0x80, move |_, a| {
            let mut lives = lives.borrow_mut();
            let queue = lives.get_mut(&a[0]).expect("a known client");
            let answer = if queue.len() > 1 {
                queue.pop_front().unwrap()
            } else {
                queue[0]
            };
            kept.borrow_mut()
                .push(("alive", vec![a[0], u32::from(answer)]));
            Ret {
                eax: u32::from(answer),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x90, "send_step", 0);

        e.register(DOUBLES + 0x70, |_, a| Ret {
            eax: if a[1] < 0x100 { a[1] } else { u32::MAX },
            ..Ret::default()
        });
        tag_calls(e, events, DOUBLES + 0xa0, "select", 0);
    }

    fn log_calls_to(e: &mut Engine, addr: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        log
    }

    const EMBEDDED_TABLE: u32 = 0x0063_0000;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLIENT_CONSTRUCT: u32 = 0x00d6_0f30;

    const CLIENT_START: u32 = 0x00d6_0d80;

    const SEND_VERSION_INFORMATION: u32 = 0x00d6_1290;

    fn install_client_factory(e: &mut Engine, events: &Events, lives: &Lives) -> Rc<RefCell<u32>> {
        let mut table = vec![0u32; 5];
        table[2] = DOUBLES + 0x70;
        table[4] = DOUBLES + 0xa0;
        e.put_vtable(FINDER_TABLE, &table);
        let made = Rc::new(RefCell::new(0u32));
        let kept_made = made.clone();
        let lives = lives.clone();
        let kept = events.clone();
        e.register_double(CLIENT_CONSTRUCT, move |e, a| {
            kept.borrow_mut().push(("construct_client", a.to_vec()));
            let client = a[0];
            e.mem.set_u32(client + 8, FINDER_TABLE);
            e.mem.set_u32(client + 0xc, EMBEDDED_TABLE);
            e.mem.set_u32(client + 0x18, client + 0x40);
            lives
                .borrow_mut()
                .insert(client + 0xc, VecDeque::from([true]));
            *kept_made.borrow_mut() = client;
            Ret {
                eax: client,
                ..Ret::default()
            }
        });
        tag_calls(e, events, CLIENT_START, "start", 0);
        tag_calls(e, events, SEND_VERSION_INFORMATION, "version", 0);
        made
    }

    fn install_reserve(e: &mut Engine, events: &Events) {
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            kept.borrow_mut().push(("reserve", a.to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    const FINDER_TABLE: u32 = 0x006a_0000;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const REGISTER_COMMON_PROCESSES: u32 = 0x00d6_1420;

    const STRING_PTR_ASSIGN_TEXT: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;

    const PROCESS_TABLE: u32 = 0x0066_0000;

    #[test]
    fn hk_visual_debugger_serve() {
        Diff::new(entry!(
            0x00cd_0d00,
            hkvisualdebugger_agent::hk_visual_debugger_serve(Ptr, u32)
        ))
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0, 0x00cc_0280])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let _handler = install_world(e, &events);
            let server = e.mem.alloc(8);
            e.mem.set_u32(server, SERVER_TABLE);
            let mut table = vec![0u32; 9];
            table[8] = DOUBLES + 0xb0;
            e.put_vtable(SERVER_TABLE, &table);
            tag_calls(e, &events, DOUBLES + 0xb0, "listen", 0);
            e.map(SERVER_FACTORY, 4);
            e.mem.set_u32(SERVER_FACTORY, DOUBLES + 0xc0);
            tag_calls(e, &events, DOUBLES + 0xc0, "factory", server);
            let this = e.mem.alloc(0x90);
            args![this, 25001u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_step() {
        Diff::new(entry!(
            0x00cd_0ec0,
            hkvisualdebugger_agent::hk_visual_debugger_step(Ptr, f32)
        ))
        .goes_by_address(&[
            0x00cd_0e00,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00cd_0e60,
            0x00d6_0570,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            let _handler = install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            install_clock(e, &events);
            let _removed = log_calls_to(e, REMOVE_REFERENCE);
            let steady = install_client(e, &lives, &[true]);

            let dying = install_client(e, &lives, &[true, true, false]);
            let this = debugger_with(e, &[(0x31, steady), (0x32, dying)]);

            e.mem.set_u32(this, 0x0068_0000);
            let mut table = vec![0u32; 5];
            table[4] = DOUBLES + 0xd0;
            e.put_vtable(0x0068_0000, &table);
            tag_calls(e, &events, DOUBLES + 0xd0, "poll", 0);
            args![this, 0.5f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_shutdown() {
        Diff::new(entry!(
            0x00cd_11a0,
            hkvisualdebugger_agent::hk_visual_debugger_shutdown(Ptr)
        ))
        .goes_by_address(&[
            0x00cd_0e00,
            0x00cd_0e60,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            let _handler = install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            let _removed = log_calls_to(e, REMOVE_REFERENCE);
            let first = install_client(e, &lives, &[true]);
            let second = install_client(e, &lives, &[false]);
            let this = debugger_with(e, &[(0x41, first), (0x42, second)]);
            let server = e.mem.alloc(8);
            e.mem.set_u32(server, SERVER_TABLE);
            let mut table = vec![0u32; 2];
            table[0] = DOUBLES + 0xe0;
            e.put_vtable(SERVER_TABLE, &table);
            tag_calls(e, &events, DOUBLES + 0xe0, "delete_server", 0);
            e.mem.set_u32(this + 8, server);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_poll_for_new_clients() {
        Diff::new(entry!(
            0x00cd_1520,
            hkvisualdebugger_agent::hk_visual_debugger_poll_for_new_clients(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            let _handler = install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            install_reserve(e, &events);
            install_client_factory(e, &events, &lives);
            install_clock(e, &events);
            let this = e.mem.alloc(0x90);

            e.mem.set_u8(this + 0xc, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_hk_visual_debugger() {
        Diff::new(entry!(0x00cd_1780, hkvisualdebugger_agent::hk_visual_debugger_hk_visual_debugger(Ptr, Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00cb_1600,0x00cc_01c0,0x00cc_00e0,0x00d6_1420,0x00cd_12e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let events: Events = Rc::new(RefCell::new(Vec::new()));
        let _handler = install_world(e, &events);
        tag_calls(e, &events, REGISTER_COMMON_PROCESSES, "register", 0);
        tag_calls(e, &events, STRING_PTR_CONSTRUCT, "construct_string", 0);
        tag_calls(e, &events, STRING_PTR_ASSIGN_TEXT, "assign_text", 0);
        tag_calls(e, &events, ADD_REFERENCE, "add_reference", 0);
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            kept.borrow_mut().push(("grow", a.to_vec()));
            let data = e.mem.alloc(16);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });

        let mut table = vec![0u32; 3];
        table[2] = DOUBLES + 0x100;
        e.put_vtable(PROCESS_TABLE, &table);
        tag_calls(e, &events, DOUBLES + 0x100, "attach", 0);
        let process_a = e.mem.alloc(8);
        let process_b = e.mem.alloc(8);
        e.mem.set_u32(process_a, PROCESS_TABLE);
        e.mem.set_u32(process_b, PROCESS_TABLE);
        let array = e.mem.alloc(0x10);
        let words = e.mem.alloc(8);
        e.mem.set_u32(words, process_a);
        e.mem.set_u32(words + 4, process_b);
        e.mem.set_u32(array, words);
        e.mem.set_u32(array + 4, 2);
        let this = e.mem.alloc(0x90);
        e.mem.write(this, &[0xee; 0x90]);
args![this, array, 0x777u32].to_vec()
}).run().assert_same();
    }
}
mod hkxmeshsection_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxmeshsection_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const GET_ELEMENT_DECL: u32 = 0x00e3_df60;

    const GET_VERTEX_DATA_PTR: u32 = 0x00e3_dfb0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_growth(e: &mut Engine) -> (Log, Log) {
        let reserves = log_calls_with(e, ARRAY_RESERVE, |e, a| {
            let new_capacity = a[2];
            move_array(e, a[1], new_capacity, a[3]);
        });
        let grows = log_calls_with(e, ARRAY_RESERVE_MORE, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            move_array(e, a[1], (capacity * 2).max(4), a[2]);
        });
        (reserves, grows)
    }

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn install_vertex_buffer(e: &mut Engine, count: u32, stride: u32) -> (u32, u32) {
        let section = e.mem.alloc(0x20);
        let buffer = e.mem.alloc(0x80);
        e.mem.set_u32(section + 8, buffer);
        e.mem.set_u32(buffer + 0x44, count);
        let declaration = e.mem.alloc(0x10);
        e.mem.set_u32(declaration + 8, stride);
        let data = e.mem.alloc(count.max(1) * stride);
        for vertex in 0..count {
            for lane in 0..4 {
                e.mem.set_u32(
                    data + vertex * stride + 4 * lane,
                    0x1000 * (vertex + 1) + lane,
                );
            }
        }
        e.register_double(GET_ELEMENT_DECL, move |_, a| {
            assert_eq!(a[1..], [1, 0]);
            assert_eq!(a[0], buffer + 0x5c);
            Ret {
                eax: declaration,
                ..Ret::default()
            }
        });
        e.register_double(GET_VERTEX_DATA_PTR, move |_, a| {
            assert_eq!(a[..], [buffer, declaration]);
            Ret {
                eax: data,
                ..Ret::default()
            }
        });
        (section, buffer)
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn log_calls_with(
        e: &mut Engine,
        addr: u32,
        action: impl Fn(&mut Engine, &[u32]) + 'static,
    ) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |e, a| {
            kept.borrow_mut().push(a.to_vec());
            action(e, a);
            Ret::default()
        });
        log
    }

    fn move_array(e: &mut Engine, array: u32, new_capacity: u32, element: u32) {
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let new = e.mem.alloc(new_capacity * element);
        let bytes = e.mem.bytes(old, size * element);
        e.mem.write(new, &bytes);
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, new_capacity);
    }

    fn index_buffer(e: &mut Engine, kind: u8, words16: &[u16], words32: &[u32]) -> u32 {
        let buffer = e.mem.alloc(0x30);
        e.mem.set_u8(buffer + 8, kind);
        let data16 = e.mem.alloc(2 * words16.len() as u32 + 2);
        for (i, word) in words16.iter().enumerate() {
            e.mem.set_u16(data16 + 2 * i as u32, *word);
        }
        e.mem.set_u32(buffer + 0xc, data16);
        e.mem.set_u32(buffer + 0x10, words16.len() as u32);
        let data32 = e.mem.alloc(4 * words32.len() as u32 + 4);
        for (i, word) in words32.iter().enumerate() {
            e.mem.set_u32(data32 + 4 * i as u32, *word);
        }
        e.mem.set_u32(buffer + 0x18, data32);
        e.mem.set_u32(buffer + 0x1c, words32.len() as u32);
        buffer
    }

    fn section_with(e: &mut Engine, buffers: &[u32]) -> u32 {
        let section = e.mem.alloc(0x20);
        let list = e.mem.alloc(4 * buffers.len() as u32 + 4);
        for (i, buffer) in buffers.iter().enumerate() {
            e.mem.set_u32(list + 4 * i as u32, *buffer);
        }
        e.mem.set_u32(section + 0xc, list);
        e.mem.set_u32(section + 0x10, buffers.len() as u32);
        section
    }

    #[test]
    fn hkx_mesh_section_collect_vertex_positions() {
        Diff::new(entry!(
            0x00e6_1480,
            hkxmeshsection_agent::hkx_mesh_section_collect_vertex_positions(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00e3_df60, 0x00e3_dfb0, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_memory(e);
            let (section, _) = install_vertex_buffer(e, 3, 32);
            let (_reserves, _) = install_growth(e);
            let out = e.mem.alloc(0x20);
            let first = e.mem.alloc(16);
            e.mem.set_u32(first, 0xaa);
            e.mem.set_u32(out, first);
            e.mem.set_u32(out + 4, 1);
            e.mem.set_u32(out + 8, 2);
            args![section, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkx_mesh_section_append_geometry() {
        Diff::new(entry!(
            0x00e6_1530,
            hkxmeshsection_agent::hkx_mesh_section_append_geometry(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00e6_1480, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install_memory(e);
            let (_, _grows) = install_growth(e);
            let list16 = index_buffer(e, 1, &[0, 1, 2, 2, 1, 3], &[]);
            let list32 = index_buffer(e, 1, &[], &[5, 6, 7]);
            let strip = index_buffer(e, 2, &[0, 1, 2, 3, 4], &[]);
            let strip32 = index_buffer(e, 2, &[], &[9, 8, 7, 6]);
            let section = section_with(e, &[list16, list32, strip, strip32]);
            let geometry = e.mem.alloc(0x20);
            args![section, geometry, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkvisualdebugger_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkvisualdebugger_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn debugger_with(e: &mut Engine, clients: &[(u32, u32)]) -> u32 {
        let this = e.mem.alloc(0x90);
        let data = e.mem.alloc(8 * clients.len() as u32 + 8);
        for (index, (id, client)) in clients.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *id);
            e.mem.set_u32(data + 8 * index as u32 + 4, *client);
        }
        e.mem.set_u32(this + 0x10, data);
        e.mem.set_u32(this + 0x14, clients.len() as u32);
        e.mem
            .set_u32(this + 0x18, 0x4000_0000 + clients.len() as u32 + 4);
        this
    }

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn log_calls_to(e: &mut Engine, addr: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        log
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hk_visual_debugger_delete_client() {
        Diff::new(entry!(
            0x00cd_0e60,
            hkvisualdebugger_dispatch::hk_visual_debugger_delete_client(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _removed = log_calls_to(e, REMOVE_REFERENCE);
            let this = debugger_with(e, &[(0x11, 0x21), (0, 0x22), (0x13, 0)]);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxattributeholder_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxattributeholder_dispatch;
    const STRING_CASECMP: u32 = 0x00cb_0fe0;

    fn group_with(e: &mut Engine, attributes: &[(&str, u32)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(8 * attributes.len() as u32 + 8);
        for (index, (name, value)) in attributes.iter().enumerate() {
            let text = put_text(e, name.as_bytes());
            e.mem.set_u32(data + 8 * index as u32, text | 1);
            e.mem.set_u32(data + 8 * index as u32 + 4, *value);
        }
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, attributes.len() as u32);
        this
    }

    fn install_casecmp(e: &mut Engine) {
        e.register(STRING_CASECMP, |e, a| {
            let left: Vec<u8> = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right: Vec<u8> = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });
    }

    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
    }

    #[test]
    fn the_name_search_ignores_case_and_the_flag_bit() {
        Diff::new(entry!(0x00e5_c490, hkxattributeholder_dispatch::the_name_search_ignores_case_and_the_flag_bit(Ptr, u32) -> i32))

            .goes_by_address(&[0x00cb_0fe0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                install_casecmp(e);
                let this = group_with(e, &[("Alpha", 1), ("Beta", 2)]);
                let wanted = put_text(e, b"BETA");
                args![this, wanted].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkxenvironment_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxenvironment_dispatch;
    const STRING_CASECMP: u32 = 0x00cb_0fe0;

    fn environment(e: &mut Engine, names: &[&str]) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * 4);
        for (index, name) in names.iter().enumerate() {
            let text = put_text(e, name.as_bytes());

            e.mem.set_u32(data + 8 * index as u32, text | 1);
            e.mem
                .set_u32(data + 8 * index as u32 + 4, 0x7000 + index as u32);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, names.len() as u32);
        e.mem.set_u32(this + 0x10, 4);
        (this, data)
    }

    fn install_casecmp(e: &mut Engine) {
        e.register(STRING_CASECMP, |e, a| {
            let left: Vec<u8> = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right: Vec<u8> = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });
    }

    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
    }

    #[test]
    fn hkx_environment_find_variable_by_name() {
        Diff::new(entry!(0x00e3_f230, hkxenvironment_dispatch::hkx_environment_find_variable_by_name(Ptr, u32) -> i32))

            .goes_by_address(&[0x00cb_0fe0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                install_casecmp(e);
                let (this, _) = environment(e, &["Alpha", "Beta", "Gamma"]);
                let beta = put_text(e, b"BETA");
                let _missing = put_text(e, b"delta");
                args![this, beta].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkxmaterial_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxmaterial_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HOLDER_DESTRUCT: u32 = 0x00e3_eaa0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_material_destructor() {
        Diff::new(entry!(
            0x00e3_f110,
            hkxmaterial_dispatch::hkx_material_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00e3_eaa0, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_frees, _) = install_memory(e);
            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
            let _holder = log_calls(e, HOLDER_DESTRUCT, 0);
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x7c, 0x7777);

            let refs = e.mem.alloc(8);
            e.mem.set_u32(refs, 0x4001);
            e.mem.set_u32(this + 0x70, refs);
            e.mem.set_u32(this + 0x74, 2);
            e.mem.set_u32(this + 0x78, 4);

            let entries = e.mem.alloc(0x18);
            e.mem.set_u32(entries, 0x5001);
            e.mem.set_u32(entries + 0xc, 0x5002);
            e.mem.set_u32(this + 0x18, entries);
            e.mem.set_u32(this + 0x1c, 2);
            e.mem.set_u32(this + 0x20, 6);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxmaterialshaderset_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxmaterialshaderset_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn the_references_are_released_and_the_array_given_back() {
        Diff::new(entry!(
            0x00e4_ae90,
            hkxmaterialshaderset_dispatch::the_references_are_released_and_the_array_given_back(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_frees, _) = install_memory(e);
            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let this = e.mem.alloc(0x20);
            let refs = e.mem.alloc(12);
            e.mem.set_u32(refs, 0x11);
            e.mem.set_u32(refs + 4, 0);
            e.mem.set_u32(refs + 8, 0x33);
            e.mem.set_u32(this + 8, refs);
            e.mem.set_u32(this + 0xc, 3);
            e.mem.set_u32(this + 0x10, 5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxmesh_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxmesh_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn the_two_reference_arrays_are_cleared_in_order() {
        Diff::new(entry!(
            0x00e4_ad10,
            hkxmesh_dispatch::the_two_reference_arrays_are_cleared_in_order(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_frees, _) = install_memory(e);
            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let this = e.mem.alloc(0x30);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first, 0xa1);
            e.mem.set_u32(first + 4, 0xa2);
            e.mem.set_u32(this + 0x14, first);
            e.mem.set_u32(this + 0x18, 2);
            e.mem.set_u32(this + 0x1c, 2);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, 0xb1);
            e.mem.set_u32(this + 8, second);
            e.mem.set_u32(this + 0xc, 1);
            e.mem.set_u32(this + 0x10, 0x8000_0002);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxmeshsectionclass_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxmeshsectionclass_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn both_arrays_and_both_references_are_released_in_order() {
        Diff::new(entry!(
            0x00e0_1f70,
            hkxmeshsectionclass_dispatch::both_arrays_and_both_references_are_released_in_order(
                Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_frees, _) = install_memory(e);
            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let this = e.mem.alloc(0x30);
            let array_a = e.mem.alloc(8);
            e.mem.set_u32(array_a, 0xa1);
            e.mem.set_u32(array_a + 4, 0xa2);
            e.mem.set_u32(this + 0x1c, array_a);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x24, 4);
            e.mem.set_u32(this + 0x18, 0xc1);
            let array_b = e.mem.alloc(4);
            e.mem.set_u32(array_b, 0xb1);
            e.mem.set_u32(this + 0xc, array_b);
            e.mem.set_u32(this + 0x10, 1);
            e.mem.set_u32(this + 0x14, 3);
            e.mem.set_u32(this + 8, 0xd1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxnode_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxnode_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HOLDER_DESTRUCT: u32 = 0x00e3_eaa0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_node_destructor() {
        Diff::new(entry!(
            0x00e3_ed80,
            hkxnode_dispatch::hkx_node_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00e3_eaa0, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_frees, _) = install_memory(e);
            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
            let _holder = log_calls(e, HOLDER_DESTRUCT, 0);
            let this = e.mem.alloc(0x50);

            let pairs = e.mem.alloc(16);
            e.mem.set_u32(this + 0x34, pairs);
            e.mem.set_u32(this + 0x38, 2);
            e.mem.set_u32(this + 0x3c, 0x4000_0004);
            let refs = e.mem.alloc(8);
            e.mem.set_u32(refs, 0x21);
            e.mem.set_u32(refs + 4, 0x22);
            e.mem.set_u32(this + 0x28, refs);
            e.mem.set_u32(this + 0x2c, 2);
            e.mem.set_u32(this + 0x30, 3);
            let big = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x1c, big);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x24, 2);
            e.mem.set_u32(this + 0x18, 0x99);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxnodeselectionsetclass_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxnodeselectionsetclass_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HOLDER_DESTRUCT: u32 = 0x00e3_eaa0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_node_selection_set_destructor() {
        Diff::new(entry!(
            0x00e0_1d40,
            hkxnodeselectionsetclass_dispatch::hkx_node_selection_set_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00e3_eaa0, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_frees, _) = install_memory(e);
            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
            let _holder = log_calls(e, HOLDER_DESTRUCT, 0);
            let this = e.mem.alloc(0x30);
            let refs = e.mem.alloc(8);
            e.mem.set_u32(refs, 0x41);
            e.mem.set_u32(this + 0x14, refs);
            e.mem.set_u32(this + 0x18, 2);
            e.mem.set_u32(this + 0x1c, 6);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxscene_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxscene_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_scene_destructor() {
        Diff::new(entry!(
            0x00e4_a750,
            hkxscene_dispatch::hkx_scene_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_frees, _) = install_memory(e);
            let _removed = log_calls(e, REMOVE_REFERENCE, 0);
            let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
            let this = e.mem.alloc(0xb0);

            let first = e.mem.alloc(4);
            e.mem.set_u32(first, 0x1a);
            e.mem.set_u32(this + 0x18, first);
            e.mem.set_u32(this + 0x1c, 1);
            e.mem.set_u32(this + 0x20, 2);
            let last = e.mem.alloc(4);
            e.mem.set_u32(last, 0x2b);
            e.mem.set_u32(this + 0x6c, last);
            e.mem.set_u32(this + 0x70, 1);
            e.mem.set_u32(this + 0x74, 3);
            e.mem.set_u32(this + 0x14, 0x77);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxvertexbuffer_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxvertexbuffer_dispatch;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0021;

    fn relocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let new = e.mem.alloc(capacity * element_size);
        let size = e.mem.u32(array + 4);
        if size <= capacity {
            let old = e.mem.u32(array);
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    fn wanted_description(e: &mut Engine, elements: &[(u16, u16)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0xc * elements.len().max(1) as u32);
        for (i, &(kind, usage)) in elements.iter().enumerate() {
            let at = data + 0xc * i as u32;
            e.mem.set_u16(at + 4, kind);
            e.mem.set_u16(at + 6, usage);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }

    #[test]
    fn hkx_vertex_description_get_element_decl() {
        Diff::new(entry!(0x00e3_df60, hkxvertexbuffer_dispatch::hkx_vertex_description_get_element_decl(Ptr, u16, i32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[1,2,3,0x10002])]).setup(|e, c| {
                e.map(0x0100_0000, 0x0030_0000);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(MEM_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                e.register_double(MEM_SET, |e, a| {
                    e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
                    Ret::default()
                });
                e.register_double(ARRAY_GROW, |e, a| {
                    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                    relocate(e, a[1], (capacity * 2).max(4), a[2]);
                    Ret::default()
                });
                e.register_double(ARRAY_RESERVE, |e, a| {
                    relocate(e, a[1], a[2], a[3]);
                    Ret::default()
                });

                let description = wanted_description(e, &[(6, 1), (4, 2), (6, 1)]);
                let _data = e.mem.u32(description);
                args![description,c.word(0),0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkversionutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkversionutil_link;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCT: u32 = 0x00a2_9680;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn install_router(e: &mut Engine, events: &Events) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator_b = e.mem.alloc(8);
        let allocator_c = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator_b);
        e.mem.set_u32(router + 0xc, allocator_c);
        e.mem.set_u32(allocator_b, ROUTER_TABLE_B);
        e.mem.set_u32(allocator_c, ROUTER_TABLE_C);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES;
        table[4] = DOUBLES + 0x10;
        e.put_vtable(ROUTER_TABLE_B, &table);
        let mut table = vec![0u32; 5];
        table[4] = DOUBLES + 0x20;
        e.put_vtable(ROUTER_TABLE_C, &table);
        let kept = events.clone();
        e.register_double(DOUBLES, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x10, "free", 0);
        tag_calls(e, events, DOUBLES + 0x20, "free_temporary", 0);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (allocator_b, allocator_c)
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    const DOUBLES: u32 = 0x0064_0000;

    const ROUTER_TABLE_B: u32 = 0x0062_0000;

    const ROUTER_TABLE_C: u32 = 0x0062_1000;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const COPIER_CONSTRUCT: u32 = 0x00e0_3120;

    const COPIER_COPY_OBJECT: u32 = 0x00e0_4920;

    const COPIER_DESTRUCT: u32 = 0x00e0_3160;

    const LAYOUT_CONSTRUCT_FROM_RULES: u32 = 0x00dc_1680;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MEM_CPY: u32 = 0x00cb_1260;

    const OSTREAM_CONSTRUCT_FROM_ARRAY: u32 = 0x00cc_0630;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    fn install_copy_doubles(
        e: &mut Engine,
        events: &Events,
        bytes_per_copy: u32,
    ) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let stream_array = Rc::new(Cell::new(0u32));
        let kept = stream_array.clone();
        let log = events.clone();
        e.register_double(OSTREAM_CONSTRUCT_FROM_ARRAY, move |e, a| {
            log.borrow_mut().push(("stream", a.to_vec()));
            kept.set(a[1]);
            e.mem.set_u32(a[0] + 8, 0x7a7a_0000);
            Ret::default()
        });
        for (address, tag) in [
            (LAYOUT_CONSTRUCT_FROM_RULES, "layout"),
            (MAP_RESERVE, "map_reserve"),
            (MAP_INSERT, "map_insert"),
            (MAP_CLEAR_AND_DEALLOCATE, "map_clear"),
            (MAP_DESTRUCT, "map_destruct"),
            (COPIER_DESTRUCT, "copier_destruct"),
            (RELOCATION_INFO_DESTRUCT, "relocations_destruct"),
            (OSTREAM_DESTRUCT, "stream_destruct"),
            (COPIER_CONSTRUCT, "copier"),
        ] {
            tag_calls(e, events, address, tag, 0);
        }
        e.register_double(MEM_CPY, {
            let log = events.clone();
            move |e, a| {
                log.borrow_mut().push(("memcpy", a.to_vec()));
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            }
        });
        let copies = Rc::new(RefCell::new(Vec::new()));
        let kept_copies = copies.clone();
        let array = stream_array.clone();
        e.register_double(COPIER_COPY_OBJECT, move |e, a| {
            kept_copies.borrow_mut().push(a.to_vec());
            if bytes_per_copy == 0 {
                return Ret::default();
            }
            let bytes = array.get();
            let size = e.mem.u32(bytes + 4);
            if e.mem.u32(bytes) == 0 {
                let data = e.mem.alloc(256);
                e.mem.set_u32(bytes, data);
                e.mem.set_u32(bytes + 8, 0x4000_0100);
            }
            let data = e.mem.u32(bytes);
            for byte in 0..bytes_per_copy {
                e.mem
                    .set_u8(data + size + byte, (a[1] as u8).wrapping_add(byte as u8));
            }
            e.mem.set_u32(bytes + 4, size + bytes_per_copy);

            let relocations = a[5];
            let fixups = e.mem.alloc(64);
            e.mem.set_u32(relocations, fixups);
            e.mem.set_u32(relocations + 4, 1);
            e.mem.set_u32(fixups, 4);
            e.mem.set_u32(fixups + 4, 0x10);
            let imports = e.mem.alloc(64);
            e.mem.set_u32(relocations + 0xc, imports);
            e.mem.set_u32(relocations + 0x10, 1);
            e.mem.set_u32(imports, 8);
            e.mem.set_u32(imports + 4, 0x99);
            Ret::default()
        });
        copies
    }

    fn install_sink(e: &mut Engine, events: &Events) -> Ptr {
        let sink = e.mem.alloc(8);
        e.mem.set_u32(sink, SINK_TABLE);
        let mut table = vec![0u32; 6];
        table[4] = DOUBLES + 0x40;
        table[5] = DOUBLES + 0x50;
        e.put_vtable(SINK_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x40, "sink_block", 0);
        tag_calls(e, events, DOUBLES + 0x50, "sink_import", 0);
        Ptr::new(sink)
    }

    fn object_arrays(e: &mut Engine, count: u32) -> (Ptr, Ptr, Ptr) {
        let records = e.mem.alloc(0x10);
        let record_data = e.mem.alloc(8 * count + 8);
        let offsets = e.mem.alloc(0x10);
        let offset_data = e.mem.alloc(8 * count + 8);
        let indices = e.mem.alloc(0x10);
        let index_data = e.mem.alloc(4 * count + 4);
        for index in 0..count {
            e.mem.set_u32(record_data + 8 * index, 0x100 * (index + 1));
            e.mem
                .set_u32(record_data + 8 * index + 4, 0x200 * (index + 1));
            e.mem.set_u32(offset_data + 8 * index + 4, 0x5000 + index);
            e.mem.set_u32(index_data + 4 * index, index);
        }
        e.mem.set_u32(records, record_data);
        e.mem.set_u32(records + 4, count);
        e.mem.set_u32(offsets, offset_data);
        e.mem.set_u32(offsets + 4, count);
        e.mem.set_u32(indices, index_data);
        e.mem.set_u32(indices + 4, count);
        (Ptr::new(records), Ptr::new(offsets), Ptr::new(indices))
    }

    const SINK_TABLE: u32 = 0x0063_0000;

    #[test]
    fn hk_version_util_copy_objects() {
        Diff::new(entry!(0x00dc_15a0, hkversionutil_link::hk_version_util_copy_objects(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00dc_12c0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let events: Events = Rc::new(RefCell::new(Vec::new()));
        install_router(e, &events);
        install_copy_doubles(e, &events, 0);
        let sink = install_sink(e, &events);
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            kept.borrow_mut().push(("reserve", a.to_vec()));
            let data = e.mem.alloc(4 * a[2]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let (records, offsets, _) = object_arrays(e, 3);
args![records, offsets, sink].to_vec()
}).run().assert_same();
    }
}
mod hkvisualdebugger_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkvisualdebugger_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;

    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const ERROR_HANDLER: u32 = 0x0126_8360;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const OSTREAM_INT: u32 = 0x00cc_0280;

    const OSTREAM_TEXT: u32 = 0x00cc_01c0;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const DOUBLES: u32 = 0x0067_0000;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    const PROCESS_TABLE: u32 = 0x0066_0000;

    fn install_world(e: &mut Engine, events: &Events) -> u32 {
        e.map(ERROR_HANDLER, 4);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(ERROR_HANDLER, handler);
        e.mem.set_u32(handler, HANDLER_TABLE);
        let mut table = vec![0u32; 9];
        table[3] = DOUBLES;
        table[7] = DOUBLES + 0x10;
        table[8] = DOUBLES + 0x20;
        e.put_vtable(HANDLER_TABLE, &table);
        tag_calls(e, events, DOUBLES, "report", 0);
        tag_calls(e, events, DOUBLES + 0x10, "begin", 0);
        tag_calls(e, events, DOUBLES + 0x20, "end", 0);
        tag_calls(e, events, OSTREAM_CONSTRUCT, "construct", 0);
        for (address, tag) in [(OSTREAM_TEXT, "text"), (OSTREAM_INT, "int")] {
            let kept = events.clone();
            e.register_double(address, move |_, a| {
                kept.borrow_mut().push((tag, a.to_vec()));
                Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                }
            });
        }
        tag_calls(e, events, OSTREAM_DESTRUCT, "destruct", 0);

        e.map(ALLOCATOR_OBJECT, 0x100);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES + 0x30;
        table[3] = DOUBLES + 0x40;
        table[4] = DOUBLES + 0x50;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        let kept = events.clone();
        e.register_double(DOUBLES + 0x30, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let kept = events.clone();
        e.register_double(DOUBLES + 0x40, move |e, a| {
            kept.borrow_mut().push(("buf_alloc", a.to_vec()));
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x50, "free", 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let writer = e.mem.alloc(8);
        e.mem.set_u32(writer, WRITER_TABLE);
        let mut table = vec![0u32; 6];
        table[5] = DOUBLES + 0x60;
        e.put_vtable(WRITER_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x60, "flush", 0);
        tag_calls(e, events, ARCHIVE_STREAM_WRITER, "stream_writer", writer);
        tag_calls(e, events, ARCHIVE_WRITE32U, "write32u", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLAG, "write_flag", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLOAT32, "write_float", 0);
        handler
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    const ALLOCATOR_OBJECT: u32 = 0x0062_0000;

    const ALLOCATOR_TABLE: u32 = 0x0062_1000;

    const HANDLER_TABLE: u32 = 0x0061_0000;

    const WRITER_TABLE: u32 = 0x0064_0000;

    #[test]
    fn hk_visual_debugger_destructor() {
        Diff::new(entry!(
            0x00cd_1970,
            hkvisualdebugger_link::hk_visual_debugger_destructor(Ptr)
        ))
        .goes_by_address(&[0x00cb_0c00, 0x00c8_5750, 0x00cd_11a0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            install_world(e, &events);
            tag_calls(e, &events, STRING_PTR_DESTRUCT, "destroy_string", 0);
            tag_calls(e, &events, REMOVE_REFERENCE, "remove", 0);
            let mut table = vec![0u32; 3];
            table[2] = DOUBLES + 0x100;
            e.put_vtable(PROCESS_TABLE, &table);
            tag_calls(e, &events, DOUBLES + 0x100, "detach", 0);
            let process = e.mem.alloc(8);
            e.mem.set_u32(process, PROCESS_TABLE);
            let words = e.mem.alloc(4);
            e.mem.set_u32(words, process);
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x1c, words);
            e.mem.set_u32(this + 0x20, 1);
            e.mem.set_u32(this + 0x24, 6);
            e.mem.set_u32(this + 0x4c, 0x777);

            e.mem.set_u32(this + 0x50, 0x2000);
            e.mem.set_u32(this + 0x54, 2);
            e.mem.set_u32(this + 0x58, 4);
            e.mem.set_u32(this + 0x40, 0x3000);
            e.mem.set_u32(this + 0x44, 1);
            e.mem.set_u32(this + 0x48, 3);
            e.mem.set_u32(this + 0x34, 0x4000);
            e.mem.set_u32(this + 0x38, 1);
            e.mem.set_u32(this + 0x3c, 2);
            e.mem.set_u32(this + 0x28, 0x5000);
            e.mem.set_u32(this + 0x2c, 1);
            e.mem.set_u32(this + 0x30, 5);
            e.mem.set_u32(this + 0x10, 0x6000);
            e.mem.set_u32(this + 0x14, 0);
            e.mem.set_u32(this + 0x18, 7);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxattributegroup_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxattributegroup_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_MOVE: u32 = 0x00d2_cc70;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_PTR_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn install_array_doubles(e: &mut Engine, events: &Events) {
        tag_calls(e, events, STRING_PTR_DESTRUCT, "destroy", 0);
        tag_calls(e, events, REMOVE_REFERENCE, "remove", 0);
        tag_calls(e, events, ADD_REFERENCE, "add", 0);
        let kept = events.clone();
        e.register_double(STRING_PTR_COPY_CONSTRUCT, move |e, a| {
            kept.borrow_mut().push(("copy", a.to_vec()));
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            Ret::default()
        });
        let kept = events.clone();
        e.register_double(MEM_MOVE, move |e, a| {
            kept.borrow_mut().push(("move", a.to_vec()));
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
    }

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_attribute_group_assign() {
        Diff::new(entry!(0x00e5_cce0, hkxattributegroup_link::hkx_attribute_group_assign(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750, 0x00cb_0c00, 0x00e5_cec0, 0x00cb_0c30]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_memory(e);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        install_array_doubles(e, &events);
        tag_calls(e, &events, STRING_PTR_ASSIGN, "assign", 0);
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data, 0x91);
        e.mem.set_u32(data + 4, 0xa1);
        e.mem.set_u32(data + 8, 0x92);
        e.mem.set_u32(data + 12, 0xa2);
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, 2);
        e.mem.set_u32(this + 0xc, 4);
        let other = e.mem.alloc(0x10);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, 0xb1);
        e.mem.set_u32(source + 4, 0xc1);
        e.mem.set_u32(other + 4, source);
        e.mem.set_u32(other + 8, 1);
args![this, other].to_vec()
}).run().assert_same();
    }
}
mod hkxattributeholder_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxattributeholder_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const REF_PTR_COPY: u32 = 0x00d4_7750;

    const REF_VARIANT_GET_CLASS: u32 = 0x00d4_77a0;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_CASECMP: u32 = 0x00cb_0fe0;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn group_with(e: &mut Engine, attributes: &[(&str, u32)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(8 * attributes.len() as u32 + 8);
        for (index, (name, value)) in attributes.iter().enumerate() {
            let text = put_text(e, name.as_bytes());
            e.mem.set_u32(data + 8 * index as u32, text | 1);
            e.mem.set_u32(data + 8 * index as u32 + 4, *value);
        }
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, attributes.len() as u32);
        this
    }

    fn install_casecmp(e: &mut Engine) {
        e.register(STRING_CASECMP, |e, a| {
            let left: Vec<u8> = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right: Vec<u8> = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });
    }

    fn install_class_doubles(e: &mut Engine) {
        e.register(REF_VARIANT_GET_CLASS, |e, a| {
            let object = e.mem.u32(a[0]);
            Ret {
                eax: e.mem.u32(object),
                ..Ret::default()
            }
        });
        e.register(CLASS_GET_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
    }

    fn install_ref_copy(e: &mut Engine, events: &Events) {
        let kept = events.clone();
        e.register_double(REF_PTR_COPY, move |e, a| {
            kept.borrow_mut().push(("copy", a.to_vec()));
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }

    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn hkx_attribute_holder_find_attribute_object_by_name() {
        Diff::new(entry!(0x00e5_c540, hkxattributeholder_link::hkx_attribute_holder_find_attribute_object_by_name(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00e5_c4d0,0x00d4_77a0,0x00d4_6d40,0x00cb_0fe0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_casecmp(e);
        install_class_doubles(e);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        tag_calls(e, &events, ADD_REFERENCE, "add", 0);
        tag_calls(e, &events, REMOVE_REFERENCE, "remove", 0);
        install_ref_copy(e, &events);


        let class_name = put_text(e, b"hkQuaternion");
        let class = e.mem.alloc(8);
        e.mem.set_u32(class, class_name);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, class);
        let this = group_with(e, &[("rot", object)]);
        let name = put_text(e, b"ROT");

        let wanted_name = put_text(e, b"HKQUATERNION");
        let wanted = e.mem.alloc(8);
        e.mem.set_u32(wanted, wanted_name);


        let _frame = e.next_stack_local(0x10);
args![this, name, wanted].to_vec()
}).run().assert_same();
    }
}
mod hkxvertexbuffer_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxvertexbuffer_link;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0021;

    fn buffer(e: &mut Engine, elements: &[(u16, u16)], count: i32) -> u32 {
        let wanted = wanted_description(e, elements);
        let buffer = e.mem.alloc(0x70);
        e.call(0x00e3_e3a0, &args![buffer, count, wanted]);
        buffer
    }

    fn fill(e: &mut Engine, buffer: u32, array: u32, len: u32, seed: u8) {
        let data = e.mem.u32(buffer + array);
        for i in 0..len {
            e.mem.set_u8(data + i, seed.wrapping_add(i as u8));
        }
    }

    fn relocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let new = e.mem.alloc(capacity * element_size);
        let size = e.mem.u32(array + 4);
        if size <= capacity {
            let old = e.mem.u32(array);
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    fn wanted_description(e: &mut Engine, elements: &[(u16, u16)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0xc * elements.len().max(1) as u32);
        for (i, &(kind, usage)) in elements.iter().enumerate() {
            let at = data + 0xc * i as u32;
            e.mem.set_u16(at + 4, kind);
            e.mem.set_u16(at + 6, usage);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }

    #[test]
    fn hkx_vertex_buffer_copy_vertex() {
        Diff::new(entry!(
            0x00e3_e030,
            hkxvertexbuffer_link::hkx_vertex_buffer_copy_vertex(Ptr, Ptr, i32, i32)
        ))
        .goes_by_address(&[
            0x00e3_df60,
            0x00e3_dee0,
            0x00cb_1280,
            0x00e3_dfb0,
            0x00e3_e020,
            0x00cb_1260,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register_double(MEM_SET, |e, a| {
                e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                relocate(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                relocate(e, a[1], a[2], a[3]);
                Ret::default()
            });

            let source = buffer(e, &[(4, 2), (6, 1), (1, 3)], 2);
            let this = buffer(e, &[(6, 1), (4, 2), (2, 9), (1, 3)], 3);
            fill(e, source, 0x14, 8, 0x10);
            fill(e, source, 0x08, 32, 0x40);
            fill(e, source, 0x38, 8, 0x70);

            args![this, source, 1i32, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxvertexbuffer_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxvertexbuffer_query;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0021;

    fn relocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let new = e.mem.alloc(capacity * element_size);
        let size = e.mem.u32(array + 4);
        if size <= capacity {
            let old = e.mem.u32(array);
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn hkx_vertex_buffer_get_vertex_data_ptr() {
        Diff::new(entry!(0x00e3_dfb0, hkxvertexbuffer_query::hkx_vertex_buffer_get_vertex_data_ptr(Ptr, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        e.register_double(MEM_SET, |e, a| {
            e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
            Ret::default()
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
            relocate(e, a[1], (capacity * 2).max(4), a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE, |e, a| {
            relocate(e, a[1], a[2], a[3]);
            Ret::default()
        });

        let this = e.mem.alloc(0x70);
        for (offset, value) in [
            (0x38, 0x1000),
            (0x2c, 0x2000),
            (0x20, 0x3000),
            (0x14, 0x4000),
            (0x08, 0x5000),
        ] {
            e.mem.set_u32(this + offset, value);
        }
        let element = e.mem.alloc(0x10);
        e.mem.set_u32(element, 0x24);
        let (kind, _expected) = [
            (1, 0x1024),
            (2, 0x2024),
            (3, 0x3024),
            (4, 0x4024),
            (5, 0x4024),
            (6, 0x5024),
            (7, 0x5024),
            (0, 0),
            (8, 0),
        ][0];
            e.mem.set_u16(element + 4, kind);
args![this, element].to_vec()
}).run().assert_same();
    }
}
mod hkvisualdebugger_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkvisualdebugger_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;

    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ERROR_HANDLER: u32 = 0x0126_8360;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const OSTREAM_INT: u32 = 0x00cc_0280;

    const OSTREAM_TEXT: u32 = 0x00cc_01c0;

    fn log_calls_to(e: &mut Engine, addr: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        log
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn install_world(e: &mut Engine, events: &Events) -> u32 {
        e.map(ERROR_HANDLER, 4);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(ERROR_HANDLER, handler);
        e.mem.set_u32(handler, HANDLER_TABLE);
        let mut table = vec![0u32; 9];
        table[3] = DOUBLES;
        table[7] = DOUBLES + 0x10;
        table[8] = DOUBLES + 0x20;
        e.put_vtable(HANDLER_TABLE, &table);
        tag_calls(e, events, DOUBLES, "report", 0);
        tag_calls(e, events, DOUBLES + 0x10, "begin", 0);
        tag_calls(e, events, DOUBLES + 0x20, "end", 0);
        tag_calls(e, events, OSTREAM_CONSTRUCT, "construct", 0);
        for (address, tag) in [(OSTREAM_TEXT, "text"), (OSTREAM_INT, "int")] {
            let kept = events.clone();
            e.register_double(address, move |_, a| {
                kept.borrow_mut().push((tag, a.to_vec()));
                Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                }
            });
        }
        tag_calls(e, events, OSTREAM_DESTRUCT, "destruct", 0);

        e.map(ALLOCATOR_OBJECT, 0x100);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES + 0x30;
        table[3] = DOUBLES + 0x40;
        table[4] = DOUBLES + 0x50;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        let kept = events.clone();
        e.register_double(DOUBLES + 0x30, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let kept = events.clone();
        e.register_double(DOUBLES + 0x40, move |e, a| {
            kept.borrow_mut().push(("buf_alloc", a.to_vec()));
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x50, "free", 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let writer = e.mem.alloc(8);
        e.mem.set_u32(writer, WRITER_TABLE);
        let mut table = vec![0u32; 6];
        table[5] = DOUBLES + 0x60;
        e.put_vtable(WRITER_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x60, "flush", 0);
        tag_calls(e, events, ARCHIVE_STREAM_WRITER, "stream_writer", writer);
        tag_calls(e, events, ARCHIVE_WRITE32U, "write32u", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLAG, "write_flag", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLOAT32, "write_float", 0);
        handler
    }

    const ALLOCATOR_OBJECT: u32 = 0x0062_0000;

    const ALLOCATOR_TABLE: u32 = 0x0062_1000;

    const DOUBLES: u32 = 0x0067_0000;

    const HANDLER_TABLE: u32 = 0x0061_0000;

    const WRITER_TABLE: u32 = 0x0064_0000;

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn the_key_removal_calls_the_listeners_only_when_it_found_the_key() {
        Diff::new(entry!(
            0x00cd_10a0,
            hkvisualdebugger_sdk::the_key_removal_calls_the_listeners_only_when_it_found_the_key(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _listener_a = log_calls_to(e, 0x0069_0000);
            let _listener_b = log_calls_to(e, 0x0069_0010);
            let this = e.mem.alloc(0x50);
            let entries = e.mem.alloc(48);
            for (index, key) in [0x5u32, 0x6, 0x7].iter().enumerate() {
                e.mem.set_u32(entries + 12 * index as u32, *key);
                e.mem.set_u32(entries + 12 * index as u32 + 4, 0x100 + *key);
                e.mem.set_u32(entries + 12 * index as u32 + 8, 0x200 + *key);
            }
            e.mem.set_u32(this + 0x28, entries);
            e.mem.set_u32(this + 0x2c, 3);
            let functions = e.mem.alloc(8);
            e.mem.set_u32(functions, 0x0069_0000);
            e.mem.set_u32(functions + 4, 0x0069_0010);
            let users = e.mem.alloc(8);
            e.mem.set_u32(users, 0xa1);
            e.mem.set_u32(users + 4, 0xa2);
            e.mem.set_u32(this + 0x34, functions);
            e.mem.set_u32(this + 0x38, 2);
            e.mem.set_u32(this + 0x40, users);
            e.mem.set_u32(this + 0x44, 2);
            args![this, 0x9u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_listener_removal_takes_the_function_and_its_user_word() {
        Diff::new(entry!(
            0x00cd_1140,
            hkvisualdebugger_sdk::the_listener_removal_takes_the_function_and_its_user_word(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x50);
            let functions = e.mem.alloc(12);
            let users = e.mem.alloc(12);
            for index in 0..3u32 {
                e.mem.set_u32(functions + 4 * index, 0x10 + index);
                e.mem.set_u32(users + 4 * index, 0x20 + index);
            }
            e.mem.set_u32(this + 0x34, functions);
            e.mem.set_u32(this + 0x38, 3);
            e.mem.set_u32(this + 0x40, users);
            e.mem.set_u32(this + 0x44, 3);
            args![this, 0x99u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_registration_is_stored_and_announced_to_the_listeners() {
        Diff::new(entry!(
            0x00cd_1330,
            hkvisualdebugger_sdk::a_registration_is_stored_and_announced_to_the_listeners(
                Ptr, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            install_world(e, &events);
            let _grown = log_calls_to(e, ARRAY_RESERVE_MORE);
            let _listener = log_calls_to(e, 0x0069_0000);
            let this = e.mem.alloc(0x90);
            let entries = e.mem.alloc(64);
            e.mem.set_u32(this + 0x28, entries);
            e.mem.set_u32(this + 0x2c, 1);
            e.mem.set_u32(this + 0x30, 0x4000_0004);
            let functions = e.mem.alloc(4);
            e.mem.set_u32(functions, 0x0069_0000);
            let users = e.mem.alloc(4);
            e.mem.set_u32(users, 0xb1);
            e.mem.set_u32(this + 0x34, functions);
            e.mem.set_u32(this + 0x38, 1);
            e.mem.set_u32(this + 0x40, users);
            e.mem.set_u32(this + 0x44, 1);
            args![this, 0x11u32, 0x22u32, 0x33u32, 0x44u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxattributeholder_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxattributeholder_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const GROUP_ASSIGN: u32 = 0x00e5_cce0;

    const GROUP_DESTRUCT: u32 = 0x00df_d840;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn install_memory(e: &mut Engine) -> (Log, Log) {
        e.map(ALLOCATOR_OBJECT, 0x100);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[2] = DELETE_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let deletes: Log = Rc::new(RefCell::new(Vec::new()));
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        let log = deletes.clone();
        e.register_double(DELETE_DOUBLE, move |_, a| {
            log.borrow_mut().push(vec![a[1], a[2]]);
            Ret::default()
        });
        (frees, deletes)
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    const ALLOCATOR_OBJECT: u32 = 0x0060_0000;

    const ALLOCATOR_TABLE: u32 = 0x0060_1000;

    const DELETE_DOUBLE: u32 = 0x0060_2008;

    const FREE_DOUBLE: u32 = 0x0060_2010;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_attribute_holder_hkx_attribute_holder() {
        Diff::new(entry!(0x00e3_e950, hkxattributeholder_sdk::hkx_attribute_holder_hkx_attribute_holder(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00cb_0a60, 0x00e5_cce0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_memory(e);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        tag_calls(e, &events, STRING_PTR_CONSTRUCT, "construct", 0);
        tag_calls(e, &events, GROUP_ASSIGN, "assign", 0);
        tag_calls(e, &events, GROUP_DESTRUCT, "destroy", 0);
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            kept.borrow_mut().push(("reserve", a.to_vec()));
            let data = e.mem.alloc(0x10 * a[2]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let other = e.mem.alloc(0x20);
        let groups = e.mem.alloc(0x20);
        e.mem.set_u32(other + 8, groups);
        e.mem.set_u32(other + 0xc, 2);
        let this = e.mem.alloc(0x20);
        e.mem.write(this, &[0xee; 0x20]);
args![this, other].to_vec()
}).run().assert_same();
    }
}
mod hkversionutil_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkversionutil_service;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COPIER_CONSTRUCT: u32 = 0x00e0_3120;

    const COPIER_COPY_OBJECT: u32 = 0x00e0_4920;

    const COPIER_DESTRUCT: u32 = 0x00e0_3160;

    const LAYOUT_CONSTRUCT_FROM_RULES: u32 = 0x00dc_1680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCT: u32 = 0x00a2_9680;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_CPY: u32 = 0x00cb_1260;

    const OSTREAM_CONSTRUCT_FROM_ARRAY: u32 = 0x00cc_0630;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn install_copy_doubles(
        e: &mut Engine,
        events: &Events,
        bytes_per_copy: u32,
    ) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let stream_array = Rc::new(Cell::new(0u32));
        let kept = stream_array.clone();
        let log = events.clone();
        e.register_double(OSTREAM_CONSTRUCT_FROM_ARRAY, move |e, a| {
            log.borrow_mut().push(("stream", a.to_vec()));
            kept.set(a[1]);
            e.mem.set_u32(a[0] + 8, 0x7a7a_0000);
            Ret::default()
        });
        for (address, tag) in [
            (LAYOUT_CONSTRUCT_FROM_RULES, "layout"),
            (MAP_RESERVE, "map_reserve"),
            (MAP_INSERT, "map_insert"),
            (MAP_CLEAR_AND_DEALLOCATE, "map_clear"),
            (MAP_DESTRUCT, "map_destruct"),
            (COPIER_DESTRUCT, "copier_destruct"),
            (RELOCATION_INFO_DESTRUCT, "relocations_destruct"),
            (OSTREAM_DESTRUCT, "stream_destruct"),
            (COPIER_CONSTRUCT, "copier"),
        ] {
            tag_calls(e, events, address, tag, 0);
        }
        e.register_double(MEM_CPY, {
            let log = events.clone();
            move |e, a| {
                log.borrow_mut().push(("memcpy", a.to_vec()));
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            }
        });
        let copies = Rc::new(RefCell::new(Vec::new()));
        let kept_copies = copies.clone();
        let array = stream_array.clone();
        e.register_double(COPIER_COPY_OBJECT, move |e, a| {
            kept_copies.borrow_mut().push(a.to_vec());
            if bytes_per_copy == 0 {
                return Ret::default();
            }
            let bytes = array.get();
            let size = e.mem.u32(bytes + 4);
            if e.mem.u32(bytes) == 0 {
                let data = e.mem.alloc(256);
                e.mem.set_u32(bytes, data);
                e.mem.set_u32(bytes + 8, 0x4000_0100);
            }
            let data = e.mem.u32(bytes);
            for byte in 0..bytes_per_copy {
                e.mem
                    .set_u8(data + size + byte, (a[1] as u8).wrapping_add(byte as u8));
            }
            e.mem.set_u32(bytes + 4, size + bytes_per_copy);

            let relocations = a[5];
            let fixups = e.mem.alloc(64);
            e.mem.set_u32(relocations, fixups);
            e.mem.set_u32(relocations + 4, 1);
            e.mem.set_u32(fixups, 4);
            e.mem.set_u32(fixups + 4, 0x10);
            let imports = e.mem.alloc(64);
            e.mem.set_u32(relocations + 0xc, imports);
            e.mem.set_u32(relocations + 0x10, 1);
            e.mem.set_u32(imports, 8);
            e.mem.set_u32(imports + 4, 0x99);
            Ret::default()
        });
        copies
    }

    fn install_router(e: &mut Engine, events: &Events) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator_b = e.mem.alloc(8);
        let allocator_c = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator_b);
        e.mem.set_u32(router + 0xc, allocator_c);
        e.mem.set_u32(allocator_b, ROUTER_TABLE_B);
        e.mem.set_u32(allocator_c, ROUTER_TABLE_C);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES;
        table[4] = DOUBLES + 0x10;
        e.put_vtable(ROUTER_TABLE_B, &table);
        let mut table = vec![0u32; 5];
        table[4] = DOUBLES + 0x20;
        e.put_vtable(ROUTER_TABLE_C, &table);
        let kept = events.clone();
        e.register_double(DOUBLES, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x10, "free", 0);
        tag_calls(e, events, DOUBLES + 0x20, "free_temporary", 0);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (allocator_b, allocator_c)
    }

    fn install_sink(e: &mut Engine, events: &Events) -> Ptr {
        let sink = e.mem.alloc(8);
        e.mem.set_u32(sink, SINK_TABLE);
        let mut table = vec![0u32; 6];
        table[4] = DOUBLES + 0x40;
        table[5] = DOUBLES + 0x50;
        e.put_vtable(SINK_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x40, "sink_block", 0);
        tag_calls(e, events, DOUBLES + 0x50, "sink_import", 0);
        Ptr::new(sink)
    }

    fn object_arrays(e: &mut Engine, count: u32) -> (Ptr, Ptr, Ptr) {
        let records = e.mem.alloc(0x10);
        let record_data = e.mem.alloc(8 * count + 8);
        let offsets = e.mem.alloc(0x10);
        let offset_data = e.mem.alloc(8 * count + 8);
        let indices = e.mem.alloc(0x10);
        let index_data = e.mem.alloc(4 * count + 4);
        for index in 0..count {
            e.mem.set_u32(record_data + 8 * index, 0x100 * (index + 1));
            e.mem
                .set_u32(record_data + 8 * index + 4, 0x200 * (index + 1));
            e.mem.set_u32(offset_data + 8 * index + 4, 0x5000 + index);
            e.mem.set_u32(index_data + 4 * index, index);
        }
        e.mem.set_u32(records, record_data);
        e.mem.set_u32(records + 4, count);
        e.mem.set_u32(offsets, offset_data);
        e.mem.set_u32(offsets + 4, count);
        e.mem.set_u32(indices, index_data);
        e.mem.set_u32(indices + 4, count);
        (Ptr::new(records), Ptr::new(offsets), Ptr::new(indices))
    }

    const DOUBLES: u32 = 0x0064_0000;

    const ROUTER_TABLE_B: u32 = 0x0062_0000;

    const ROUTER_TABLE_C: u32 = 0x0062_1000;

    const SINK_TABLE: u32 = 0x0063_0000;

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn copy_some_objects() {
        Diff::new(entry!(0x00dc_12c0, hkversionutil_service::copy_some_objects(Ptr, Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00cc_0630, 0x00c8_5750, 0x00dc_1040, 0x00e0_28e0, 0x00cc_00e0, 0x00dc_1680, 0x00e0_4920, 0x00e0_3160, 0x00cb_1260, 0x00cb_1a90, 0x00a2_9680]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let events: Events = Rc::new(RefCell::new(Vec::new()));
        let (_allocator, _) = install_router(e, &events);
        let _copies = install_copy_doubles(e, &events, 16);
        let sink = install_sink(e, &events);
        let (records, offsets, indices) = object_arrays(e, 2);
args![indices, records, offsets, sink].to_vec()
}).goes_by_address(&[0x00cb_1870, 0x00cb_1fe0]).run().assert_same();
    }
}
mod hkvisualdebugger_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkvisualdebugger_service;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::collections::VecDeque;
    use std::rc::Rc;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn debugger_with(e: &mut Engine, clients: &[(u32, u32)]) -> u32 {
        let this = e.mem.alloc(0x90);
        let data = e.mem.alloc(8 * clients.len() as u32 + 8);
        for (index, (id, client)) in clients.iter().enumerate() {
            e.mem.set_u32(data + 8 * index as u32, *id);
            e.mem.set_u32(data + 8 * index as u32 + 4, *client);
        }
        e.mem.set_u32(this + 0x10, data);
        e.mem.set_u32(this + 0x14, clients.len() as u32);
        e.mem
            .set_u32(this + 0x18, 0x4000_0000 + clients.len() as u32 + 4);
        this
    }

    fn log_calls_to(e: &mut Engine, addr: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        log
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;

    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_FLAG: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLIENT_CONSTRUCT: u32 = 0x00d6_0f30;

    const CLIENT_START: u32 = 0x00d6_0d80;

    const ERROR_HANDLER: u32 = 0x0126_8360;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const OSTREAM_INT: u32 = 0x00cc_0280;

    const OSTREAM_TEXT: u32 = 0x00cc_01c0;

    const SEND_VERSION_INFORMATION: u32 = 0x00d6_1290;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    type Lives = Rc<RefCell<HashMap<u32, VecDeque<bool>>>>;

    fn install_client_factory(e: &mut Engine, events: &Events, lives: &Lives) -> Rc<RefCell<u32>> {
        let mut table = vec![0u32; 5];
        table[2] = DOUBLES + 0x70;
        table[4] = DOUBLES + 0xa0;
        e.put_vtable(FINDER_TABLE, &table);
        let made = Rc::new(RefCell::new(0u32));
        let kept_made = made.clone();
        let lives = lives.clone();
        let kept = events.clone();
        e.register_double(CLIENT_CONSTRUCT, move |e, a| {
            kept.borrow_mut().push(("construct_client", a.to_vec()));
            let client = a[0];
            e.mem.set_u32(client + 8, FINDER_TABLE);
            e.mem.set_u32(client + 0xc, EMBEDDED_TABLE);
            e.mem.set_u32(client + 0x18, client + 0x40);
            lives
                .borrow_mut()
                .insert(client + 0xc, VecDeque::from([true]));
            *kept_made.borrow_mut() = client;
            Ret {
                eax: client,
                ..Ret::default()
            }
        });
        tag_calls(e, events, CLIENT_START, "start", 0);
        tag_calls(e, events, SEND_VERSION_INFORMATION, "version", 0);
        made
    }

    fn install_embedded_table(e: &mut Engine, events: &Events, lives: &Lives) {
        let mut table = vec![0u32; 7];
        table[2] = DOUBLES + 0x70;
        table[4] = DOUBLES + 0x80;
        table[6] = DOUBLES + 0x90;
        e.put_vtable(EMBEDDED_TABLE, &table);
        let lives = lives.clone();
        let kept = events.clone();
        e.register_double(DOUBLES + 0x80, move |_, a| {
            let mut lives = lives.borrow_mut();
            let queue = lives.get_mut(&a[0]).expect("a known client");
            let answer = if queue.len() > 1 {
                queue.pop_front().unwrap()
            } else {
                queue[0]
            };
            kept.borrow_mut()
                .push(("alive", vec![a[0], u32::from(answer)]));
            Ret {
                eax: u32::from(answer),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x90, "send_step", 0);

        e.register(DOUBLES + 0x70, |_, a| Ret {
            eax: if a[1] < 0x100 { a[1] } else { u32::MAX },
            ..Ret::default()
        });
        tag_calls(e, events, DOUBLES + 0xa0, "select", 0);
    }

    fn install_reserve(e: &mut Engine, events: &Events) {
        let kept = events.clone();
        e.register_double(ARRAY_RESERVE, move |e, a| {
            kept.borrow_mut().push(("reserve", a.to_vec()));
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
    }

    fn install_world(e: &mut Engine, events: &Events) -> u32 {
        e.map(ERROR_HANDLER, 4);
        let handler = e.mem.alloc(8);
        e.mem.set_u32(ERROR_HANDLER, handler);
        e.mem.set_u32(handler, HANDLER_TABLE);
        let mut table = vec![0u32; 9];
        table[3] = DOUBLES;
        table[7] = DOUBLES + 0x10;
        table[8] = DOUBLES + 0x20;
        e.put_vtable(HANDLER_TABLE, &table);
        tag_calls(e, events, DOUBLES, "report", 0);
        tag_calls(e, events, DOUBLES + 0x10, "begin", 0);
        tag_calls(e, events, DOUBLES + 0x20, "end", 0);
        tag_calls(e, events, OSTREAM_CONSTRUCT, "construct", 0);
        for (address, tag) in [(OSTREAM_TEXT, "text"), (OSTREAM_INT, "int")] {
            let kept = events.clone();
            e.register_double(address, move |_, a| {
                kept.borrow_mut().push((tag, a.to_vec()));
                Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                }
            });
        }
        tag_calls(e, events, OSTREAM_DESTRUCT, "destruct", 0);

        e.map(ALLOCATOR_OBJECT, 0x100);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES + 0x30;
        table[3] = DOUBLES + 0x40;
        table[4] = DOUBLES + 0x50;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        let kept = events.clone();
        e.register_double(DOUBLES + 0x30, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let kept = events.clone();
        e.register_double(DOUBLES + 0x40, move |e, a| {
            kept.borrow_mut().push(("buf_alloc", a.to_vec()));
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x50, "free", 0);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR_OBJECT);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let writer = e.mem.alloc(8);
        e.mem.set_u32(writer, WRITER_TABLE);
        let mut table = vec![0u32; 6];
        table[5] = DOUBLES + 0x60;
        e.put_vtable(WRITER_TABLE, &table);
        tag_calls(e, events, DOUBLES + 0x60, "flush", 0);
        tag_calls(e, events, ARCHIVE_STREAM_WRITER, "stream_writer", writer);
        tag_calls(e, events, ARCHIVE_WRITE32U, "write32u", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLAG, "write_flag", 0);
        tag_calls(e, events, ARCHIVE_WRITE_FLOAT32, "write_float", 0);
        handler
    }

    const ALLOCATOR_OBJECT: u32 = 0x0062_0000;

    const ALLOCATOR_TABLE: u32 = 0x0062_1000;

    const DOUBLES: u32 = 0x0067_0000;

    const EMBEDDED_TABLE: u32 = 0x0063_0000;

    const FINDER_TABLE: u32 = 0x006a_0000;

    const HANDLER_TABLE: u32 = 0x0061_0000;

    const WRITER_TABLE: u32 = 0x0064_0000;

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn the_sweep_deletes_the_clients_whose_first_word_is_null() {
        Diff::new(entry!(
            0x00cd_12b0,
            hkvisualdebugger_service::the_sweep_deletes_the_clients_whose_first_word_is_null(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let _removed = log_calls_to(e, REMOVE_REFERENCE);
            let this = debugger_with(e, &[(0, 0x51), (0x12, 0x52), (0, 0x53)]);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00cd_0e60])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_visual_debugger_create_client() {
        Diff::new(entry!(
            0x00cd_1440,
            hkvisualdebugger_service::hk_visual_debugger_create_client(Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00d6_0f30,
            0x00d6_0d80,
            0x00cd_0e00,
            0x00d6_1290,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            let lives: Lives = Rc::new(RefCell::new(HashMap::new()));
            install_world(e, &events);
            install_embedded_table(e, &events, &lives);
            install_reserve(e, &events);
            let _made = install_client_factory(e, &events, &lives);
            let this = e.mem.alloc(0x90);

            let names = e.mem.alloc(8);
            e.mem.set_u32(names, 0x21);
            e.mem.set_u32(names + 4, 0x300);
            e.mem.set_u32(this + 0x50, names);
            e.mem.set_u32(this + 0x54, 2);
            args![this, 0x91u32, 0x92u32, 0x93u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkxattributegroup_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxattributegroup_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FIND_ATTRIBUTE_OBJECT_BY_NAME: u32 = 0x00e5_c540;

    const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;

    fn attribute_with_value(e: &mut Engine) -> (u32, u32) {
        let object = e.mem.alloc(16);
        let value = e.mem.alloc(64);
        for word in 0..16u32 {
            e.mem.set_u32(value + 4 * word, 0x100 + word);
        }
        e.mem.set_u32(object + 8, value);
        (object, value)
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_attribute_group_get_quaternion_value() {
        Diff::new(entry!(0x00e5_cb40, hkxattributegroup_service::hkx_attribute_group_get_quaternion_value(Ptr, u32, u8, Ptr) -> u32)).goes_by_address(&[0x00e5_c670]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (object, _value) = attribute_with_value(e);
        e.register_double(FIND_ATTRIBUTE_OBJECT_BY_NAME, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        let _constructed = log_calls(e, OSTREAM_CONSTRUCT, 0);
        let this = e.mem.alloc(0x10);
        let out = e.mem.alloc(0x40);
        e.mem.write(out, &[0xee; 0x40]);
args![this, 0x5000u32, 1u8, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hkx_attribute_group_get_matrix_value() {
        Diff::new(entry!(0x00e5_cc00, hkxattributegroup_service::hkx_attribute_group_get_matrix_value(Ptr, u32, u8, Ptr) -> u32)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (object, _value) = attribute_with_value(e);
        e.register_double(FIND_ATTRIBUTE_OBJECT_BY_NAME, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x10);
        let out = e.mem.alloc(0x40);
args![this, 0x5000u32, 0u8, out].to_vec()
}).goes_by_address(&[0x00e5_c690]).run().assert_same();
    }
}
mod hkxattributeholder_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxattributeholder_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const REF_PTR_COPY: u32 = 0x00d4_7750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_CASECMP: u32 = 0x00cb_0fe0;

    type Events = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    fn group_with(e: &mut Engine, attributes: &[(&str, u32)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(8 * attributes.len() as u32 + 8);
        for (index, (name, value)) in attributes.iter().enumerate() {
            let text = put_text(e, name.as_bytes());
            e.mem.set_u32(data + 8 * index as u32, text | 1);
            e.mem.set_u32(data + 8 * index as u32 + 4, *value);
        }
        e.mem.set_u32(this + 4, data);
        e.mem.set_u32(this + 8, attributes.len() as u32);
        this
    }

    fn install_casecmp(e: &mut Engine) {
        e.register(STRING_CASECMP, |e, a| {
            let left: Vec<u8> = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right: Vec<u8> = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });
    }

    fn install_ref_copy(e: &mut Engine, events: &Events) {
        let kept = events.clone();
        e.register_double(REF_PTR_COPY, move |e, a| {
            kept.borrow_mut().push(("copy", a.to_vec()));
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }

    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn hkx_attribute_holder_find_attribute_variant_by_name() {
        Diff::new(entry!(0x00e5_c4d0, hkxattributeholder_service::hkx_attribute_holder_find_attribute_variant_by_name(Ptr, Ptr, u32) -> Ptr)).goes_by_address(&[0x00e5_c490]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_casecmp(e);
        let events: Events = Rc::new(RefCell::new(Vec::new()));
        tag_calls(e, &events, ADD_REFERENCE, "add", 0);
        tag_calls(e, &events, REMOVE_REFERENCE, "remove", 0);
        install_ref_copy(e, &events);
        let this = group_with(e, &[("a", 0x1111), ("b", 0x2222)]);
        let out = e.mem.alloc(4);
        let name = put_text(e, b"B");
args![this, out, name].to_vec()
}).run().assert_same();
    }
}
mod hkxenvironment_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxenvironment_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const STRING_CASECMP: u32 = 0x00cb_0fe0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn environment(e: &mut Engine, names: &[&str]) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(8 * 4);
        for (index, name) in names.iter().enumerate() {
            let text = put_text(e, name.as_bytes());

            e.mem.set_u32(data + 8 * index as u32, text | 1);
            e.mem
                .set_u32(data + 8 * index as u32 + 4, 0x7000 + index as u32);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, names.len() as u32);
        e.mem.set_u32(this + 0x10, 4);
        (this, data)
    }

    fn install_casecmp(e: &mut Engine) {
        e.register(STRING_CASECMP, |e, a| {
            let left: Vec<u8> = e.mem.cstr(a[0]).to_ascii_lowercase();
            let right: Vec<u8> = e.mem.cstr(a[1]).to_ascii_lowercase();
            Ret {
                eax: u32::from(left != right),
                ..Ret::default()
            }
        });
    }

    fn log_calls(e: &mut Engine, addr: u32, answer: u32) -> Log {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let kept = log.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        log
    }

    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hkx_environment_set_variable() {
        Diff::new(entry!(0x00e3_f3b0, hkxenvironment_service::hkx_environment_set_variable(Ptr, u32, u32) -> u32)).goes_by_address(&[0x00e3_f230, 0x00cb_0c00]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        install_casecmp(e);
        let _strings = log_calls(e, STRING_PTR_DESTRUCT, 0);
        let (this, _data) = environment(e, &["a", "b", "c"]);
        let name = put_text(e, b"A");
args![this, name, 0u32].to_vec()
}).run().assert_same();
    }
}
mod hkxvertexbuffer_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxvertexbuffer_service;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    const ARRAY_FREE_DOUBLE: u32 = 0x0900_0021;

    fn relocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let new = e.mem.alloc(capacity * element_size);
        let size = e.mem.u32(array + 4);
        if size <= capacity {
            let old = e.mem.u32(array);
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(new, &bytes);
        }
        e.mem.set_u32(array, new);
        e.mem.set_u32(array + 8, capacity);
    }

    fn wanted_description(e: &mut Engine, elements: &[(u16, u16)]) -> u32 {
        let this = e.mem.alloc(0x10);
        let data = e.mem.alloc(0xc * elements.len().max(1) as u32);
        for (i, &(kind, usage)) in elements.iter().enumerate() {
            let at = data + 0xc * i as u32;
            e.mem.set_u16(at + 4, kind);
            e.mem.set_u16(at + 6, usage);
        }
        e.mem.set_u32(this, data);
        e.mem.set_u32(this + 4, elements.len() as u32);
        this
    }

    #[test]
    fn hkx_vertex_buffer_set_num_vertices() {
        Diff::new(entry!(
            0x00e3_e3a0,
            hkxvertexbuffer_service::hkx_vertex_buffer_set_num_vertices(Ptr, i32, Ptr)
        ))
        .goes_by_address(&[0x00e3_e220, 0x00c8_5750, 0x00c9_0940, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, ARRAY_FREE_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(MEM_COPY, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register_double(MEM_SET, |e, a| {
                e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
                Ret::default()
            });
            e.register_double(ARRAY_GROW, |e, a| {
                let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
                relocate(e, a[1], (capacity * 2).max(4), a[2]);
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                relocate(e, a[1], a[2], a[3]);
                Ret::default()
            });

            let wanted =
                wanted_description(e, &[(6, 1), (4, 2), (5, 3), (1, 4), (3, 5), (2, 6), (9, 7)]);
            let this = e.mem.alloc(0x70);

            args![this, 3i32, wanted].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkversionutil_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkversionutil_sweep;
    use std::cell::RefCell;
    use std::rc::Rc;
    const LAYOUT_CONSTRUCT: u32 = 0x00dc_1670;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_DESTRUCT: u32 = 0x00a2_9680;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PREPARE_CLASSES: u32 = 0x00e0_4d90;

    type Events = crate::Observations<(&'static str, Vec<u32>)>;

    fn install_router(e: &mut Engine, events: &Events) -> (u32, u32) {
        let router = e.mem.alloc(0x20);
        let allocator_b = e.mem.alloc(8);
        let allocator_c = e.mem.alloc(8);
        e.mem.set_u32(router + 0x10, allocator_b);
        e.mem.set_u32(router + 0xc, allocator_c);
        e.mem.set_u32(allocator_b, ROUTER_TABLE_B);
        e.mem.set_u32(allocator_c, ROUTER_TABLE_C);
        let mut table = vec![0u32; 5];
        table[1] = DOUBLES;
        table[4] = DOUBLES + 0x10;
        e.put_vtable(ROUTER_TABLE_B, &table);
        let mut table = vec![0u32; 5];
        table[4] = DOUBLES + 0x20;
        e.put_vtable(ROUTER_TABLE_C, &table);
        let kept = events.clone();
        e.register_double(DOUBLES, move |e, a| {
            kept.borrow_mut().push(("alloc", a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        tag_calls(e, events, DOUBLES + 0x10, "free", 0);
        tag_calls(e, events, DOUBLES + 0x20, "free_temporary", 0);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        (allocator_b, allocator_c)
    }

    fn tag_calls(e: &mut Engine, events: &Events, addr: u32, tag: &'static str, answer: u32) {
        let kept = events.clone();
        e.register_double(addr, move |_, a| {
            kept.borrow_mut().push((tag, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    const DOUBLES: u32 = 0x0064_0000;

    const ROUTER_TABLE_B: u32 = 0x0062_0000;

    const ROUTER_TABLE_C: u32 = 0x0062_1000;

    #[test]
    fn the_map_starts_as_zero_zero_minus_one() {
        Diff::new(entry!(
            0x00dc_1230,
            hkversionutil_sweep::the_map_starts_as_zero_zero_minus_one(Ptr, u32)
        ))
        .goes_by_address(&[
            0x00e0_4d90,
            0x00c8_5750,
            0x00cb_1fe0,
            0x00cb_1a90,
            0x00dc_1670,
            0x00a2_9680,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let events: Events = Rc::new(RefCell::new(Vec::new()));
            install_router(e, &events);
            tag_calls(e, &events, PREPARE_CLASSES, "prepare", 0);
            tag_calls(e, &events, LAYOUT_CONSTRUCT, "layout", 0);
            let seen = Rc::new(RefCell::new(Vec::new()));
            let kept = seen.clone();
            e.register_double(MAP_RESERVE, move |e, a| {
                *kept.borrow_mut() =
                    vec![e.mem.u32(a[0]), e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8)];
                Ret::default()
            });
            tag_calls(e, &events, MAP_CLEAR_AND_DEALLOCATE, "clear", 0);
            tag_calls(e, &events, MAP_DESTRUCT, "destruct", 0);
            let classes = e.mem.alloc(8);
            args![Ptr::<()>::new(classes), 3].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkversionutil_vertex_match {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkversionutil_vertex_match;
    #[test]
    fn packfile_object_copier_are_members_compatible() {
        Diff::new(entry!(0x00dc_1100, hkversionutil_vertex_match::packfile_object_copier_are_members_compatible(Ptr, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let copier = e.mem.alloc(32);
                let a = e.mem.alloc(24);
                let b = e.mem.alloc(24);
                e.mem.set_u8(a + 12, 0x1a);
                e.mem.set_u8(b + 12, 0x16);
                e.mem.set_u8(a + 13, 0x1d);
                e.mem.set_u8(b + 13, 0x21);
                e.register_double(0x00e0_32d0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![copier, a, b].to_vec()
            })
            .goes_by_address(&[0x00e0_32d0]).run()
            .assert_same();
    }
}
mod hkxvertexdescription_vertex_match {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::scene_attributes::hkxvertexdescription_vertex_match;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hkx_vertex_description_operator_eq() {
        Diff::new(entry!(0x00e3_dee0, hkxvertexdescription_vertex_match::hkx_vertex_description_operator_eq(Ptr, Ptr) -> bool))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let a = e.mem.alloc(8);
                let b = e.mem.alloc(8);
                for hdr in [a, b] {
                    let entries = e.mem.alloc(24);
                    e.mem.set_u32(hdr, entries);
                    e.mem.set_u32(hdr + 4, 2);
                    e.mem.set_u32(entries, 0x1234);
                    e.mem.set_u32(entries + 20, hdr);
                }
                args![a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
