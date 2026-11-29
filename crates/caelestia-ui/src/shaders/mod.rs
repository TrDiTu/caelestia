//! `wgpu` WGSL shader sources and `bytemuck`-verified uniform layouts.

use bytemuck::{Pod, Zeroable};

pub const BLOB_RECT_WGSL: &str = include_str!("blob_rect.wgsl");
pub const AMBIENT_GLOW_WGSL: &str = include_str!("ambient_glow.wgsl");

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
