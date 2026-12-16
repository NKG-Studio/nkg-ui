use super::TINT;
use egui::{epaint::RectShape, layers::ShapeIdx, *};
use egui_wgpu::{
    RenderState, ScreenDescriptor,
    wgpu::{self, TextureFormat, TextureView},
};

/// Register once during eframe initialization. Draw the scene in the background
/// layer before the first glass frame. All panes sample that same unoccluded scene.
pub fn enable_frost(ctx: &Context, rs: &RenderState) {
    ctx.add_plugin(Frost::new(rs));
}

struct Targets {
    size: [u32; 2],
    scene: TextureView,
    blurred: TextureView,
    group: wgpu::BindGroup,
    id: TextureId,
}

struct Frost {
    rs: RenderState,
    pipeline: wgpu::RenderPipeline,
    targets: Option<Targets>,
}
impl Frost {
    fn new(rs: &RenderState) -> Self {
        let shader = rs
            .device
            .create_shader_module(wgpu::include_wgsl!("frost.wgsl"));
        let pipeline = rs
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Frosted panels"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    targets: &[Some(TextureFormat::Rgba8Unorm.into())],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                multisample: Default::default(),
                depth_stencil: None,
                multiview: None,
                cache: None,
            });
        Self {
            rs: rs.clone(),
            pipeline,
            targets: None,
        }
    }
    fn resize(&mut self, size: [u32; 2]) {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let device = &self.rs.device;
        let surface = |format| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("Frost backdrop"),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let scene = surface(self.rs.target_format);
        let blurred = surface(TextureFormat::Rgba8Unorm);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Frost input"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&scene),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let mut renderer = self.rs.renderer.write();
        let id = if let Some(old) = &self.targets {
            renderer.update_egui_texture_from_wgpu_texture(
                device,
                &blurred,
                wgpu::FilterMode::Linear,
                old.id,
            );
            old.id
        } else {
            renderer.register_native_texture(device, &blurred, wgpu::FilterMode::Linear)
        };
        self.targets = Some(Targets {
            size,
            scene,
            blurred,
            group,
            id,
        });
    }
}

// egui 0.33 paints a shadowed Frame as [shadow, rectangle]. Keep this
// version-specific detail here; do not sample the panel's own text or shadow.
fn pane(shape: &Shape) -> Option<&RectShape> {
    let Shape::Vec(parts) = shape else {
        return None;
    };
    match parts.last()? {
        Shape::Rect(rect) if rect.fill == TINT && rect.brush.is_none() => Some(rect),
        _ => None,
    }
}

impl Plugin for Frost {
    fn debug_name(&self) -> &'static str {
        "NKG glass"
    }

    fn on_end_pass(&mut self, ctx: &Context) {
        if ctx.will_discard() || ctx.viewport_id() != ViewportId::ROOT {
            return;
        }
        let background = LayerId::background();
        let mut layers = vec![background];
        ctx.memory(|m| layers.extend(m.layer_ids().filter(|id| *id != background)));
        let mut panels = Vec::new();
        let mut end = usize::MAX;
        ctx.graphics(|g| {
            for layer in layers {
                if let Some(list) = g.get(layer) {
                    for (i, s) in list.all_entries().enumerate() {
                        if pane(&s.shape).is_some() {
                            if layer == background {
                                end = end.min(i);
                            }
                            panels.push((layer, ShapeIdx(i)));
                        }
                    }
                }
            }
        });
        if panels.is_empty() || end == 0 {
            return;
        }
        let screen = ctx.viewport_rect();
        // One low-resolution pass for the whole window, independent of monitor DPI.
        let scale = 0.2;
        let size = [
            (screen.width() * scale).ceil() as u32,
            (screen.height() * scale).ceil() as u32,
        ];
        if size.contains(&0) {
            return;
        }
        let shapes = ctx.graphics(|g| {
            g.get(background)
                .map(|list| {
                    list.all_entries()
                        .take(end)
                        .filter(|s| !matches!(s.shape, Shape::Callback(_)))
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        });
        if shapes.is_empty() {
            return;
        }
        let jobs = ctx.tessellate(shapes, scale);
        // Managed images are uploaded by eframe after end_pass. Never render
        // missing textures or replay custom GPU callbacks in a second pass.
        {
            let renderer = self.rs.renderer.read();
            for job in &jobs {
                let epaint::Primitive::Mesh(mesh) = &job.primitive else {
                    return;
                };
                if renderer.texture(&mesh.texture_id).is_none() {
                    if matches!(mesh.texture_id, TextureId::Managed(_)) {
                        ctx.request_repaint();
                    }
                    return;
                }
            }
        }
        self.resize(size);
        let t = self.targets.as_ref().unwrap();
        let rs = &self.rs;
        let mut encoder = rs.device.create_command_encoder(&Default::default());
        let descriptor = ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: scale,
        };
        let mut renderer = rs.renderer.write();
        let buffers =
            renderer.update_buffers(&rs.device, &rs.queue, &mut encoder, &jobs, &descriptor);
        let attachment = |view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })
        };
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Glass scene"),
                    color_attachments: &[attachment(&t.scene)],
                    ..Default::default()
                })
                .forget_lifetime();
            renderer.render(&mut pass, &jobs, &descriptor);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Glass diffusion"),
                color_attachments: &[attachment(&t.blurred)],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &t.group, &[]);
            pass.draw(0..3, 0..1);
        }
        rs.queue
            .submit(buffers.into_iter().chain([encoder.finish()]));
        drop(renderer);
        let extent = vec2(size[0] as f32, size[1] as f32) / scale;
        ctx.graphics_mut(|g| {
            for (layer, i) in panels {
                g.entry(layer).mutate_shape(i, |s| {
                    let Some(frame) = pane(&s.shape) else { return };
                    let rect = frame.rect;
                    let uv = Rect::from_min_max(
                        (rect.min.to_vec2() / extent).to_pos2(),
                        (rect.max.to_vec2() / extent).to_pos2(),
                    );
                    let glass = RectShape::filled(rect, frame.corner_radius, Color32::WHITE)
                        .with_texture(t.id, uv);
                    if let Shape::Vec(parts) = &mut s.shape {
                        parts.insert(parts.len() - 1, Shape::Rect(glass));
                    }
                });
            }
        });
    }
}

impl Drop for Frost {
    fn drop(&mut self) {
        if let Some(targets) = &self.targets {
            self.rs.renderer.write().free_texture(&targets.id);
        }
    }
}
