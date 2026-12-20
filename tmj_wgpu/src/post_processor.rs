// 自定义 PostProcessor：保持宽高比（contain）把固定逻辑分辨率的内容纹理
// 用 GPU 最近邻采样铺到窗口/全屏 surface 上。
//
// 关键点：
// - uniform 只在 surface 尺寸变化时计算一次，process 里只执行预构建的 RenderBundle
// - 不做每帧日志/分配
// - 固定逻辑分辨率 239×67，由 Viewport::Shrink 在 backend 里保证终端格数不变

use std::mem::size_of;
use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use ratatui_wgpu::wgpu::{
    include_wgsl, AddressMode, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, Buffer,
    BufferBindingType, BufferUsages, Color,
    ColorTargetState, ColorWrites, CommandEncoder, Device, FilterMode, FragmentState, LoadOp,
    MipmapFilterMode, MultisampleState, Operations, PipelineCompilationOptions,
    PipelineLayoutDescriptor, PrimitiveState, PrimitiveTopology, Queue, RenderBundle,
    RenderBundleDescriptor, RenderBundleEncoderDescriptor, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, Sampler, SamplerBindingType,
    SamplerDescriptor, ShaderStages, StoreOp, SurfaceConfiguration, TextureSampleType,
    TextureView, TextureViewDimension, VertexState,
    util::{BufferInitDescriptor, DeviceExt},
};
use ratatui_wgpu::PostProcessor;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct BlitUniforms {
    // 内容在 surface 上的矩形 (x, y, width, height)，单位为物理像素
    dest: [f32; 4],
    // x: surface 是否为 sRGB
    params: [f32; 4],
}

/// 内容纹理的像素尺寸，在构建 backend 时通过 UserData 传入。
#[derive(Clone, Copy)]
pub struct ScalingSettings {
    pub content_width: u32,
    pub content_height: u32,
}

pub struct ScalingPostProcessor {
    uniforms: Buffer,
    bindings: BindGroupLayout,
    sampler: Sampler,
    pipeline: RenderPipeline,
    blitter: RenderBundle,
    content: ScalingSettings,
    last_surface: Option<(u32, u32)>,
}

fn compute_uniforms(content: ScalingSettings, surface_config: &SurfaceConfiguration) -> BlitUniforms {
    let content_w = content.content_width.max(1) as f32;
    let content_h = content.content_height.max(1) as f32;
    let surf_w = surface_config.width.max(1) as f32;
    let surf_h = surface_config.height.max(1) as f32;

    // contain：保持宽高比，完整显示内容，多余区域留黑边
    let scale = (surf_w / content_w).min(surf_h / content_h);
    let disp_w = content_w * scale;
    let disp_h = content_h * scale;
    let offset_x = (surf_w - disp_w) * 0.5;
    let offset_y = (surf_h - disp_h) * 0.5;

    BlitUniforms {
        dest: [offset_x, offset_y, disp_w, disp_h],
        params: [if surface_config.format.is_srgb() { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0],
    }
}

impl PostProcessor for ScalingPostProcessor {
    type UserData = ScalingSettings;

    fn compile(
        device: &Device,
        text_view: &TextureView,
        surface_config: &SurfaceConfiguration,
        user_data: Self::UserData,
    ) -> Self {
        let initial = compute_uniforms(user_data, surface_config);
        let uniforms = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Scaling Blit Uniforms"),
            contents: bytemuck::bytes_of(&initial),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Nearest,
            min_filter: FilterMode::Nearest,
            mipmap_filter: MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Scaling Blit Bindings Layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(size_of::<BlitUniforms>() as u64),
                    },
                    count: None,
                },
            ],
        });

        let shader = device.create_shader_module(include_wgsl!("shaders/contain_blit.wgsl"));

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Scaling Blit Layout"),
            bind_group_layouts: &[&layout],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Scaling Blitter Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format: surface_config.format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let blitter = build_blitter(
            device,
            &layout,
            text_view,
            &sampler,
            &uniforms,
            surface_config,
            &pipeline,
        );

        Self {
            uniforms,
            bindings: layout,
            sampler,
            pipeline,
            blitter,
            content: user_data,
            last_surface: Some((surface_config.width, surface_config.height)),
        }
    }

    fn resize(
        &mut self,
        device: &Device,
        text_view: &TextureView,
        surface_config: &SurfaceConfiguration,
    ) {
        self.blitter = build_blitter(
            device,
            &self.bindings,
            text_view,
            &self.sampler,
            &self.uniforms,
            surface_config,
            &self.pipeline,
        );
        self.last_surface = None;
    }

    fn process(
        &mut self,
        encoder: &mut CommandEncoder,
        queue: &Queue,
        _text_view: &TextureView,
        surface_config: &SurfaceConfiguration,
        surface_view: &TextureView,
    ) {
        let surface = (surface_config.width, surface_config.height);
        if self.last_surface != Some(surface) {
            let uniforms = compute_uniforms(self.content, surface_config);
            queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
            self.last_surface = Some(surface);
        }

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("Scaling Blit Pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: surface_view,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: StoreOp::Store,
                },
                depth_slice: None,
            })],
            ..Default::default()
        });

        pass.execute_bundles(Some(&self.blitter));
    }
}

fn build_blitter(
    device: &Device,
    layout: &BindGroupLayout,
    text_view: &TextureView,
    sampler: &Sampler,
    uniforms: &Buffer,
    surface_config: &SurfaceConfiguration,
    pipeline: &RenderPipeline,
) -> RenderBundle {
    let bindings = device.create_bind_group(&BindGroupDescriptor {
        label: Some("Scaling Blit Bindings"),
        layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(text_view),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(sampler),
            },
            BindGroupEntry {
                binding: 2,
                resource: uniforms.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_render_bundle_encoder(&RenderBundleEncoderDescriptor {
        label: Some("Scaling Blit Pass Encoder"),
        color_formats: &[Some(surface_config.format)],
        depth_stencil: None,
        sample_count: 1,
        multiview: None,
    });

    encoder.set_pipeline(pipeline);
    encoder.set_bind_group(0, &bindings, &[]);
    encoder.draw(0..3, 0..1);

    encoder.finish(&RenderBundleDescriptor {
        label: Some("Scaling Blit Pass Bundle"),
    })
}
