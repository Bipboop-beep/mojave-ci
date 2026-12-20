use engine as _;
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::forms::save_header;

#[test]
fn version_header_handles_short_reads_container_prefix_legacy_dates_and_declined_warnings() {
    Diff::new(entry!(0x0086_0e20,save_header::read_header(Ptr,Ptr,bool)->u32))
        .goes_by_address(&[
            0x0044_a670,
            0x0085_7ba0,
            0x00ec_8a19,
            0x0085_6850,
            0x008d_f040,
            0x0040_3d30,
            0x00ec_623a,
            0x0045_34f0,
            0x0040_3df0,
            0x0070_4010,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 1]),
            Input::Of(&[0x51, 0x52]),
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let version = c.word(2);
            let game = e.mem.alloc(192);
            let file = e.mem.alloc(32);
            let table = e.mem.alloc(32);
            e.mem.set_u32(file, table);
            e.mem.set_u32(table + 20, 0xed000014);
            for page in [0x011a_2000, 0x010a_2000, 0x011d_e000] {
                e.map(page, 4096);
            }
            e.mem.set_u32(0x011a_2224, 0x5432);
            e.mem.set_u32(0x010a_2480, 9);
            e.mem.set_u32(0x010a_2484, 10);
            e.mem.set_u32(0x011d_e45c, game);
            e.register_double(0xed000014, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                Ret::default()
            });
            e.register_double(0x0044_a670, |_, _| 8u32.into_ret());
            e.register_double(0x0085_7ba0, move |e, a| {
                match a[3] {
                    8 => {
                        if mode == 0 {
                            return 0u32.into_ret();
                        }
                        let text = match mode {
                            1 => b"BAD DATA",
                            2 if e.mem.u32(a[1] + 4) == 0 => b"CON DATA",
                            3 => b"\0\0\0\0\0\0\0\0",
                            _ => b"GOODDATA",
                        };
                        e.mem.write(a[2], text);
                    }
                    1 => {
                        let v = if a[2] == game + 0x74 {
                            u8::from(mode == 4)
                        } else if mode >= 5 {
                            0x12
                        } else {
                            0x7d
                        };
                        e.mem.set_u8(a[2], v);
                    }
                    16 => e.mem.write(a[2], &[0x5a; 16]),
                    _ => e.mem.set_u32(a[2], 197),
                }
                a[3].into_ret()
            });
            e.register_double(0x00ec_8a19, |e, a| {
                let expected: &[u8] = if a[1] == 0x5432 { b"GOODDATA" } else { b"CON " };
                u32::from(e.mem.bytes(a[0], a[2]) != expected).into_ret()
            });
            e.register_double(0x0085_6850, |_, _| Ret::default());
            e.register_double(0x008d_f040, move |_, _| version.into_ret());
            e.register_double(0x0040_3d30, |e, a| {
                e.mem.write(a[0], &[0xff; 16]);
                a[0].into_ret()
            });
            e.register_double(0x00ec_623a, |_, _| Ret::default());
            e.register_double(0x0045_34f0, |_, _| Ret::default());
            e.register_double(0x0040_3df0, |_, a| a[0].into_ret());
            e.register_double(0x0070_4010, move |_, _| {
                if mode == 6 { 0x102u32 } else { 1 }.into_ret()
            });
            vec![game, file, c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn old_headers_skip_absent_outputs_and_decode_non_square_screenshots() {
    Diff::new(entry!(0x0086_0390,save_header::read_details(Ptr,Ptr,u32,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr,Ptr)->u32))
.goes_by_address(&[0x0085_8600,0x0085_86d0,0x008d_f040,0x0085_79e0,0x0085_7bd0,0x0040_3df0,0x0040_6d30,0x0040_3d30,0x00b0_03c0,0x00aa_13e0,0x00a7_c190,0x0064_dac0,0x004f_31d0,0x0043_8170,0x0043_b1b0,0x00a5_ff10,0x0043_81b0,0x0040_f6e0,0x0085_8700])
.inputs(&[Input::Of(&[0x1c,0x1d,0x2d,0x2e,0x34,0x38]),Input::Of(&[0,1,2,3]),Input::Of(&[0,1])])
.setup(|e,c|{
let version=c.word(0);
let mode=c.word(1);
let game=e.mem.alloc(192);
let buffer=e.mem.alloc(256);
let pixels=e.mem.alloc(64);
e.map(0x011d_e000,4096);e.mem.set_u32(0x011d_e45c,game);
e.map(0x011a_a000,4096);e.mem.write(0x011a_a2e8,&[0x37;68]);
let mut data=Vec::new();
if version>=0x38{data.extend(1234u32.to_le_bytes());}
data.extend([2,b'X',0]);
if version>=0x34{data.extend(321u16.to_le_bytes());}
if mode==0{data.push(0);}else{data.extend([2,b'Y',0]);}
data.extend(0x7fc00042u32.to_le_bytes());
if version>=0x1d{data.extend(3250u32.to_le_bytes());}
if version>=0x38{data.extend([0x45;16]);}
if mode==1{data.extend(0u32.to_le_bytes());}else{
data.extend(26u32.to_le_bytes());data.extend(3u32.to_le_bytes());data.extend(2u32.to_le_bytes());
if version<0x2e{data.extend([0x33;36]);}data.extend([0x11;18]);
}
let size=data.len() as u32;
e.mem.write(buffer,&data);
e.mem.set_u32(game,buffer);
e.register_double(0x0085_8600,move|_,_|buffer.into_ret());
e.register_double(0x0085_86d0,|_,a|a[3].into_ret());
e.register_double(0x008d_f040,move|_,_|version.into_ret());
e.register_double(0x0085_79e0,|e,a|{
let p=e.mem.u32(a[0]);let bytes=e.mem.bytes(p,a[2]);e.mem.write(a[1],&bytes);e.mem.set_u32(a[0],p+a[2]);Ret::default()});
e.register_double(0x0085_7bd0,|e,a|{let p=e.mem.u32(a[0]);e.mem.set_u32(a[0],p+a[1]);Ret::default()});
e.register_double(0x0040_3df0,|_,a|a[0].into_ret());
e.register_double(0x0040_6d30,|e,a|{e.mem.set_cstr(a[0],b"Default");Ret::default()});
e.register_double(0x0040_3d30,|e,a|{e.mem.write(a[0],&[0;16]);a[0].into_ret()});
e.register_double(0x00b0_03c0,|e,a|{e.mem.write(a[1],&[0x78;16]);a[1].into_ret()});
e.register_double(0x00aa_13e0,move|_,_|if mode==3{0u32}else{123}.into_ret());
e.register_double(0x00a7_c190,|_,a|a[0].into_ret());
e.register_double(0x0064_dac0,move|_,_|pixels.into_ret());
e.register_double(0x0043_b1b0,|_,_|33u32.into_ret());
e.register_double(0x00a5_ff10,|_,_|12345u32.into_ret());
for addr in [0x004f_31d0,0x0043_8170,0x0043_81b0,0x0040_f6e0,0x0085_8700]{e.register_double(addr,|_,_|Ret::default());}
let mut args=vec![game,77,size];
for _ in 0..8{args.push(if c.word(2)==0{0}else{e.mem.alloc(32)});}
args
}).run().assert_same();
}
