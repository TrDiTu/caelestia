//! Shared GPU `BlobGroup` border cutout and drawer `smin` backdrop widget.

use iced_core::layout::{Limits, Node};
use iced_core::renderer::Style;
use iced_core::widget::Tree;
use iced_core::{Element, Layout, Length, Rectangle, Size, Widget, mouse};
use iced_wgpu::Renderer;
use iced_wgpu::graphics::Viewport;
use iced_wgpu::primitive::{Pipeline, Primitive, Renderer as PrimitiveRenderer};

use crate::shaders::{BLOB_GROUP_WGSL, BlobGroupUniforms, blob_group_uniform_bytes};

/// Scales [`BlobGroupUniforms`] from logical pixels into physical fragment coordinates.
#[must_use]
pub fn scale_blob_uniforms(mut u: BlobGroupUniforms, scale_factor: f32) -> BlobGroupUniforms {
    if (scale_factor - 1.0).abs() <= f32::EPSILON || scale_factor <= 0.0 {
        return u;
    }
    u.screen_size[0] *= scale_factor;
    u.screen_size[1] *= scale_factor;
    u.smoothing *= scale_factor;
    for b in &mut u.inverted_borders {
        *b *= scale_factor;
    }
    u.inverted_params[0] *= scale_factor;
    u.inverted_params[2] *= scale_factor;
    u.inverted_params[3] *= scale_factor;
    let count = (u.rect_count as usize).min(u.rects.len());
    for rect in &mut u.rects[..count] {
        for v in &mut rect.bounds {
            *v *= scale_factor;
        }
        for r in &mut rect.radii {
            *r *= scale_factor;
        }
        rect.deform[0] *= scale_factor;
    }
    u
}

/// Persistent `wgpu` pipeline and reusable uniform buffer for [`BlobGroupPrimitive`].
pub struct BlobGroupPipeline {
    pipeline: wgpu::RenderPipeline,
    uniform_buf: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl Pipeline for BlobGroupPipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("caelestia_blob_group_shader"),
            source: wgpu::ShaderSource::Wgsl(BLOB_GROUP_WGSL.into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("caelestia_blob_group_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("caelestia_blob_group_pl"),
            bind_group_layouts: &[&bgl],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("caelestia_blob_group_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("caelestia_blob_group_uniforms"),
            size: std::mem::size_of::<BlobGroupUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("caelestia_blob_group_bg"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buf.as_entire_binding(),
            }],
        });
        Self {
            pipeline,
            uniform_buf,
            bind_group,
        }
    }
}

/// Iced `wgpu` primitive rendering [`BLOB_GROUP_WGSL`] inside the active render pass.
#[derive(Debug, Clone, Copy)]
pub struct BlobGroupPrimitive {
    pub uniforms: BlobGroupUniforms,
}

impl Primitive for BlobGroupPrimitive {
    type Pipeline = BlobGroupPipeline;

    fn prepare(
        &self,
        pipeline: &mut Self::Pipeline,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let scaled = scale_blob_uniforms(self.uniforms, viewport.scale_factor());
        queue.write_buffer(&pipeline.uniform_buf, 0, blob_group_uniform_bytes(&scaled));
    }

    fn draw(&self, pipeline: &Self::Pipeline, render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        render_pass.set_pipeline(&pipeline.pipeline);
        render_pass.set_bind_group(0, &pipeline.bind_group, &[]);
        render_pass.draw(0..3, 0..1);
        true
    }
}

struct BlobGroupLayer {
    uniforms: BlobGroupUniforms,
}

impl<M> Widget<M, iced_core::Theme, Renderer> for BlobGroupLayer {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &Limits) -> Node {
        Node::new(limits.max())
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &iced_core::Theme,
        _style: &Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        renderer.draw_primitive(
            layout.bounds(),
            BlobGroupPrimitive {
                uniforms: self.uniforms,
            },
        );
    }
}

/// Creates a full-surface [`BLOB_GROUP_WGSL`] backdrop layer for `PanelKind::Drawers`.
#[must_use]
pub fn blob_group_layer<'a, M: 'a>(
    uniforms: BlobGroupUniforms,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    Element::new(BlobGroupLayer { uniforms })
}

#[cfg(test)]
mod tests {
    use super::scale_blob_uniforms;
    use crate::shaders::{BlobGroupUniforms, BlobRectUniform};

    #[test]
    fn scales_uniforms_by_hidpi_factor() {
        let mut u: BlobGroupUniforms = bytemuck::Zeroable::zeroed();
        u.screen_size = [1920.0, 1080.0];
        u.smoothing = 20.0;
        u.inverted_borders = [10.0, 10.0, 10.0, 40.0];
        u.inverted_params = [25.0, 1.0, 0.0, 0.0];
        u.rect_count = 1;
        u.rects[0] = BlobRectUniform {
            bounds: [100.0, 50.0, 400.0, 300.0],
            radii: [18.0; 4],
            deform: [0.1, 0.0, 0.0, 0.0],
        };

        let scaled = scale_blob_uniforms(u, 1.5);
        assert_eq!(scaled.screen_size, [2880.0, 1620.0]);
        assert!((scaled.smoothing - 30.0).abs() < f32::EPSILON);
        assert_eq!(scaled.inverted_borders, [15.0, 15.0, 15.0, 60.0]);
        assert!((scaled.inverted_params[0] - 37.5).abs() < f32::EPSILON);
        assert!((scaled.inverted_params[1] - 1.0).abs() < f32::EPSILON);
        assert_eq!(scaled.rects[0].bounds, [150.0, 75.0, 600.0, 450.0]);
        assert_eq!(scaled.rects[0].radii, [27.0; 4]);
    }
}
