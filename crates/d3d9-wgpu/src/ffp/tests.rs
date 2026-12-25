//! Tests for `ffp`.

use super::*;

#[test]
fn the_movies_fvf_is_a_pretransformed_position_and_one_coordinate_pair() {
    // D3DFVF_XYZRHW | D3DFVF_TEX1: 16 bytes of position, 8 of texture coordinates: the
    // movie's 24-byte vertices (exe 00ec0280).
    assert_eq!(
        fvf_elements(0x104),
        Some(vec![(0, 3, POSITIONT, 0), (16, 1, TEXCOORD, 0)])
    );
}

#[test]
fn every_fvf_part_lands_where_direct3d_9_puts_it() {
    // XYZB3 | LASTBETA_UBYTE4 | NORMAL | PSIZE | DIFFUSE | SPECULAR | TEX3 with set 1 of
    // three floats and set 2 of one.
    let fvf = 0xA | 0x1000 | 0x10 | 0x20 | 0x40 | 0x80 | 0x300 | (1 << 18) | (3 << 20);
    assert_eq!(
        fvf_elements(fvf),
        Some(vec![
            (0, 2, POSITION, 0),
            (12, 1, BLENDWEIGHT, 0),
            (20, UBYTE4, BLENDINDICES, 0),
            (24, 2, NORMAL, 0),
            (36, 0, PSIZE, 0),
            (40, D3DCOLOR, COLOR, 0),
            (44, D3DCOLOR, COLOR, 1),
            (48, 1, TEXCOORD, 0),
            (56, 2, TEXCOORD, 1),
            (68, 0, TEXCOORD, 2),
        ])
    );
    assert_eq!(fvf_elements(0x4002), Some(vec![(0, 3, POSITION, 0)]));
    assert_eq!(
        fvf_elements(0xE | 0x8000),
        Some(vec![
            (0, 2, POSITION, 0),
            (12, 3, BLENDWEIGHT, 0),
            (28, D3DCOLOR, BLENDINDICES, 0)
        ])
    );
    assert_eq!(fvf_elements(0), None);
    assert_eq!(fvf_elements(0x40), None);
}

#[test]
fn the_viewports_constants_put_its_corners_on_clip_space_corners() {
    let [c0, c1] = vertex_constants([100.0, 50.0, 400.0, 200.0, 0.25, 0.75]);
    let x = |px: f32| px * c0[0] + c0[2];
    let y = |py: f32| py * c0[1] + c0[3];
    assert_eq!((x(100.0), x(500.0)), (-1.0, 1.0));
    assert_eq!((y(50.0), y(250.0)), (1.0, -1.0));
    let z = |d: f32| d * c1[0] + c1[1];
    assert_eq!((z(0.25), z(0.75)), (0.0, 1.0));
    assert_eq!(
        vertex_constants([0.0, 0.0, 8.0, 8.0, 0.5, 0.5])[1],
        [0.0; 4]
    );
}

#[test]
fn the_default_stages_modulate_the_texture_and_take_its_alpha() {
    let s = default_stage_states();
    let k = PixelKey::of(&s, |_| false, false).unwrap();
    assert_eq!(k.stages.len(), 1);
    assert_eq!(
        k.stages[0].colour[..3],
        [top::MODULATE, ta::TEXTURE, ta::CURRENT]
    );
    assert_eq!(k.stages[0].alpha[..2], [top::SELECTARG1, ta::TEXTURE]);
    crate::sm::parse(&pixel_tokens(&k)).expect("a pixel shader the converter reads");
    let v = vertex_tokens(VertexKey {
        diffuse: true,
        specular: false,
        texcoords: 1,
    });
    crate::sm::parse(&v).expect("a vertex shader the converter reads");
}

#[test]
fn operations_and_arguments_it_does_not_provide_are_named() {
    let mut s = default_stage_states();
    s[0][tss::COLOROP] = top::PREMODULATE;
    assert!(PixelKey::of(&s, |_| false, false)
        .unwrap_err()
        .contains("operation 17"));
    let mut s = default_stage_states();
    s[0][tss::TEXCOORDINDEX] = 0x10000;
    assert!(PixelKey::of(&s, |_| false, false).is_err());
    let mut s = default_stage_states();
    s[0][tss::ALPHAOP] = top::MODULATEALPHA_ADDCOLOR;
    assert!(PixelKey::of(&s, |_| false, false).is_err());
    let mut s = default_stage_states();
    s[0][tss::COLOROP] = top::DISABLE;
    assert_eq!(
        PixelKey::of(&s, |_| false, false).unwrap().stages,
        Vec::new()
    );
}
