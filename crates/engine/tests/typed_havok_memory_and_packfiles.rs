//! Differential fixtures for Havok memory and packfiles.
use engine as _;
mod hkobjectcopier_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkobjectcopier_agent;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;

    const ARCHIVE_WRITE16: u32 = 0x00d6_0900;

    const ARCHIVE_WRITE32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE8: u32 = 0x00d6_05b0;

    const ARCHIVE_WRITE_ARRAY: u32 = 0x00d6_0600;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CLASS_DEFAULT: u32 = 0x00d4_71c0;

    const CLASS_MEMBER: u32 = 0x00d4_6f20;

    const CLASS_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;

    const CLASS_NAME: u32 = 0x00d4_6d40;

    const CLASS_NUM_MEMBERS: u32 = 0x00d4_6f00;

    const CLASS_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const LOGGER_GLOBAL: u32 = 0x0126_8360;

    const MEMBER_ARRAY_MEMBER_SIZE: u32 = 0x00d8_6b40;

    const MEMBER_ARRAY_SIZE: u32 = 0x00d8_6940;

    const MEMBER_CLASS: u32 = 0x00d8_6920;

    const MEMBER_ENUM: u32 = 0x00d8_6930;

    const MEMBER_ENUM_VALUE: u32 = 0x00d8_6b80;

    const MEMBER_SIZE_IN_BYTES: u32 = 0x00d8_6980;

    const MEMBER_STRUCT_CLASS: u32 = 0x00d8_6910;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RELOCATION_ADD_LOCAL: u32 = 0x00db_d820;

    const STREAM_APPEND: u32 = 0x00cc_01c0;

    const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;

    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;

    const FREE_ARRAY: u32 = 0x0900_0020;

    const LOGGER_REPORT: u32 = 0x0900_0030;

    type Log = Rc<RefCell<Vec<String>>>;

    const WRITER_SEEK: u32 = 0x0900_0011;

    const WRITER_TELL: u32 = 0x0900_0012;

    const WRITER_WRITE: u32 = 0x0900_0010;

    struct World {
        writer: u32,
        archive: u32,
        router: u32,
        position: Rc<Cell<u32>>,
    }

    fn hex(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join("")
    }

    fn install_class_model(e: &mut Engine, log: &Log) {
        e.register(CLASS_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(CLASS_NUM_MEMBERS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });
        e.register(CLASS_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x20) + 0x30 * a[1],
            ..Ret::default()
        });
        e.register(CLASS_MEMBER_BY_NAME, |e, a| {
            let members = e.mem.u32(a[0] + 0x20);
            let found = (0..e.mem.u32(a[0] + 0x1c))
                .map(|i| members + 0x30 * i)
                .find(|m| e.mem.u32(*m) == a[1])
                .unwrap_or(0);
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(CLASS_DEFAULT, move |e, a| {
            seen.borrow_mut().push(format!("default:{}", a[1]));

            Ret {
                eax: u32::from(e.mem.u32(a[0] + 0x30) != 0xdead),
                ..Ret::default()
            }
        });
        e.register(MEMBER_ARRAY_SIZE, |e, a| Ret {
            eax: i32::from(e.mem.i16(a[0] + 0xe)) as u32,
            ..Ret::default()
        });
        for address in [MEMBER_CLASS, MEMBER_STRUCT_CLASS] {
            e.register(address, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
        }
        e.register(MEMBER_ENUM, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(MEMBER_SIZE_IN_BYTES, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x14),
            ..Ret::default()
        });
        e.register(MEMBER_ARRAY_MEMBER_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x18),
            ..Ret::default()
        });
        e.register(MEMBER_ENUM_VALUE, |e, a| Ret {
            eax: e.mem.u32(a[1]),
            ..Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(RELOCATION_ADD_LOCAL, move |_, a| {
            seen.borrow_mut().push(format!("local:{}:{}", a[1], a[2]));
            Ret::default()
        });
    }

    fn name(e: &mut Engine, text: &[u8]) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(block, text);
        block
    }

    fn copier(e: &mut Engine, flags: u32) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, 0x00e0_32d0);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, vtable);
        e.mem.set_u8(this + 8, 4);
        e.mem.set_u8(this + 0xc, 4);
        e.mem.set_u32(this + 0x10, flags);
        this
    }

    fn member(e: &mut Engine, name: u32, ty: u8, subtype: u8, offset: u16, size: u32) -> u32 {
        let record = e.mem.alloc(0x30);
        e.mem.set_u32(record, name);
        e.mem.set_u8(record + 0xc, ty);
        e.mem.set_u8(record + 0xd, subtype);
        e.mem.set_i16(record + 0xe, 1);
        e.mem.set_u16(record + 0x12, offset);
        e.mem.set_u32(record + 0x14, size);
        record
    }

    fn class(e: &mut Engine, name: &[u8], object_size: u32, members: &[u32]) -> u32 {
        let record = e.mem.alloc(0x40);
        let name_text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.set_cstr(name_text, name);
        e.mem.set_u32(record, name_text);
        e.mem.set_u32(record + 8, object_size);
        e.mem.set_u32(record + 0x1c, members.len() as u32);
        let array = e.mem.alloc(0x30 * members.len().max(1) as u32);
        for (i, source) in members.iter().enumerate() {
            let bytes = e.mem.bytes(*source, 0x30);
            e.mem.write(array + 0x30 * i as u32, &bytes);
        }
        e.mem.set_u32(record + 0x20, array);
        record
    }

    #[test]
    fn write_pod_array() {
        Diff::new(entry!(
            0x00e0_3170,
            hkobjectcopier_agent::write_pod_array(u32, i32, u32, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                writer,
                archive,
                router,
                position,
            };
            let data = e.mem.alloc(0x40);
            args![1u32, 3u32 - case.word(0), 2u32, w.archive, data].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn pad_up() {
        Diff::new(entry!(0x00e0_3360, hkobjectcopier_agent::pad_up(u32, Ptr)))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0126_8000, 0x1000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let position = Rc::new(Cell::new(0));
                let report_result = Rc::new(Cell::new(0));

                let seen = Rc::clone(&log);
                e.register_double(WRITER_WRITE, move |e, a| {
                    seen.borrow_mut().push(format!(
                        "write:{}:{}",
                        a[2],
                        hex(&e.mem.bytes(a[1], a[2].min(32)))
                    ));
                    Ret {
                        eax: a[2],
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                let cell = Rc::clone(&position);
                e.register_double(WRITER_SEEK, move |_, a| {
                    seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                    cell.set(a[1]);
                    Ret::default()
                });
                let cell = Rc::clone(&position);
                e.register_double(WRITER_TELL, move |_, _| Ret {
                    eax: cell.get(),
                    ..Ret::default()
                });
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
                e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
                e.mem.set_u32(vtable + 0x20, WRITER_TELL);
                let writer = e.mem.alloc(0x10);
                e.mem.set_u32(writer, vtable);
                let archive = e.mem.alloc(0x10);
                e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                    eax: writer,
                    ..Ret::default()
                });

                let seen = Rc::clone(&log);
                e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                    seen.borrow_mut().push(format!(
                        "raw:{}:{}",
                        a[2],
                        hex(&e.mem.bytes(a[1], a[2].min(32)))
                    ));
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                    let total = a[2].wrapping_mul(a[3]).min(32);
                    seen.borrow_mut().push(format!(
                        "array:{}x{}:{}",
                        a[2],
                        a[3],
                        hex(&e.mem.bytes(a[1], total))
                    ));
                    Ret::default()
                });
                for (address, name) in [
                    (ARCHIVE_WRITE8, "w8"),
                    (ARCHIVE_WRITE16, "w16"),
                    (ARCHIVE_WRITE32, "w32"),
                    (ARCHIVE_WRITE32U, "w32u"),
                ] {
                    let seen = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                        Ret::default()
                    });
                }

                let temp = e.mem.alloc(0x4000);
                let seen = Rc::clone(&log);
                e.register_double(FREE_ARRAY, move |_, a| {
                    seen.borrow_mut().push(format!("free:{}", a[2]));
                    Ret::default()
                });
                let heap_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
                let heap = e.mem.alloc(0x10);
                e.mem.set_u32(heap, heap_vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, temp);
                e.mem.set_u32(router + 0x10, heap);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });

                let seen = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    seen.borrow_mut().push(format!("more:{}", a[2]));
                    let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                    let size = e.mem.u32(a[1] + 4);
                    let block = e.mem.alloc(capacity * a[2]);
                    let old = e.mem.u32(a[1]);
                    if old != 0 {
                        let bytes = e.mem.bytes(old, size * a[2]);
                        e.mem.write(block, &bytes);
                    }
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, capacity);
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                    let block = e.mem.alloc(a[2] * a[3]);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });

                let seen = Rc::clone(&log);
                e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                    seen.borrow_mut().push("stream".to_string());
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(STREAM_APPEND, move |e, a| {
                    let text = if a[1] < 0x2000_0000 {
                        format!("<{:x}>", a[1])
                    } else {
                        String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                    };
                    seen.borrow_mut().push(format!("text:{text}"));
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                    seen.borrow_mut().push("stream-end".to_string());
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                let result = Rc::clone(&report_result);
                e.register_double(LOGGER_REPORT, move |_, a| {
                    seen.borrow_mut()
                        .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                    Ret {
                        eax: result.get(),
                        ..Ret::default()
                    }
                });
                let logger_vtable = e.mem.alloc(0x20);
                e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
                let logger = e.mem.alloc(0x10);
                e.mem.set_u32(logger, logger_vtable);
                e.mem.set_u32(LOGGER_GLOBAL, logger);
                install_class_model(e, &log);
                let w = World {
                    writer,
                    archive,
                    router,
                    position,
                };
                let _top = e.mem.u32(w.router);
                w.position.set(5 + case.word(0));
                args![16u32, w.writer].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn write_zero() {
        Diff::new(entry!(
            0x00e0_3460,
            hkobjectcopier_agent::write_zero(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                writer,
                archive,
                router,
                position,
            };
            let this = copier(e, 0);

            let plain = member(e, 0, 1, 0, 0, 6 - case.word(0));
            args![this, w.archive, plain].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn replaced_nested_copier_calls() {
        use engine_core::typed::diff::Input;
        let mut translations = Vec::new();
        engine_havok::units::funcs(&mut translations);
        let mut reports = Vec::new();
        let mut counts = Vec::new();
        for (target, typed) in [
            entry!(0x00e0_36b0,hkobjectcopier_agent::save_body(Ptr,Ptr,Ptr,Ptr,Ptr)->u32),
            entry!(
                0x00e0_3ea0,
                hkobjectcopier_agent::save_extras(Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32)
            ),
        ] {
            let body = target == 0x00e0_36b0;
            let calls = Rc::new(Cell::new(0));
            let seen = calls.clone();
            let kinds: &'static [u32] = if body { &[0x19] } else { &[0x19, 0x16, 0x1b] };
            let report = Diff::new((0x0ff0_1230, typed))
                .translation(translations.iter().find(|row| row.0 == target).unwrap().1)
                .family_with_doubles(&engine_typed::havok::HAVOK)
                .inputs(&[Input::Of(kinds)])
                .setup(move |e, case| {
                    let log: Log = Rc::new(RefCell::new(Vec::new()));
                    install_class_model(e, &log);
                    let this = copier(e, 0);
                    e.register_double(0x00e0_32d0, |_, _| 1u32.into_ret());
                    let writer = e.mem.alloc(4);
                    let vt = e.mem.alloc(0x24);
                    e.mem.set_u32(writer, vt);
                    e.mem.set_u32(vt + 0x1c, WRITER_SEEK);
                    e.mem.set_u32(vt + 0x20, WRITER_TELL);
                    e.register_double(WRITER_SEEK, |_, _| Ret::default());
                    e.register_double(WRITER_TELL, |_, _| 0x120u32.into_ret());
                    e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| writer.into_ret());
                    for addr in [0x00db_cdd0, 0x00e0_4a00] {
                        e.register_double(addr, |_, _| Ret::default());
                    }
                    if !body {
                        e.register_double(0x00e0_36b0, |_, _| 0x120u32.into_ret());
                    }
                    let archive = e.mem.alloc(0x20);
                    let reloc = e.mem.alloc(0x40);
                    let inner = class(e, b"Child", 16, &[]);
                    let field = name(e, b"child");
                    let kind = case.word(0);
                    let item = member(e, field, kind as u8, 0x19, 4, 16);
                    e.mem.set_u32(item + 4, inner);
                    let outer = class(e, b"Parent", 32, &[item]);
                    let data = e.mem.alloc(32);
                    let elements = e.mem.alloc(16);
                    let child = match kind {
                        0x16 => {
                            e.mem.set_u32(data + 4, elements);
                            e.mem.set_u32(data + 8, 1);
                            elements
                        }
                        0x1b => {
                            e.mem.set_u32(data + 4, inner);
                            e.mem.set_u32(data + 8, elements);
                            e.mem.set_u32(data + 12, 1);
                            elements
                        }
                        _ => data + 4,
                    };
                    let count = seen.clone();
                    e.register_double(target, move |e, a| {
                        let mut expected = vec![this, child, inner, archive, inner];
                        if !body {
                            expected.extend([if kind == 0x19 { 0x84 } else { 0x120 }, reloc, 3]);
                        }
                        assert_eq!(a, expected);
                        count.set(count.get() | (1 << (kind - 0x16)));
                        e.mem.set_u32(child, 0x1234);
                        0x42u32.into_ret()
                    });
                    let mut args = vec![this, data, outer, archive, outer];
                    if !body {
                        args.extend([0x80, reloc, 2]);
                    }
                    args
                })
                .run();
            reports.push(report);
            counts.push(calls.get());
        }
        assert_eq!(counts, [8, 41]);
        assert!(
            reports.iter().all(|report| report.is_same()),
            "{}\n{}",
            reports[0],
            reports[1]
        );
    }

    #[test]
    fn save_body() {
        Diff::new(
            entry!(0x00e0_36b0, hkobjectcopier_agent::save_body(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                writer,
                archive,
                router,
                position,
            };
            let this = copier(e, 0);
            let a_name = name(e, b"a");
            let b_name = name(e, b"b");
            let c_name = name(e, b"c");
            let in_a = member(e, a_name, 1, 0, 8, 4);
            let class_in = class(e, b"In", 0x10, &[in_a]);
            let out_a = member(e, a_name, 1, 0, 0, 4);
            let out_b = member(e, b_name, 1, 0, 4, 4);
            let out_c = member(e, c_name, 0x1d, 0, 8, 4);
            let class_out = class(e, b"Out", 0x10, &[out_a, out_b, out_c]);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 8, 0xaabb_ccdd + case.word(0));
            w.position.set(0x100);
            args![this, data, class_in, w.archive, class_out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_extras() {
        Diff::new(entry!(
            0x00e0_3ea0,
            hkobjectcopier_agent::save_extras(Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);
            let w = World {
                writer,
                archive,
                router,
                position,
            };
            let this = copier(e, 0);
            let s_name = name(e, b"s");
            let in_member = member(e, s_name, 0x1d, 0, 4, 4);
            let class_in = class(e, b"In", 8, &[in_member]);
            let out_member = member(e, s_name, 0x1d, 0, 4, 4);
            let class_out = class(e, b"Out", 8, &[out_member]);
            let data = e.mem.alloc(0x10);
            let text = name(e, b"hey");
            e.mem.set_u32(data + 4, text);

            let reloc = e.mem.alloc(0x40);
            w.position.set(0x40);
            args![
                this,
                data,
                class_in,
                w.archive,
                class_out,
                0x100u32 + 4 * case.word(0),
                reloc,
                0u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkoarchive_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkoarchive_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_COPY: u32 = 0x00cb_1260;

    fn archive(e: &mut Engine, writer: u32, swap: u8) -> u32 {
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, writer);
        e.mem.set_u8(this + 0xc, swap);
        this
    }

    fn writer(e: &mut Engine) -> (u32, Writes) {
        let writes: Writes = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&writes);
        e.register_double(WRITE_DOUBLE, move |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            seen.borrow_mut().push((a[1], a[2], bytes));
            Ret {
                eax: 7,
                ..Ret::default()
            }
        });
        e.register(OK_DOUBLE, |_, _| Ret {
            eax: 9,
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, OK_DOUBLE);
        e.mem.set_u32(vtable + 0x10, WRITE_DOUBLE);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        (object, writes)
    }

    const OK_DOUBLE: u32 = 0x0900_0020;

    const WRITE_DOUBLE: u32 = 0x0900_0010;

    type Writes = Rc<RefCell<Vec<(u32, u32, Vec<u8>)>>>;

    #[test]
    fn hk_oarchive_write8() {
        Diff::new(entry!(0x00d6_05b0, hkoarchive_callback::hk_oarchive_write8(Ptr, u8) -> u32))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0126_8000, 0x1000);
                e.register(MEMORY_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });

                let (w, _writes) = writer(e);
                let this = archive(e, w, 0);
                args![this, 0x1234_56abu32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn writes_the_low_byte() {
        Diff::new(entry!(0x00d6_05d0, hkoarchive_callback::writes_the_low_byte(Ptr, u8) -> u32))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0126_8000, 0x1000);
                e.register(MEMORY_COPY, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });

                let (w, _writes) = writer(e);
                let this = archive(e, w, 0);
                args![this, 0x1234_56abu32 + case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkmemutil_dispatch_memory {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkmemutil_dispatch_memory;
    use engine_typed::havok::HAVOK;
    #[test]
    fn copy_words_backward() {
        Diff::new(entry!(
            0x00d2_caf0,
            hkmemutil_dispatch_memory::copy_words_backward(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let data = e.mem.alloc(32);
            for i in 0..32u32 {
                e.mem.set_u8(data + i, i as u8);
            }
            args![data + 4u32, data, 19u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_halfwords_backward() {
        Diff::new(entry!(
            0x00d2_cb20,
            hkmemutil_dispatch_memory::copy_halfwords_backward(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let data = e.mem.alloc(32);
            for i in 0..32u32 {
                e.mem.set_u8(data + i, i as u8);
            }
            args![data + 2u32, data, 19u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmemorysystem_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkmemorysystem_dispatch;
    const HUNDRED: u32 = 0x0101_7a40;

    const PRINTF: u32 = 0x00cc_0410;

    const TWO_POW_32: u32 = 0x0109_9378;

    fn statistics(e: &mut Engine, words: [u32; 6]) -> u32 {
        let record = e.mem.alloc(0x18);
        for (i, word) in words.into_iter().enumerate() {
            e.mem.set_u32(record + 4 * i as u32, word);
        }
        record
    }

    #[test]
    fn print_detailed_statistics() {
        Diff::new(entry!(
            0x00cb_c000,
            hkmemorysystem_dispatch::print_detailed_statistics(Ptr, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(HUNDRED, 100.0);
            e.mem.set_u32(TWO_POW_32, 0x4f80_0000);
            e.register(PRINTF, |_, _| Ret::default());

            let counts = if case.word(0) == 2 {
                [0xc000_0011, 0x8000_0007, 0x9000_0003, 0x101, 0, 0]
            } else {
                [1000, 600, 700, 100, 0, 0]
            };
            let record = statistics(e, counts);

            args![record, 800u32 + case.word(0), 0x55u32, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hknativepackfileutils_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hknativepackfileutils_dispatch;
    const SECTION_FIRST: u32 = 0x00e0_2f60;

    const SECTION_SECOND: u32 = 0x00e0_3010;

    fn loaded_object(e: &mut Engine) -> u32 {
        let loaded = e.mem.alloc(0x40);
        let headers = e.mem.alloc(0x60);
        e.mem.set_u32(headers + 0x14, 0x10);
        e.mem.set_u32(headers + 0x30 + 0x14, 0x30);
        e.mem.set_u32(loaded + 0x14, headers);
        e.mem.set_u32(loaded + 0x18, 2);
        loaded
    }

    const MAP_CONSTRUCT: u32 = 0x00cb_1830;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    fn copy_double(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    }

    fn install_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0x4500_0004, 0, 0, 0x4500_0010]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x4500_0004, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x4500_0010, |_, _| Ret::default());
        allocator
    }

    fn install_registry(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_1000, &[0, 0, 0, 0, 0x4500_0020]);
        let registry = e.mem.alloc(8);
        e.mem.set_u32(registry, 0x4400_1000);
        e.register(0x4500_0020, |_, _| Ret {
            eax: 0x7777,
            ..Ret::default()
        });
        registry
    }

    fn two_section_packfile(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data + 0x14, 2);
        e.mem.set_u32(data + 0x18, 1);
        e.mem.set_u32(data + 0x1c, 0x10);
        let first = data + 0x40;
        e.mem.write(first, b"__classnames__");
        e.mem.set_u8(first + 0x13, 1);
        e.mem.set_u32(first + 0x14, 0x100);
        for offset in [0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c] {
            e.mem.set_u32(first + offset, 0x10);
        }
        e.mem.write(data + 0x100, b"ClassA\0........");
        let second = data + 0x70;
        e.mem.write(second, b"__data__");
        e.mem.set_u8(second + 0x13, 2);
        e.mem.set_u32(second + 0x14, 0x110);
        for (offset, value) in [
            (0x18, 0x20),
            (0x1c, 0x28),
            (0x20, 0x34),
            (0x24, 0x40),
            (0x28, 0x40),
            (0x2c, 0x40),
        ] {
            e.mem.set_u32(second + offset, value);
        }
        for i in 0..0x20 {
            e.mem.set_u8(data + 0x110 + i, 0xa0 + i as u8);
        }

        for (offset, value) in [
            (0x20, 0u32),
            (0x24, 0x18),
            (0x28, 4),
            (0x2c, 0),
            (0x30, 8),
            (0x34, 8),
            (0x38, 0),
            (0x3c, 0),
        ] {
            e.mem.set_u32(data + 0x110 + offset, value);
        }
        data
    }

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const RETURN_ONLY: u32 = 0x00a2_9680;

    fn unloadable(e: &mut Engine) -> u32 {
        let loaded = e.mem.alloc(0x40);
        let pairs = e.mem.alloc(0x20);
        let with_function = e.mem.alloc(0x10);
        e.mem.set_u32(with_function + 8, 0x4500_0040);
        let without = e.mem.alloc(0x10);
        for (slot, key, value) in [
            (0u32, 0xffff_ffffu32, 0u32),
            (1, 0x1000, with_function),
            (2, 0xffff_ffff, 0),
            (3, 0x2000, without),
        ] {
            e.mem.set_u32(pairs + 8 * slot, key);
            e.mem.set_u32(pairs + 8 * slot + 4, value);
        }
        e.mem.set_u32(loaded, 0xd510_9142);
        e.mem.set_u32(loaded + 8, pairs);
        e.mem.set_u32(loaded + 0xc, 2);
        e.mem.set_u32(loaded + 0x10, 3);
        let headers = e.mem.alloc(0xc0);
        e.mem.set_u32(loaded + 0x14, headers);
        e.mem.set_u32(loaded + 0x18, 2);
        e.mem.set_u32(loaded + 0x1c, 4);
        e.register(0x4500_0040, |_, _| Ret::default());
        e.register(MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
        e.register(RETURN_ONLY, |_, _| Ret::default());
        loaded
    }

    #[test]
    fn hk_native_packfile_utils_get_imports_exports() {
        Diff::new(entry!(
            0x00dc_08f0,
            hknativepackfileutils_dispatch::hk_native_packfile_utils_get_imports_exports(
                Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(SECTION_FIRST, |_, _| Ret::default());
            e.register(SECTION_SECOND, |_, _| Ret::default());
            let loaded = loaded_object(e);
            let _headers = e.mem.u32(loaded + 0x14);

            args![loaded, 0xaau32 + case.word(0), 0xbbu32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_native_packfile_utils_load() {
        Diff::new(entry!(0x00dc_0940, hknativepackfileutils_dispatch::hk_native_packfile_utils_load(Ptr, u32, Ptr, i32, u32) -> u32)).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register(MEM_COPY, copy_double);
                e.register(MAP_CONSTRUCT, |_, _| Ret::default());
                e.register(MAP_INSERT, |_, _| Ret::default());

                let _allocator = install_allocator(e);
                let registry = install_registry(e);
                let data = two_section_packfile(e);
                let out = e.mem.alloc(0x400);
                e.mem.write(out, &[0xcd; 0x400]);

                args![data, 0u32, out, 0x400i32-case.word(0) as i32, registry].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_native_packfile_utils_unload() {
        Diff::new(entry!(
            0x00dc_0de0,
            hknativepackfileutils_dispatch::hk_native_packfile_utils_unload(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let _allocator = install_allocator(e);
            let loaded = unloadable(e);
            let _headers = e.mem.u32(loaded + 0x14);

            args![loaded, 0x99u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmemorysystem_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkmemorysystem_link;
    const GET_CACHED_SIZE: u32 = 0x00d2_c350;

    const HUNDRED: u32 = 0x0101_7a40;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PRINTF: u32 = 0x00cc_0410;

    const TWO_POW_32: u32 = 0x0109_9378;

    const SYSTEM_STREAM: u32 = 0x55;

    fn system(e: &mut Engine, debug_in_use: u32) -> u32 {
        let allocator_at = |e: &mut Engine, vtable: u32, slot: u32| {
            let mut slots = vec![0u32; 10];
            slots.push(slot);
            e.put_vtable(vtable, &slots);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            object
        };
        let heap = allocator_at(e, 0x4400_0000, 0x4500_0000);
        let solver = allocator_at(e, 0x4400_1000, 0x4500_0001);
        let debug = allocator_at(e, 0x4400_2000, 0x4500_0002);
        let fill = |e: &mut Engine, address: u32, words: [u32; 6]| {
            e.register_double(address, move |e, a| {
                for (i, word) in words.into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 4 * i as u32, word);
                }
                Ret::default()
            });
        };
        fill(e, 0x4500_0000, [1000, 600, 700, 100, 0, 0]);
        fill(e, 0x4500_0001, [2000, 0, 500, 0, 0, 0]);
        fill(e, 0x4500_0002, [0, debug_in_use, 0, 0, 0, 0]);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x14, debug);
        e.mem.set_u32(router + 0x18, solver);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(GET_CACHED_SIZE, |_, a| Ret {
            eax: a[0] - 0x1000,
            ..Ret::default()
        });
        let system = e.mem.alloc(0x24);
        e.mem.set_u32(system, heap);
        let threads = e.mem.alloc(8);
        e.mem.set_u32(threads, 0x1000);
        e.mem.set_u32(threads + 4, 0x1005);
        e.mem.set_u32(system + 4, threads);
        e.mem.set_u32(system + 8, 2);
        let stack_memory = e.mem.alloc(0x10);
        e.mem.set_u32(stack_memory, 0x500);
        e.mem.set_u32(stack_memory + 4, 0x100);
        e.mem.set_u32(stack_memory + 8, 0x200);
        let stacks = e.mem.alloc(4);
        e.mem.set_u32(stacks, stack_memory);
        e.mem.set_u32(system + 0x10, stacks);
        e.mem.set_u32(system + 0x14, 1);
        e.mem.set_u32(system + 0x1c, 0x777);
        e.mem.set_u32(system + 0x20, 800);
        system
    }

    #[test]
    fn hk_memory_system_print_statistics() {
        Diff::new(entry!(
            0x00cb_c220,
            hkmemorysystem_link::hk_memory_system_print_statistics(u32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(HUNDRED, 100.0 + case.word(0) as f64);
            e.mem.set_u32(TWO_POW_32, 0x4f80_0000);
            e.register(PRINTF, |_, _| Ret::default());

            let system = system(e, 600);

            args![SYSTEM_STREAM, system].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hknativepackfileutils_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hknativepackfileutils_link;
    const GET_CURRENT_VERSION: u32 = 0x00dc_0fb0;

    const LAYOUT_RULES: u32 = 0x011b_7b88;

    const MEM_SET: u32 = 0x00cb_1280;

    const STR_CMP: u32 = 0x00cb_0fa0;

    fn header(e: &mut Engine, skew: u32) -> u32 {
        e.mem.set_u32(LAYOUT_RULES, 0x0403_0201);
        let base = e.mem.alloc(0x80) + skew;
        e.mem.set_u32(base, 0x57e0_e057);
        e.mem.set_u32(base + 4, 0x10c0_c010);
        e.mem.write(base + 0x10, &[1, 2, 3, 4]);
        e.mem.set_cstr(base + 0x28, b"7.1.0-r1");
        base
    }

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_SWAP: u32 = 0x00d9_ec10;

    const MAP_BYTES_FOR: u32 = 0x00cb_17f0;

    const MAP_CONSTRUCT: u32 = 0x00cb_1830;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    fn copy_double(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    }

    fn install_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0x4500_0004, 0, 0, 0x4500_0010]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x4500_0004, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x4500_0010, |_, _| Ret::default());
        allocator
    }

    fn install_registry(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_1000, &[0, 0, 0, 0, 0x4500_0020]);
        let registry = e.mem.alloc(8);
        e.mem.set_u32(registry, 0x4400_1000);
        e.register(0x4500_0020, |_, _| Ret {
            eax: 0x7777,
            ..Ret::default()
        });
        registry
    }

    fn two_section_packfile(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(0x200);
        e.mem.set_u32(data + 0x14, 2);
        e.mem.set_u32(data + 0x18, 1);
        e.mem.set_u32(data + 0x1c, 0x10);
        let first = data + 0x40;
        e.mem.write(first, b"__classnames__");
        e.mem.set_u8(first + 0x13, 1);
        e.mem.set_u32(first + 0x14, 0x100);
        for offset in [0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c] {
            e.mem.set_u32(first + offset, 0x10);
        }
        e.mem.write(data + 0x100, b"ClassA\0........");
        let second = data + 0x70;
        e.mem.write(second, b"__data__");
        e.mem.set_u8(second + 0x13, 2);
        e.mem.set_u32(second + 0x14, 0x110);
        for (offset, value) in [
            (0x18, 0x20),
            (0x1c, 0x28),
            (0x20, 0x34),
            (0x24, 0x40),
            (0x28, 0x40),
            (0x2c, 0x40),
        ] {
            e.mem.set_u32(second + offset, value);
        }
        for i in 0..0x20 {
            e.mem.set_u8(data + 0x110 + i, 0xa0 + i as u8);
        }

        for (offset, value) in [
            (0x20, 0u32),
            (0x24, 0x18),
            (0x28, 4),
            (0x2c, 0),
            (0x30, 8),
            (0x34, 8),
            (0x38, 0),
            (0x3c, 0),
        ] {
            e.mem.set_u32(data + 0x110 + offset, value);
        }
        data
    }

    #[test]
    fn hk_native_packfile_utils_validate_packfile_header() {
        Diff::new(entry!(0x00dc_0640, hknativepackfileutils_link::hk_native_packfile_utils_validate_packfile_header(u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let current = e.mem.alloc(16);
        e.mem.set_cstr(current, b"7.1.0-r1");
        e.register(MEM_SET, |_, _| Ret::default());
        e.register_double(GET_CURRENT_VERSION, move |_, _| Ret {
            eax: current,
            ..Ret::default()
        });
        e.register(STR_CMP, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });

        let data = header(e, 0);
        let error = e.mem.alloc(4);
        e.mem.set_u32(error, 0x1234+case.word(0));

args![data, error].to_vec()
})
.run().assert_same();
    }

    #[test]
    fn hk_native_packfile_utils_load_ov2() {
        Diff::new(entry!(0x00dc_0cd0, hknativepackfileutils_link::hk_native_packfile_utils_load_ov2(Ptr, u32, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        e.register(MEM_COPY, copy_double);
        e.register(MAP_CONSTRUCT, |_, _| Ret::default());
        e.register(MAP_INSERT, |_, _| Ret::default());

        let _allocator = install_allocator(e);
        let registry = install_registry(e);
        let data = two_section_packfile(e);
        e.register(MAP_BYTES_FOR, |_, a| Ret {
            eax: 0x100 + 8 * a[0],
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {

            let block = e.mem.alloc(a[2]);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let mine = e.mem.u32(a[0] + 4 * word);
                let theirs = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, theirs);
                e.mem.set_u32(a[1] + 4 * word, mine);
            }
            Ret::default()
        });
        let value_cell = e.mem.alloc(4);
        e.mem.set_u32(value_cell, 0x5555);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, _| Ret {
            eax: value_cell,
            ..Ret::default()
        });

args![data, 0u32, registry].to_vec()
})
.run().assert_same();
    }
}
mod hkobjectserialize_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkobjectserialize_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;

    const ARCHIVE_DESTRUCT: u32 = 0x00d6_0590;

    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;

    fn archive_doubles(e: &mut Engine) {
        for address in [
            ARCHIVE_CONSTRUCT,
            ARCHIVE_WRITE_32,
            ARCHIVE_WRITE_32U,
            ARCHIVE_WRITE_64U,
            ARCHIVE_DESTRUCT,
        ] {
            e.register(address, |_, _| Ret::default());
        }
    }

    fn install_stream(e: &mut Engine, bad: u32) -> u32 {
        e.put_vtable(0x4400_1000, &[0, 0, 0, 0x4500_0020, 0x4500_0021]);
        let stream = e.mem.alloc(8);
        e.mem.set_u32(stream, 0x4400_1000);
        let asked = Rc::new(RefCell::new(0u32));
        e.register_double(0x4500_0020, move |e, a| {
            *asked.borrow_mut() += 1;
            let ok = bad == 0 || *asked.borrow() < bad;
            e.mem.set_u8(a[1], u8::from(ok));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(0x4500_0021, |_, _| Ret::default());
        stream
    }

    fn tables(e: &mut Engine) -> u32 {
        let tables = e.mem.alloc(0x14);
        let first = e.mem.alloc(16);
        for (i, word) in [0x10u32, 0x11, 0x20, 0x21].into_iter().enumerate() {
            e.mem.set_u32(first + 4 * i as u32, word);
        }
        let second = e.mem.alloc(16);
        for (i, word) in [0x30u32, 0x31, 0x32, 0x33].into_iter().enumerate() {
            e.mem.set_u32(second + 4 * i as u32, word);
        }
        e.mem.set_u32(tables, first);
        e.mem.set_u32(tables + 4, 2);
        e.mem.set_u32(tables + 0xc, second);
        e.mem.set_u32(tables + 0x10, 1);
        tables
    }

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    fn install_allocator(e: &mut Engine) -> u32 {
        e.put_vtable(0x4400_0000, &[0, 0, 0, 0, 0x4500_0010]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x4500_0010, |_, _| Ret::default());
        allocator
    }

    fn install_reader(e: &mut Engine, bytes: Vec<u8>) -> u32 {
        e.put_vtable(0x4400_2000, &[0, 0, 0, 0x4500_0030, 0x4500_0031]);
        let reader = e.mem.alloc(8);
        e.mem.set_u32(reader, 0x4400_2000);
        let state = Rc::new(RefCell::new((bytes, 0usize, true)));
        let reading = Rc::clone(&state);
        e.register_double(0x4500_0031, move |e, a| {
            let mut state = reading.borrow_mut();
            let (bytes, cursor, ok) = &mut *state;
            let wanted = a[2] as usize;
            if *cursor + wanted > bytes.len() {
                *ok = false;
            } else {
                e.mem.write(a[1], &bytes[*cursor..*cursor + wanted]);
                *cursor += wanted;
            }
            Ret::default()
        });
        e.register_double(0x4500_0030, move |e, a| {
            let ok = state.borrow().2;
            e.mem.set_u8(a[1], u8::from(ok));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        reader
    }

    fn object_bytes() -> Vec<u8> {
        let mut bytes = vec![];
        bytes.extend(0x1111_2222_3333_4444u64.to_le_bytes());
        bytes.extend(0x5555_6666_7777_8888u64.to_le_bytes());
        bytes.extend(2u32.to_le_bytes());
        for word in [0u32, 8, 0xffff_ffff, 4] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(0x55u32.to_le_bytes());
        bytes.extend(0x0102_0304_0506_0708u64.to_le_bytes());
        bytes.extend(0x1112_1314_1516_1718u64.to_le_bytes());
        bytes.extend(0x10u32.to_le_bytes());
        bytes.extend((0..16u8).map(|i| 0xa0 + i));
        bytes
    }

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const HOST_ENDIAN_FLAG: u32 = 0x011b_7b89;

    const PLATFORM_WRITER_CONSTRUCT: u32 = 0x00e0_2bb0;

    const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;

    const PLATFORM_WRITE_OBJECT: u32 = 0x00e0_2a80;

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    const STREAM_WRITER_CONSTRUCT: u32 = 0x00cc_06f0;

    const STREAM_WRITER_DESTRUCT: u32 = 0x00cc_0780;

    #[test]
    fn write_data() {
        Diff::new(entry!(0x00e0_b850, hkobjectserialize_link::write_data(u32, Ptr, u32, u32, u32, u32, u32, u32, u32) -> i32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        archive_doubles(e);
        let stream = install_stream(e, 0);
        let tables = tables(e);

args![stream, tables, 1u32, 2u32, 3u32, 4u32, 0x7000u32, 0x40u32+case.word(0), 1u32].to_vec()
})
.run().assert_same();
    }

    #[test]
    fn read_object() {
        Diff::new(entry!(0x00e0_ba10, hkobjectserialize_link::read_object(Ptr, Ptr, Ptr, Ptr, Ptr) -> u64)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        install_allocator(e);
        e.register(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(EASY_FREE, |_, _| Ret::default());
        e.register(ARRAY_RESERVE, |e, a| {

            let block = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });

        let reader = install_reader(e, object_bytes());
        let (block_out, size_out, second_out) = (e.mem.alloc(4), e.mem.alloc(4), e.mem.alloc(8));
        let relocations = e.mem.alloc(12); e.mem.set_u32(size_out,case.word(0));
        e.mem.set_u32(relocations + 8, NOT_OWNED);

args![reader, block_out, size_out, relocations, second_out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn write_object() {
        Diff::new(entry!(0x00e0_bd40, hkobjectserialize_link::write_object(u32, u32, u32, u32, u32, u32, Ptr) -> i32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        install_allocator(e);
        archive_doubles(e);
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u8(HOST_ENDIAN_FLAG, 1);
        e.register(PLATFORM_WRITER_CONSTRUCT, |_, _| Ret::default());
        e.register(PLATFORM_WRITER_DESTRUCT, |_, _| Ret::default());
        e.register(RELOCATION_INFO_DESTRUCT, |_, _| Ret::default());
        e.register(STREAM_WRITER_CONSTRUCT, |_, _| Ret::default());
        e.register(STREAM_WRITER_DESTRUCT, |_, _| Ret::default());
        e.register(ARRAY_RESERVE, |e, a| {
            let block = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {

            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK).max(2) * 2;
            let block = e.mem.alloc(capacity * a[2]);
            let old = e.mem.u32(a[1]);
            let size = e.mem.u32(a[1] + 4);
            let bytes = e.mem.bytes(old, size * a[2]);
            e.mem.write(block, &bytes);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
        e.register(PLATFORM_WRITE_OBJECT, |e, a| {


            let record = a[4];
            let entry = e.mem.alloc(16);
            for (i, word) in [7u32, 8, 9, 10].into_iter().enumerate() {
                e.mem.set_u32(entry + 4 * i as u32, word);
            }
            e.mem.set_u32(record + 0xc, entry);
            e.mem.set_u32(record + 0x10, 1);
            e.mem.set_u32(record + 0x14, 1);
            Ret::default()
        });

        let stream = install_stream(e, 0);
        let rules = e.mem.alloc(8);
        e.mem.set_u8(rules + 1, 1);
        let relocations = e.mem.alloc(12);
        e.mem.set_u32(relocations + 8, NOT_OWNED);

args![stream, rules, 5u32, 6u32, 0x1000u32, 0x2000u32+4*case.word(0), relocations].to_vec()
})
.run().assert_same();
    }
}
mod hknativepackfileutils_packfile_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hknativepackfileutils_packfile_records;
    #[test]
    fn measure_packfile_sections() {
        Diff::new(entry!(0x00dc_07d0, hknativepackfileutils_packfile_records::measure_packfile_sections(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let count = 3u32;
                e.register_double(0x00cb_17f0, |_, a| Ret {
                    eax: a[0] * 16 + 1,
                    ..Ret::default()
                });
                let data = e.mem.alloc(0x40 + 0x30 * count.max(1));
                e.mem.set_u32(data + 0x14, count);
                for i in 0..count {
                    let section = data + 0x40 + 0x30 * i;
                    let virtual_fixups = 0x100 * i + 5;
                    let exports = virtual_fixups + 12 * (i + 1) + 7;
                    let imports = exports + 8;
                    let end = imports + 4 * i;
                    e.mem.set_u32(section + 0x18, 0x20 + 4 * i);
                    e.mem.set_u32(section + 0x20, virtual_fixups);
                    e.mem.set_u32(section + 0x24, exports);
                    e.mem.set_u32(section + 0x28, imports);
                    e.mem.set_u32(section + 0x2c, end);
                }
                args![data, 0u32].to_vec()
            }).run()
            .assert_same();
    }
}
mod hkmemutil_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkmemutil_query;
    use engine_typed::havok::HAVOK;
    #[test]
    fn backward_copy_overlaps_correctly_at_every_unit_size() {
        Diff::new(entry!(
            0x00d2_cb70,
            hkmemutil_query::backward_copy_overlaps_correctly_at_every_unit_size(u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (shift, bytes) = [(8u32, 16u32), (4, 12), (2, 6), (1, 5), (8, 7), (8, 0)][0];

            let block = e.mem.alloc(64);
            for i in 0..64 {
                e.mem.set_u8(block + i, i as u8 + case.word(0) as u8);
            }

            let base = (block + 7) & !7;
            let _original: Vec<u8> = (0..bytes).map(|i| e.mem.u8(base + i)).collect();
            args![base + shift, base, bytes].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkobjectcopier_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkobjectcopier_scene;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_STREAM_WRITER: u32 = 0x00d6_0800;

    const ARCHIVE_WRITE16: u32 = 0x00d6_0900;

    const ARCHIVE_WRITE32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE8: u32 = 0x00d6_05b0;

    const ARCHIVE_WRITE_ARRAY: u32 = 0x00d6_0600;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CLASS_DEFAULT: u32 = 0x00d4_71c0;

    const CLASS_MEMBER: u32 = 0x00d4_6f20;

    const CLASS_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;

    const CLASS_NAME: u32 = 0x00d4_6d40;

    const CLASS_NUM_MEMBERS: u32 = 0x00d4_6f00;

    const CLASS_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const LOGGER_GLOBAL: u32 = 0x0126_8360;

    const MEMBER_ARRAY_MEMBER_SIZE: u32 = 0x00d8_6b40;

    const MEMBER_ARRAY_SIZE: u32 = 0x00d8_6940;

    const MEMBER_CLASS: u32 = 0x00d8_6920;

    const MEMBER_ENUM: u32 = 0x00d8_6930;

    const MEMBER_ENUM_VALUE: u32 = 0x00d8_6b80;

    const MEMBER_SIZE_IN_BYTES: u32 = 0x00d8_6980;

    const MEMBER_STRUCT_CLASS: u32 = 0x00d8_6910;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RELOCATION_ADD_LOCAL: u32 = 0x00db_d820;

    const STREAM_APPEND: u32 = 0x00cc_01c0;

    const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;

    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;

    const FREE_ARRAY: u32 = 0x0900_0020;

    const LOGGER_REPORT: u32 = 0x0900_0030;

    type Log = Rc<RefCell<Vec<String>>>;

    const WRITER_SEEK: u32 = 0x0900_0011;

    const WRITER_TELL: u32 = 0x0900_0012;

    const WRITER_WRITE: u32 = 0x0900_0010;

    fn hex(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join("")
    }

    fn install_class_model(e: &mut Engine, log: &Log) {
        e.register(CLASS_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(CLASS_NUM_MEMBERS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });
        e.register(CLASS_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x20) + 0x30 * a[1],
            ..Ret::default()
        });
        e.register(CLASS_MEMBER_BY_NAME, |e, a| {
            let members = e.mem.u32(a[0] + 0x20);
            let found = (0..e.mem.u32(a[0] + 0x1c))
                .map(|i| members + 0x30 * i)
                .find(|m| e.mem.u32(*m) == a[1])
                .unwrap_or(0);
            Ret {
                eax: found,
                ..Ret::default()
            }
        });
        e.register(CLASS_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(CLASS_DEFAULT, move |e, a| {
            seen.borrow_mut().push(format!("default:{}", a[1]));

            Ret {
                eax: u32::from(e.mem.u32(a[0] + 0x30) != 0xdead),
                ..Ret::default()
            }
        });
        e.register(MEMBER_ARRAY_SIZE, |e, a| Ret {
            eax: i32::from(e.mem.i16(a[0] + 0xe)) as u32,
            ..Ret::default()
        });
        for address in [MEMBER_CLASS, MEMBER_STRUCT_CLASS] {
            e.register(address, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
        }
        e.register(MEMBER_ENUM, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(MEMBER_SIZE_IN_BYTES, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x14),
            ..Ret::default()
        });
        e.register(MEMBER_ARRAY_MEMBER_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x18),
            ..Ret::default()
        });
        e.register(MEMBER_ENUM_VALUE, |e, a| Ret {
            eax: e.mem.u32(a[1]),
            ..Ret::default()
        });
        let seen = Rc::clone(log);
        e.register_double(RELOCATION_ADD_LOCAL, move |_, a| {
            seen.borrow_mut().push(format!("local:{}:{}", a[1], a[2]));
            Ret::default()
        });
    }

    fn member(e: &mut Engine, name: u32, ty: u8, subtype: u8, offset: u16, size: u32) -> u32 {
        let record = e.mem.alloc(0x30);
        e.mem.set_u32(record, name);
        e.mem.set_u8(record + 0xc, ty);
        e.mem.set_u8(record + 0xd, subtype);
        e.mem.set_i16(record + 0xe, 1);
        e.mem.set_u16(record + 0x12, offset);
        e.mem.set_u32(record + 0x14, size);
        record
    }

    fn class(e: &mut Engine, name: &[u8], object_size: u32, members: &[u32]) -> u32 {
        let record = e.mem.alloc(0x40);
        let name_text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.set_cstr(name_text, name);
        e.mem.set_u32(record, name_text);
        e.mem.set_u32(record + 8, object_size);
        e.mem.set_u32(record + 0x1c, members.len() as u32);
        let array = e.mem.alloc(0x30 * members.len().max(1) as u32);
        for (i, source) in members.iter().enumerate() {
            let bytes = e.mem.bytes(*source, 0x30);
            e.mem.write(array + 0x30 * i as u32, &bytes);
        }
        e.mem.set_u32(record + 0x20, array);
        record
    }

    #[test]
    fn constructor_and_destructor() {
        Diff::new(entry!(0x00e0_3120, hkobjectcopier_scene::constructor_and_destructor(Ptr, Ptr, Ptr, u32) -> Ptr)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let position = Rc::new(Cell::new(0));
        let report_result = Rc::new(Cell::new(0));

        let seen = Rc::clone(&log);
        e.register_double(WRITER_WRITE, move |e, a| {
            seen.borrow_mut().push(format!(
                "write:{}:{}",
                a[2],
                hex(&e.mem.bytes(a[1], a[2].min(32)))
            ));
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        let cell = Rc::clone(&position);
        e.register_double(WRITER_SEEK, move |_, a| {
            seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
            cell.set(a[1]);
            Ret::default()
        });
        let cell = Rc::clone(&position);
        e.register_double(WRITER_TELL, move |_, _| Ret {
            eax: cell.get(),
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
        e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
        e.mem.set_u32(vtable + 0x20, WRITER_TELL);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer, vtable);
        let _archive = e.mem.alloc(0x10);
        e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
            eax: writer,
            ..Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
            seen.borrow_mut().push(format!(
                "raw:{}:{}",
                a[2],
                hex(&e.mem.bytes(a[1], a[2].min(32)))
            ));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
            let total = a[2].wrapping_mul(a[3]).min(32);
            seen.borrow_mut().push(format!(
                "array:{}x{}:{}",
                a[2],
                a[3],
                hex(&e.mem.bytes(a[1], total))
            ));
            Ret::default()
        });
        for (address, name) in [
            (ARCHIVE_WRITE8, "w8"),
            (ARCHIVE_WRITE16, "w16"),
            (ARCHIVE_WRITE32, "w32"),
            (ARCHIVE_WRITE32U, "w32u"),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                Ret::default()
            });
        }

        let temp = e.mem.alloc(0x4000);
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(format!("free:{}", a[2]));
            Ret::default()
        });
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, heap_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, temp);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(format!("more:{}", a[2]));
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
            let size = e.mem.u32(a[1] + 4);
            let block = e.mem.alloc(capacity * a[2]);
            let old = e.mem.u32(a[1]);
            if old != 0 {
                let bytes = e.mem.bytes(old, size * a[2]);
                e.mem.write(block, &bytes);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
            let block = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
            seen.borrow_mut().push("stream".to_string());
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_APPEND, move |e, a| {
            let text = if a[1] < 0x2000_0000 {
                format!("<{:x}>", a[1])
            } else {
                String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
            };
            seen.borrow_mut().push(format!("text:{text}"));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_DESTRUCTOR, move |_, _| {
            seen.borrow_mut().push("stream-end".to_string());
            Ret::default()
        });
        let seen = Rc::clone(&log);
        let result = Rc::clone(&report_result);
        e.register_double(LOGGER_REPORT, move |_, a| {
            seen.borrow_mut()
                .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
            Ret {
                eax: result.get(),
                ..Ret::default()
            }
        });
        let logger_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
        let logger = e.mem.alloc(0x10);
        e.mem.set_u32(logger, logger_vtable);
        e.mem.set_u32(LOGGER_GLOBAL, logger);
        install_class_model(e, &log);

        let this = e.mem.alloc(0x20);
        let first = e.mem.alloc(4);
        let second = e.mem.alloc(4);
        e.mem.set_u32(first, 0x0000_0804);
        e.mem.set_u32(second, 0x0000_0108);
args![this, first, second, 3u32-case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn apply_defaults_for() {
        Diff::new(entry!(0x00e0_3240, hkobjectcopier_scene::apply_defaults_for(Ptr, Ptr, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0126_8000, 0x1000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let position = Rc::new(Cell::new(0));
        let report_result = Rc::new(Cell::new(0));

        let seen = Rc::clone(&log);
        e.register_double(WRITER_WRITE, move |e, a| {
            seen.borrow_mut().push(format!(
                "write:{}:{}",
                a[2],
                hex(&e.mem.bytes(a[1], a[2].min(32)))
            ));
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        let cell = Rc::clone(&position);
        e.register_double(WRITER_SEEK, move |_, a| {
            seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
            cell.set(a[1]);
            Ret::default()
        });
        let cell = Rc::clone(&position);
        e.register_double(WRITER_TELL, move |_, _| Ret {
            eax: cell.get(),
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
        e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
        e.mem.set_u32(vtable + 0x20, WRITER_TELL);
        let writer = e.mem.alloc(0x10);
        e.mem.set_u32(writer, vtable);
        let _archive = e.mem.alloc(0x10);
        e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
            eax: writer,
            ..Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
            seen.borrow_mut().push(format!(
                "raw:{}:{}",
                a[2],
                hex(&e.mem.bytes(a[1], a[2].min(32)))
            ));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
            let total = a[2].wrapping_mul(a[3]).min(32);
            seen.borrow_mut().push(format!(
                "array:{}x{}:{}",
                a[2],
                a[3],
                hex(&e.mem.bytes(a[1], total))
            ));
            Ret::default()
        });
        for (address, name) in [
            (ARCHIVE_WRITE8, "w8"),
            (ARCHIVE_WRITE16, "w16"),
            (ARCHIVE_WRITE32, "w32"),
            (ARCHIVE_WRITE32U, "w32u"),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                Ret::default()
            });
        }

        let temp = e.mem.alloc(0x4000);
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(format!("free:{}", a[2]));
            Ret::default()
        });
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
        let heap = e.mem.alloc(0x10);
        e.mem.set_u32(heap, heap_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router, temp);
        e.mem.set_u32(router + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(format!("more:{}", a[2]));
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
            let size = e.mem.u32(a[1] + 4);
            let block = e.mem.alloc(capacity * a[2]);
            let old = e.mem.u32(a[1]);
            if old != 0 {
                let bytes = e.mem.bytes(old, size * a[2]);
                e.mem.write(block, &bytes);
            }
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
            let block = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });

        let seen = Rc::clone(&log);
        e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
            seen.borrow_mut().push("stream".to_string());
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_APPEND, move |e, a| {
            let text = if a[1] < 0x2000_0000 {
                format!("<{:x}>", a[1])
            } else {
                String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
            };
            seen.borrow_mut().push(format!("text:{text}"));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(STREAM_DESTRUCTOR, move |_, _| {
            seen.borrow_mut().push("stream-end".to_string());
            Ret::default()
        });
        let seen = Rc::clone(&log);
        let result = Rc::clone(&report_result);
        e.register_double(LOGGER_REPORT, move |_, a| {
            seen.borrow_mut()
                .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
            Ret {
                eax: result.get(),
                ..Ret::default()
            }
        });
        let logger_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
        let logger = e.mem.alloc(0x10);
        e.mem.set_u32(logger, logger_vtable);
        e.mem.set_u32(LOGGER_GLOBAL, logger);
        install_class_model(e, &log);


        let inner_a = member(e, 0, 1, 0, 0, 4);
        let inner_b = member(e, 0, 1, 0, 4, 4);
        let inner = class(e, b"Inner", 8, &[inner_a, inner_b]);
        let outer_member = member(e, 0, 0x19, 0, 0, 16);
        e.mem.set_u32(outer_member + 4, inner);
        e.mem.set_i16(outer_member + 0xe, 2);
        let outer = class(e, b"Outer", 16, &[outer_member]);
        let outer_first = e.mem.u32(outer + 0x20);
args![outer, outer_first, 0u32, 0x55u32+case.word(0)].to_vec()
})
.run().assert_same();
    }

    #[test]
    fn hk_relocation_info_add_global() {
        Diff::new(entry!(
            0x00e0_4a00,
            hkobjectcopier_scene::hk_relocation_info_add_global(Ptr, u32, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let position = Rc::new(Cell::new(0));
            let report_result = Rc::new(Cell::new(0));

            let seen = Rc::clone(&log);
            e.register_double(WRITER_WRITE, move |e, a| {
                seen.borrow_mut().push(format!(
                    "write:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            let cell = Rc::clone(&position);
            e.register_double(WRITER_SEEK, move |_, a| {
                seen.borrow_mut().push(format!("seek:{}:{}", a[1], a[2]));
                cell.set(a[1]);
                Ret::default()
            });
            let cell = Rc::clone(&position);
            e.register_double(WRITER_TELL, move |_, _| Ret {
                eax: cell.get(),
                ..Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x10, WRITER_WRITE);
            e.mem.set_u32(vtable + 0x1c, WRITER_SEEK);
            e.mem.set_u32(vtable + 0x20, WRITER_TELL);
            let writer = e.mem.alloc(0x10);
            e.mem.set_u32(writer, vtable);
            let _archive = e.mem.alloc(0x10);
            e.register_double(ARCHIVE_STREAM_WRITER, move |_, _| Ret {
                eax: writer,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
                seen.borrow_mut().push(format!(
                    "raw:{}:{}",
                    a[2],
                    hex(&e.mem.bytes(a[1], a[2].min(32)))
                ));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                let total = a[2].wrapping_mul(a[3]).min(32);
                seen.borrow_mut().push(format!(
                    "array:{}x{}:{}",
                    a[2],
                    a[3],
                    hex(&e.mem.bytes(a[1], total))
                ));
                Ret::default()
            });
            for (address, name) in [
                (ARCHIVE_WRITE8, "w8"),
                (ARCHIVE_WRITE16, "w16"),
                (ARCHIVE_WRITE32, "w32"),
                (ARCHIVE_WRITE32U, "w32u"),
            ] {
                let seen = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    seen.borrow_mut().push(format!("{name}:{:x}", a[1]));
                    Ret::default()
                });
            }

            let temp = e.mem.alloc(0x4000);
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY, move |_, a| {
                seen.borrow_mut().push(format!("free:{}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router, temp);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                seen.borrow_mut().push(format!("reserve:{}:{}", a[2], a[3]));
                let block = e.mem.alloc(a[2] * a[3]);
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            let result = Rc::clone(&report_result);
            e.register_double(LOGGER_REPORT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret {
                    eax: result.get(),
                    ..Ret::default()
                }
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_REPORT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            install_class_model(e, &log);

            assert_eq!(e.call(0x00e0_49c0, &args![3i32, 5i32]).i32(), 3);
            assert_eq!(e.call(0x00e0_49c0, &args![5i32, 3i32]).i32(), 3);
            assert_eq!(e.call(0x00e0_49c0, &args![-1i32, 1i32]).i32(), -1);
            assert_eq!(e.call(0x00e0_49c0, &args![4i32, 4i32]).i32(), 4);
            let this = e.mem.alloc(0x20);
            args![this, 1u32, 2u32, 3u32, 4u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkmonitorstream_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::memory_and_packfiles::hkmonitorstream_service;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MONITOR_STREAM_TLS_INDEX: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const TLS_SET_VALUE: u32 = 0x00fd_f04c;

    fn install(e: &mut Engine) -> u32 {
        e.map(0x0126_8000, 0x1000);
        e.set_global(MONITOR_STREAM_TLS_INDEX, 9u32);
        e.put_vtable(0x4400_0000, &[0, 0, 0x4500_0008, 0x4500_000c, 0x4500_0010]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_0000);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x14, allocator);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x4500_0008, |_, _| Ret::default());
        e.register(0x4500_000c, |e, a| {
            let requested = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], requested + 0x10);
            Ret {
                eax: 0x6000_0000,
                ..Ret::default()
            }
        });
        e.register(0x4500_0010, |_, _| Ret::default());
        e.register(TLS_SET_VALUE, |_, _| Ret::default());
        e.register(TLS_GET_VALUE, |_, a| Ret {
            eax: 0x7000_0000 + a[0],
            ..Ret::default()
        });
        allocator
    }

    fn stream(e: &mut Engine, start: u32, end: u32, owned: u8) -> u32 {
        let stream = e.mem.alloc(0x14);
        e.mem.set_u32(stream, start);
        e.mem.set_u32(stream + 4, start + 0x20);
        e.mem.set_u32(stream + 8, end);
        e.mem.set_u32(stream + 0xc, end.wrapping_sub(0x20));
        e.mem.set_u8(stream + 0x10, owned);
        stream
    }

    #[test]
    fn hk_monitor_stream_resize() {
        Diff::new(entry!(
            0x00cb_0e50,
            hkmonitorstream_service::hk_monitor_stream_resize(Ptr, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            install(e);
            let s = stream(e, 0x6000, 0x6100, 1);

            args![s, 0x100i32 + case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
