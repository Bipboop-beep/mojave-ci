//! Tests for `wgsl`.

use super::super::{parse, tests::small_vertex_shader};
use super::*;

pub(crate) fn validate(source: &str) {
    let module = naga::front::wgsl::parse_str(source)
        .unwrap_or_else(|e| panic!("{}\n{source}", e.emit_to_string(source)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{e:?}\n{source}"));
}

#[test]
fn a_vertex_shader_converts_to_valid_wgsl() {
    let p = parse(&small_vertex_shader()).unwrap();
    let link = Link {
        inputs: vec![Input::Float(3)],
        varyings: vec![Semantic {
            usage: usage::TEXCOORD,
            index: 0,
        }],
        centroid: Vec::new(),
        ..Link::default()
    };
    let source = convert(&p, &link).unwrap();
    validate(&source);
    assert!(source.contains("o_pos = vec4<f32>(dp4(v0, C.c[0]), dp4(v0, C.c[1]), dp4(v0, C.c[2]), dp4(v0, C.c[3]));"), "{source}");
    assert!(
        source.contains("o0 = select(o0, (v0).yxzw, vec4<bool>(true, true, false, false));"),
        "{source}"
    );
    assert!(source.contains("out.l0 = o0;"), "{source}");
}

/// The highest `C.c[n]` a converted shader reads, plus one.
fn constants_in(source: &str) -> u32 {
    source
        .match_indices("C.c[")
        .filter_map(|(at, _)| {
            let rest = &source[at + 4..];
            rest[..rest.find(']')?].parse::<u32>().ok()
        })
        .map(|n| n + 1)
        .max()
        .unwrap_or(0)
}

#[test]
fn a_block_carries_every_constant_the_converted_shader_reads() {
    // m4x4 oPos, v0, c0 reads c0 to c3 (the instruction names only c0).
    let p = parse(&small_vertex_shader()).unwrap();
    let link = Link {
        inputs: vec![Input::Float(3)],
        ..Link::default()
    };
    let source = convert(&p, &link).unwrap();
    assert_eq!(constants_in(&source), 4, "{source}");
    assert_eq!(float_constants_read(&p), 4);
    assert_eq!(REGS_C_OFFSET % 16, 0);
    assert_eq!(REGS_SIZE, 608 + 16 * 256);
    // The header ends with the clip planes; the float constants are their own binding.
    assert!(PRELUDE.contains("clip: array<vec4<f32>, 6>,\n}"));
    assert!(PRELUDE.contains("struct Consts {\n    c: array<vec4<f32>, 256>,\n}"));
    assert_eq!(CONSTS_SIZE, 16 * 256);
}

fn converts(tokens: &[u32], link: &Link) -> String {
    let p = parse(tokens).unwrap();
    let source = convert(&p, link).unwrap();
    validate(&source);
    source
}

#[test]
fn flow_control_converts_to_valid_wgsl() {
    // ps_3_0: defi i0; def c0; rep i0 { add; break_gt } if_lt { mov } else { mov -c0 }.
    let t = [
        0xFFFF_0300,
        0x0500_0030,
        0xF00F_0000,
        4,
        0,
        0,
        0,
        0x0500_0051,
        0xA00F_0000,
        0x3F80_0000,
        0,
        0,
        0,
        0x0100_0026,
        0xF0E4_0000,
        0x0300_0002,
        0x800F_0000,
        0x80E4_0000,
        0xA0E4_0000,
        0x0201_002D,
        0x8000_0000,
        0xA000_0000,
        0x0000_0027,
        0x0204_0029,
        0x8000_0000,
        0xA055_0000,
        0x0200_0001,
        0x800F_0000,
        0xA0E4_0000,
        0x0000_002A,
        0x0200_0001,
        0x800F_0000,
        0xA1E4_0000,
        0x0000_002B,
        0x0200_0001,
        0x800F_0800,
        0x80E4_0000,
        super::super::END,
    ];
    let s = converts(&t, &Link::default());
    assert!(
        s.contains("it0 < clamp((vec4<i32>(4, 0, 0, 0)).x, 0, 255)"),
        "{s}"
    );
    assert!(
        s.contains("if ((r0).x.x > (vec4<f32>(1.0, 0.0, 0.0, 0.0)).x.x) { break; }")
            || s.contains("break; }"),
        "{s}"
    );
    assert!(s.contains("} else {"), "{s}");
}

#[test]
fn relative_constants_read_definitions_and_the_register_file() {
    // vs_3_0: def c10; dcl_position v0, o0; mova a0.x, v0.x; mov r0, c8[a0.x]; add o0, r0, v0.
    let t = [
        0xFFFE_0300,
        0x0500_0051,
        0xA00F_000A,
        0x3F80_0000,
        0x4000_0000,
        0x4040_0000,
        0x4080_0000,
        0x0200_001F,
        0x8000_0000,
        0x900F_0000,
        0x0200_001F,
        0x8000_0000,
        0xE00F_0000,
        0x0200_002E,
        0xB001_0000,
        0x9000_0000,
        0x0300_0001,
        0x800F_0000,
        0xA0E4_2008,
        0xB000_0000,
        0x0300_0002,
        0xE00F_0000,
        0x80E4_0000,
        0x90E4_0000,
        super::super::END,
    ];
    let link = Link {
        inputs: vec![Input::Float(4)],
        ..Link::default()
    };
    let s = converts(&t, &link);
    assert!(
        s.contains("case 10: { return vec4<f32>(1.0, 2.0, 3.0, 4.0); }"),
        "{s}"
    );
    assert!(s.contains("cr(i32(8) + a0.x)"), "{s}");
    // Read through an address register: the block carries all 256.
    assert_eq!(float_constants_read(&parse(&t).unwrap()), FLOAT_CONSTANTS);
    assert!(
        s.contains("vec4<i32>(floor((v0).xxxx + vec4<f32>(0.5)))"),
        "{s}"
    );
    assert!(s.contains("let opos = o0;"), "{s}");
    assert!(
        s.contains("out.position = opos + vec4<f32>(R.sys[0].xy * opos.w, 0.0, 0.0);"),
        "{s}"
    );
}

#[test]
fn clip_planes_and_the_occlusion_count_convert_to_valid_wgsl() {
    let vs = super::super::tests::small_vertex_shader();
    let ps = [
        0xFFFF_0200,
        0x0200_001F,
        0x8000_0000,
        0xB00F_0000,
        0x0200_0001,
        0x800F_0800,
        0xB0E4_0000,
        super::super::END,
    ];
    let varyings = vec![Semantic {
        usage: usage::TEXCOORD,
        index: 0,
    }];
    let modes = [
        Clip::Off,
        Clip::Distances,
        Clip::Discard { per_sample: false },
        Clip::Discard { per_sample: true },
    ];
    for clip in modes {
        let discard = matches!(clip, Clip::Discard { .. });
        {
            let link = Link {
                inputs: vec![Input::Float(4)],
                varyings: varyings.clone(),
                clip,
                ..Link::default()
            };
            let v = converts(&vs, &link);
            assert_eq!(
                v.contains("@builtin(clip_distances) clip: array<f32, 6>"),
                clip == Clip::Distances,
                "{v}"
            );
            assert_eq!(
                v.starts_with("enable clip_distances;"),
                clip == Clip::Distances
            );
            // A plane that is off (zero) gives exactly 0, whatever the position.
            assert_eq!(
                v.contains("select(dp4(R.clip[5], opos), 0.0, all(R.clip[5] == vec4<f32>(0.0)))"),
                clip != Clip::Off,
                "{v}"
            );
            assert!(
                v.contains("out.position = opos + vec4<f32>(R.sys[0].xy * opos.w, 0.0, 0.0);"),
                "{v}"
            );
            assert!(
                v.contains("@builtin(position) @invariant position: vec4<f32>"),
                "the position is invariant: {v}"
            );
            assert_eq!(v.contains("k0: vec4<f32>"), discard, "{v}");
            assert_eq!(
                v.contains("@interpolate(perspective, sample) k0"),
                clip == Clip::Discard { per_sample: true }
            );
            let p = converts(
                &ps,
                &Link {
                    varyings: varyings.clone(),
                    clip,
                    count: true,
                    ..Link::default()
                },
            );
            assert_eq!(p.contains("any(input.k0 < "), discard, "{p}");
            assert!(p.contains("@location(4) n: vec4<f32>"), "{p}");
            assert!(p.contains("out.n = vec4<f32>(1.0);"), "{p}");
        }
    }
}

/// A varying's fixed location: TEXCOORD0 to 7 at 0 to 7 and COLOR0 and 1 at 8 and 9 (all
/// the game's), FOG at 12, TEXCOORD8 to 15 at 13 to 20, none for anything else; no two share
/// one, and none is the discard's clip varyings'.
#[test]
fn varyings_have_fixed_locations() {
    let s = |usage, index| Semantic { usage, index };
    assert_eq!(fixed_slot(s(usage::TEXCOORD, 0)), Some(0));
    assert_eq!(fixed_slot(s(usage::TEXCOORD, 7)), Some(7));
    assert_eq!(fixed_slot(s(usage::COLOR, 0)), Some(8));
    assert_eq!(fixed_slot(s(usage::COLOR, 1)), Some(9));
    assert_eq!(fixed_slot(s(usage::FOG, 0)), Some(12));
    assert_eq!(fixed_slot(s(usage::TEXCOORD, 8)), Some(13));
    assert_eq!(fixed_slot(s(usage::TEXCOORD, 15)), Some(20));
    assert_eq!(fixed_slot(s(usage::TEXCOORD, 16)), None);
    assert_eq!(fixed_slot(s(usage::COLOR, 2)), None);
    assert_eq!(fixed_slot(s(usage::FOG, 1)), None);
    assert_eq!(fixed_slot(s(usage::NORMAL, 0)), None);
    let mut taken: Vec<u32> = (0..=255u8)
        .flat_map(|u| (0..16u8).map(move |i| (u, i)))
        .filter_map(|(u, i)| fixed_slot(s(u, i)))
        .collect();
    let n = taken.len();
    taken.sort_unstable();
    taken.dedup();
    assert_eq!(taken.len(), n, "two semantics share a location");
    assert!(CLIP_SLOTS.iter().all(|k| !taken.contains(k)));
}

/// With fixed locations, each varying sits at its own location on both stages (a vertex
/// shader writes the unwritten value for one it does not write), the discard's clip varyings at theirs; a
/// varying without one is refused.
#[test]
fn a_fixed_link_puts_each_varying_at_its_own_location() {
    let vs = super::super::tests::small_vertex_shader();
    // ps_2_0: dcl t0; mov oC0, t0.
    let ps = [
        0xFFFF_0200,
        0x0200_001F,
        0x8000_0000,
        0xB00F_0000,
        0x0200_0001,
        0x800F_0800,
        0xB0E4_0000,
        super::super::END,
    ];
    let t0 = Semantic {
        usage: usage::TEXCOORD,
        index: 0,
    };
    let d1 = Semantic {
        usage: usage::COLOR,
        index: 1,
    };
    let link = |varyings: Vec<Semantic>| Link {
        inputs: vec![Input::Float(4)],
        centroid: centroid_everywhere(varyings.len()),
        varyings,
        clip: Clip::Discard { per_sample: false },
        fixed: true,
        ..Link::default()
    };
    // The vertex shader writes oT0 (TEXCOORD0); COLOR1 is a pixel shader's it does not write.
    let v = converts(&vs, &link(vec![t0, d1]));
    assert!(
        v.contains("@location(0) @interpolate(perspective, centroid) l0: vec4<f32>"),
        "{v}"
    );
    assert!(
        v.contains("@location(9) @interpolate(perspective, centroid) l1: vec4<f32>"),
        "{v}"
    );
    // COLOR1 after vs_2_0: what the real Direct3D 9 gives ([`unwritten`]).
    assert!(v.contains("out.l1 = vec4<f32>(0.0, 0.0, 0.0, 1.0);"), "{v}");
    assert!(v.contains("@location(10) k0: vec4<f32>"), "{v}");
    assert!(v.contains("@location(11) k1: vec4<f32>"), "{v}");
    let p = converts(&ps, &link(vec![t0]));
    assert!(
        p.contains("@location(0) @interpolate(perspective, centroid) l0: vec4<f32>"),
        "{p}"
    );
    assert!(p.contains("@location(10) k0: vec4<f32>"), "{p}");
    // Not fixed: in the link's order, the clip varyings after them.
    let mut positional = link(vec![d1]);
    positional.fixed = false;
    let v = converts(&vs, &positional);
    assert!(
        v.contains("@location(0) @interpolate(perspective, centroid) l0: vec4<f32>"),
        "{v}"
    );
    assert!(v.contains("@location(1) k0: vec4<f32>"), "{v}");
    // The pair's own link writes the unwritten COLOR1 as the real Direct3D 9 gives it too.
    assert!(v.contains("out.l0 = vec4<f32>(0.0, 0.0, 0.0, 1.0);"), "{v}");
    // A varying without a fixed location.
    let normal = Semantic {
        usage: usage::NORMAL,
        index: 0,
    };
    assert!(convert(&parse(&vs).unwrap(), &link(vec![normal])).is_err());
}

/// The stand-in partners are valid, and the stand-in vertex shader declares each varying as a
/// pixel shader linked the same way reads it, the discard's clip varyings too (wgpu wants the
/// two stages to agree), for each clip code, with fixed locations and without.
#[test]
fn a_stand_in_vertex_shader_writes_what_the_pixel_shader_reads() {
    validate(STAND_IN_PIXEL);
    // ps_2_0: dcl t0; dcl v1; add oC0, t0, v1.
    let ps = [
        0xFFFF_0200,
        0x0200_001F,
        0x8000_0000,
        0xB00F_0000,
        0x0200_001F,
        0x8000_0000,
        0x900F_0001,
        0x0300_0002,
        0x800F_0800,
        0xB0E4_0000,
        0x90E4_0001,
        super::super::END,
    ];
    let varyings = vec![
        Semantic {
            usage: usage::TEXCOORD,
            index: 0,
        },
        Semantic {
            usage: usage::COLOR,
            index: 1,
        },
    ];
    let clips = [
        Clip::Off,
        Clip::Distances,
        Clip::Discard { per_sample: false },
        Clip::Discard { per_sample: true },
    ];
    for clip in clips {
        for fixed in [true, false] {
            let link = Link {
                centroid: centroid_everywhere(varyings.len()),
                varyings: varyings.clone(),
                clip,
                fixed,
                ..Link::default()
            };
            let p = converts(&ps, &link);
            let v = stand_in_vertex(&link);
            validate(&v);
            let read: Vec<&str> = p
                .lines()
                .skip_while(|l| !l.starts_with("struct In"))
                .take_while(|l| *l != "}")
                .filter(|l| l.contains("@location("))
                .collect();
            let clip_varyings = if matches!(clip, Clip::Discard { .. }) {
                2
            } else {
                0
            };
            assert_eq!(read.len(), 2 + clip_varyings, "{p}");
            for l in read {
                assert!(v.contains(l), "{clip:?}, fixed {fixed}: {l}\n{v}");
            }
        }
    }
}

/// A varying the vertex shader does not write reads as on the real Direct3D 9: COLOR0 white,
/// COLOR1 (0, 0, 0, 1) after shader model 1 or 2 and 0 after vs_3_0, anything else 0.
#[test]
fn an_unwritten_varying_has_direct3d_9s_value() {
    let s = |usage, index| Semantic { usage, index };
    assert_eq!(unwritten(s(usage::COLOR, 0), 2), "vec4<f32>(1.0)");
    assert_eq!(unwritten(s(usage::COLOR, 0), 3), "vec4<f32>(1.0)");
    assert_eq!(
        unwritten(s(usage::COLOR, 1), 1),
        "vec4<f32>(0.0, 0.0, 0.0, 1.0)"
    );
    assert_eq!(
        unwritten(s(usage::COLOR, 1), 2),
        "vec4<f32>(0.0, 0.0, 0.0, 1.0)"
    );
    assert_eq!(unwritten(s(usage::COLOR, 1), 3), "vec4<f32>(0.0)");
    assert_eq!(unwritten(s(usage::COLOR, 2), 2), "vec4<f32>(0.0)");
    assert_eq!(unwritten(s(usage::TEXCOORD, 0), 2), "vec4<f32>(0.0)");
    assert_eq!(unwritten(s(usage::FOG, 0), 1), "vec4<f32>(0.0)");
    // A vertex shader's output registers start at that value, so what a partial write
    // leaves keeps it: vs_2_0 dcl_position v0; mov oPos, v0; mov oD0.xyz, c0;
    // mov oD1.xyz, c0.
    let vs = [
        0xFFFE_0200,
        0x0200_001F,
        0x8000_0000,
        0x900F_0000,
        0x0200_0001,
        0xC00F_0000,
        0x90E4_0000,
        0x0200_0001,
        0xD007_0000,
        0xA0E4_0000,
        0x0200_0001,
        0xD007_0001,
        0xA0E4_0000,
        super::super::END,
    ];
    let varyings = vec![s(usage::COLOR, 0), s(usage::COLOR, 1)];
    let v = converts(
        &vs,
        &Link {
            inputs: vec![Input::Float(4)],
            centroid: centroid_everywhere(varyings.len()),
            varyings,
            ..Link::default()
        },
    );
    assert!(
        v.contains("var<private> oD0: vec4<f32> = vec4<f32>(1.0);"),
        "{v}"
    );
    assert!(
        v.contains("var<private> oD1: vec4<f32> = vec4<f32>(0.0, 0.0, 0.0, 1.0);"),
        "{v}"
    );
}

/// The device's link puts every varying at the centroid on both stages (the pixel shader
/// declares no `_centroid`), with the clip distances' own interpolation kept.
#[test]
fn every_varying_of_a_pair_is_interpolated_at_the_centroid() {
    let vs = super::super::tests::small_vertex_shader();
    // ps_2_0: dcl t0; mov oC0, t0 (no _centroid).
    let ps = [
        0xFFFF_0200,
        0x0200_001F,
        0x8000_0000,
        0xB00F_0000,
        0x0200_0001,
        0x800F_0800,
        0xB0E4_0000,
        super::super::END,
    ];
    let varyings = vec![
        Semantic {
            usage: usage::TEXCOORD,
            index: 0,
        },
        Semantic {
            usage: usage::COLOR,
            index: 0,
        },
    ];
    assert_eq!(centroid_everywhere(2), vec![true, true]);
    for clip in [Clip::Off, Clip::Discard { per_sample: true }] {
        let link = |inputs| Link {
            inputs,
            varyings: varyings.clone(),
            centroid: centroid_everywhere(varyings.len()),
            clip,
            ..Link::default()
        };
        let v = converts(&vs, &link(vec![Input::Float(4)]));
        let p = converts(&ps, &link(Vec::new()));
        for source in [&v, &p] {
            for l in 0..2 {
                assert!(
                    source.contains(&format!(
                        "@location({l}) @interpolate(perspective, centroid) l{l}: vec4<f32>"
                    )),
                    "{source}"
                );
            }
            assert_eq!(
                source.contains("@location(2) @interpolate(perspective, sample) k0"),
                clip != Clip::Off,
                "{source}"
            );
        }
    }
}

#[test]
fn texture_instructions_convert_to_valid_wgsl() {
    // ps_2_x: dcl t0; dcl_2d s0; dcl_cube s1; texld; texldp; texld (cube); dsx; texkill t0.
    let t = [
        0xFFFF_0201,
        0x0200_001F,
        0x8000_0000,
        0xB00F_0000,
        0x0200_001F,
        0x9000_0000,
        0xA00F_0800,
        0x0200_001F,
        0x9800_0000,
        0xA00F_0801,
        0x0300_0042,
        0x800F_0000,
        0xB0E4_0000,
        0xA0E4_0800,
        0x0301_0042,
        0x800F_0001,
        0xB0E4_0000,
        0xA0E4_0800,
        0x0300_0042,
        0x800F_0002,
        0xB0E4_0000,
        0xA0E4_0801,
        0x0200_005B,
        0x800F_0003,
        0xB0E4_0000,
        0x0100_0041,
        0xB00F_0000,
        0x0300_0002,
        0x800F_0000,
        0x80E4_0000,
        0x80E4_0001,
        0x0200_0001,
        0x800F_0800,
        0x80E4_0000,
        super::super::END,
    ];
    let link = Link {
        varyings: vec![Semantic {
            usage: usage::TEXCOORD,
            index: 0,
        }],
        ..Link::default()
    };
    let s = converts(&t, &link);
    assert!(s.contains("texture_cube<f32>"), "{s}");
    assert!(s.contains("/ (t0_in).w"), "{s}");
    assert!(s.contains("dpdx(t0_in)"), "{s}");
    assert!(s.contains("discard"), "{s}");
}

#[test]
fn malformed_bytecode_is_an_error_not_a_panic() {
    let end = super::super::END;
    // endif without if; mov without its source; if without endif; a label without a number.
    for t in [
        vec![0xFFFF_0300, 0x0000_002B, end],
        vec![0xFFFF_0300, 0x0100_0001, 0x800F_0000, end],
        vec![0xFFFF_0300, 0x0100_0028, 0xE0E4_0800, end],
        vec![0xFFFF_0300, 0x0000_001E, end],
        vec![0xFFFF_0300, 0x0000_001B, 0x0000_001D, end],
    ] {
        let p = parse(&t).unwrap();
        assert!(convert(&p, &Link::default()).is_err(), "{t:x?}");
    }
    // Every token of these shaders changed in turn: read or not, converted or not, never a panic.
    let shaders = [
        small_vertex_shader(),
        vec![
            0xFFFF_0300,
            0x0500_0030,
            0xF00F_0000,
            4,
            0,
            0,
            0,
            0x0100_0026,
            0xF0E4_0000,
            0x0300_0002,
            0x800F_0000,
            0x80E4_0000,
            0xA0E4_0000,
            0x0000_0027,
            0x0200_0001,
            0x800F_0800,
            0x80E4_0000,
            end,
        ],
    ];
    let mut seed = 0x1234_5678u32;
    for shader in &shaders {
        for at in 1..shader.len() {
            for _ in 0..16 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let mut t = shader.clone();
                t[at] = seed;
                if let Ok(p) = parse(&t) {
                    let _ = convert(&p, &Link::default());
                }
            }
        }
    }
}

#[test]
fn the_signature_names_shader_model_2_outputs() {
    let p = parse(&small_vertex_shader()).unwrap();
    let sig = signature(&p);
    assert_eq!(sig.inputs.len(), 1);
    assert_eq!(
        sig.outputs
            .iter()
            .map(|(_, s)| (s.usage, s.index))
            .collect::<Vec<_>>(),
        vec![(usage::POSITION, 0), (usage::TEXCOORD, 0)]
    );
}

/// With the registers from storage ([`Link::storage`]) a shader reads them from the ring at the
/// draw's blocks (found through its draw table entry, the instance number, handed to the pixel
/// shader at [`DRAW_SLOT`]): the same registers as the uniform blocks' at their fields' places;
/// without it the text names no storage at all.
#[test]
fn registers_from_storage_are_read_at_the_blocks_places() {
    // vs_2_0: dcl_position v0; mov oPos, v0; mov oT0, c1; ps_2_0: dcl t0; mov oC0, t0.
    let vs = [
        0xFFFE_0200,
        0x0200_001F,
        0x8000_0000,
        0x900F_0000,
        0x0200_0001,
        0xC00F_0000,
        0x90E4_0000,
        0x0200_0001,
        0xE00F_0000,
        0xA0E4_0001,
        0x0000_FFFF,
    ];
    let ps = [
        0xFFFF_0200,
        0x0200_001F,
        0x8000_0000,
        0xB00F_0000,
        0x0200_0001,
        0x800F_0800,
        0xB0E4_0000,
        0x0000_FFFF,
    ];
    let semantic = Semantic {
        usage: usage::TEXCOORD,
        index: 0,
    };
    let link = |storage| Link {
        inputs: vec![Input::Float(4)],
        varyings: vec![semantic],
        storage,
        ..Link::default()
    };
    let plain = converts(&vs, &link(false));
    assert!(
        !plain.contains("RING") && !plain.contains("TABLE"),
        "{plain}"
    );
    let v = converts(&vs, &link(true));
    assert!(v.contains(STORAGE_DECLARATIONS), "{v}");
    assert!(
        v.contains(
            "let entry = TABLE[input.draw];
    rb = entry.x;
    cb = entry.z;"
        ),
        "{v}"
    );
    assert!(v.contains("bitcast<vec4<f32>>(RING[cb + 1u])"), "{v}");
    assert!(
        v.contains("bitcast<vec4<f32>>(RING[rb + 20u]).xy"),
        "the device's values: {v}"
    );
    assert!(v.contains("out.draw = input.draw;"), "{v}");
    let p = converts(&ps, &link(true));
    assert!(
        p.contains(
            "rb = entry.y;
    cb = entry.w;"
        ),
        "{p}"
    );
    assert!(
        p.contains(&format!(
            "@location({DRAW_SLOT}) @interpolate(flat) draw: u32"
        )),
        "{p}"
    );
    // The fields' places as `Regs` lays them out.
    assert_eq!(
        ["i", "b", "sys", "fix", "bias", "clip"].map(|f| regs_field(f).0),
        [0, 16, 20, 24, 28, 32]
    );
    assert_eq!(REGS_C_OFFSET, 16 * 38);
}
