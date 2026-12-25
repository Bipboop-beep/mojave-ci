//! Tests for `state`.

use super::*;

#[test]
fn blending_is_off_by_default_and_follows_the_render_states() {
    let mut s = default_render_states(true);
    assert!(blend(&s).is_none());
    s[rs::ALPHABLENDENABLE] = 1;
    s[rs::SRCBLEND] = 5;
    s[rs::DESTBLEND] = 6;
    let b = blend(&s).unwrap();
    assert_eq!(b.color.src_factor, wgpu::BlendFactor::SrcAlpha);
    assert_eq!(b.color.dst_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
    assert_eq!(b.alpha, b.color);
    s[rs::SRCBLEND] = 13;
    let both = blend(&s).unwrap();
    assert_eq!(both.color.src_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
    assert_eq!(both.color.dst_factor, wgpu::BlendFactor::SrcAlpha);
}

#[test]
fn depth_defaults_to_less_equal_with_writes() {
    let s = default_render_states(true);
    let d = depth_stencil(&s, wgpu::TextureFormat::Depth24PlusStencil8);
    assert_eq!(d.depth_write_enabled, Some(true));
    assert_eq!(d.depth_compare, Some(wgpu::CompareFunction::LessEqual));
    assert_eq!(d.stencil, wgpu::StencilState::default());
    let off = default_render_states(false);
    assert_eq!(
        depth_stencil(&off, wgpu::TextureFormat::Depth24Plus).depth_compare,
        Some(wgpu::CompareFunction::Always)
    );
}

#[test]
fn counter_clockwise_culling_culls_wgpu_back_faces_of_a_clockwise_front() {
    assert_eq!(cull(3), Some(wgpu::Face::Back));
    assert_eq!(cull(2), Some(wgpu::Face::Front));
    assert_eq!(cull(1), None);
}

#[test]
fn point_sampling_without_mipmaps_stays_on_the_top_level() {
    let k = SamplerKey::new(&default_sampler_states(), true);
    let d = k.descriptor(true);
    assert_eq!(d.min_filter, wgpu::FilterMode::Nearest);
    assert_eq!((d.lod_min_clamp, d.lod_max_clamp), (0.0, 0.0));
    assert_eq!(d.address_mode_u, wgpu::AddressMode::Repeat);
}
