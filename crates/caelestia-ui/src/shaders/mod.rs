//! `wgpu` WGSL shader sources and `bytemuck`-verified uniform layouts.

use bytemuck::{Pod, Zeroable};

pub const BLOB_RECT_WGSL: &str = include_str!("blob_rect.wgsl");
pub const BLOB_GROUP_WGSL: &str = include_str!("blob_group.wgsl");
pub const AMBIENT_GLOW_WGSL: &str = include_str!("ambient_glow.wgsl");

/// Maximum number of `BlobRect` items merged in a single `BlobGroup` pass.
pub const MAX_BLOB_RECTS: usize = 16;

/// Single `BlobRect` uniform entry (`48` bytes, 16-byte aligned).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct BlobRectUniform {
    pub bounds: [f32; 4],
    pub radii: [f32; 4],
    pub deform: [f32; 4],
}

/// Multi-shape `BlobGroup` + `BlobInvertedRect` uniform buffer (`832` bytes, 16-byte aligned).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct BlobGroupUniforms {
    pub screen_size: [f32; 2],
    pub smoothing: f32,
    pub rect_count: u32,
    pub color: [f32; 4],
    /// `[left, right, top, bottom]` border thicknesses for `BlobInvertedRect`.
    pub inverted_borders: [f32; 4],
    /// `[border_rounding, enabled (0/1), overview_vertical_offset, sdf_border_offset]`.
    pub inverted_params: [f32; 4],
    pub rects: [BlobRectUniform; MAX_BLOB_RECTS],
}

/// Returns raw `bytemuck` uniform bytes for `BlobGroupUniforms`.
#[must_use]
pub fn blob_group_uniform_bytes(u: &BlobGroupUniforms) -> &[u8] {
    bytemuck::bytes_of(u)
}

/// Uniform buffer layout matching `blob_rect.wgsl` (`48` bytes, 16-byte aligned).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct BlobUniforms {
    pub bounds: [f32; 4],
    pub color: [f32; 4],
    pub radius: f32,
    pub deform: f32,
    pub _pad: [f32; 2],
}

/// Uniform buffer layout matching `ambient_glow.wgsl` (`48` bytes, 16-byte aligned).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct GlowUniforms {
    pub bounds: [f32; 4],
    pub color: [f32; 4],
    pub falloff: f32,
    pub intensity: f32,
    pub _pad: [f32; 2],
}

/// Compiles both WGSL shader modules against `device` to verify syntax and bindings headlessly.
pub fn compile_shader_modules(device: &wgpu::Device) -> (wgpu::ShaderModule, wgpu::ShaderModule) {
    let blob = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("caelestia-blob-rect"),
        source: wgpu::ShaderSource::Wgsl(BLOB_RECT_WGSL.into()),
    });
    let glow = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("caelestia-ambient-glow"),
        source: wgpu::ShaderSource::Wgsl(AMBIENT_GLOW_WGSL.into()),
    });
    (blob, glow)
}
