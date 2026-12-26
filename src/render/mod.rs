pub mod camera;
pub mod culling;
pub mod gui;
pub mod mesher;
pub mod mesh_loader;
pub mod textures;
pub mod vertex;

use std::{collections::HashMap, sync::Arc};
use glam::{Mat4, Vec2, Vec3, Vec4};
use winit::window::Window;
use wgpu::{PresentMode, util::DeviceExt};
use crate::{entity::{Entity, EntityKind, model::{mesh, model}, physics, player}, input::Input, render::{camera::{Camera, frustum_planes, raycast}, culling::{Culler, FaceMask, SECTIONS, SectionPockets}, gui::{GuiVertex, SCALE, iso_cube, px_to_uv, sprite, text}, textures::{Atlas, mipmaps}, vertex::{EntityVertex, LineVertex, Vertex}}, world::{World, block::{self, Blocks}, chunk::{Chunk, RENDER_DISTANCE, WIDTH}, noise}};

const DAY_LENGTH: f32 = 60.0;
const NIGHT: f32 = 0.1;

pub struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    depth_view: wgpu::TextureView,
    camera: Camera,
    chunk_meshes: HashMap<(i32, i32), ChunkMesh>,
    target: Option<((i32, i32, i32), (i32, i32, i32))>,
    line_pipeline: wgpu::RenderPipeline,
    line_bind_group: wgpu::BindGroup,
    line_buffer: wgpu::Buffer,
    cooldown: f32,
    gui_pipeline: wgpu::RenderPipeline,
    gui_buffer: wgpu::Buffer,
    gui_vertex_count: u32,
    gui_bind_group: wgpu::BindGroup,
    selected: usize,
    atlas_gui_bind_group: wgpu::BindGroup,
    gui_part_count: u32,
    hotbar_part_count: u32,
    font_gui_bind_group: wgpu::BindGroup,
    frames: u32,
    fps_timer: f32,
    fps: f32,
    frustum: [Vec4; 6],
    water_pipeline: wgpu::RenderPipeline,
    water_bind_group: wgpu::BindGroup,
    underwater: bool,
    quad_index_buffer: wgpu::Buffer,
    quad_capacity: u32,
    culler: Culler,
    view_proj: Mat4,
    start_pocket: [FaceMask; 6],
    drawn_quads: u32,
    drawn_sections: usize,
    pub remesh: Vec<(i32, i32)>,
    time: f32,
    entity_vertex_buffer: wgpu::Buffer,
    entity_vertex_count: u32,
    entity_vertex_pipeline: wgpu::RenderPipeline,
    entity_vertex_bind_group: wgpu::BindGroup,
    pub spawn: Vec<Entity>,
}

impl Renderer {
    pub fn new(window: Arc<Window>, atlas: &Atlas) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window).unwrap();
        let options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = pollster::block_on(instance.request_adapter(&options)).unwrap();
        println!("GPU: {}", adapter.get_info().name);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
        let mut config = surface.get_default_config(&adapter, size.width, size.height).unwrap();
        config.present_mode = PresentMode::Immediate;
        surface.configure(&device, &config);
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let gui_shader = device.create_shader_module(wgpu::include_wgsl!("gui.wgsl"));
        let attributes = wgpu::vertex_attr_array![0 => Uint32x2];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attributes,
        };
        let origin_attributes = wgpu::vertex_attr_array![1 => Sint32x2];
        let origin_layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<[i32; 2]>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &origin_attributes,
        };
        let line_attributes = wgpu::vertex_attr_array![0 => Float32x3];
        let line_layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<LineVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &line_attributes,
        };
        let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex_line"),
                compilation_options: Default::default(),
                buffers: &[Some(line_layout)],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment_line"),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(vertex_layout.clone()), Some(origin_layout.clone())],
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let water_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(vertex_layout.clone()), Some(origin_layout.clone())],
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment_water"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let mm = mipmaps(atlas.image.clone());
        let mut mm_raw: Vec<u8> = Vec::new();
        for i in mm {
            mm_raw.extend_from_slice(i.as_raw());
        }
        let atlas_texture = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: 256, height: 256, depth_or_array_layers: 1 },
                mip_level_count: 5,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &mm_raw,
        );
        let atlas_view = atlas_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let atlas_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let chunk_meshes: HashMap<(i32, i32), ChunkMesh> = HashMap::new();
        let camera: Camera = Camera::new();
        let uniform = camera_uniform(&camera, (config.width as f32) / (config.height as f32), false, &[], 1.0, [0.2, 0.5, 0.9]);
        let camera_buffer: wgpu::Buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let line_bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &line_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });
        let camera_bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }, wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&atlas_view),
            }, wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&atlas_sampler),
            }],
        });
        let water_bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &water_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }, wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&atlas_view),
            }, wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&atlas_sampler),
            }],
        });
        let line_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (48 * size_of::<LineVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let gui_attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x2];
        let gui_layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<GuiVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &gui_attributes,
        };
        let gui_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &gui_shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(gui_layout)],
            },
            primitive: wgpu::PrimitiveState {
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &gui_shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let gui_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (4096 * size_of::<GuiVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let gui_image = image::open("assets/gui/gui.png").unwrap().to_rgba8();
        let gui_texture = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: gui_image.width(), height: gui_image.height(), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            gui_image.as_raw(),
        );
        let gui_view = gui_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let gui_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let gui_bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &gui_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&gui_view),
            }, wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&gui_sampler),
            }],
        });
        let atlas_gui_bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &gui_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&atlas_view),
            }, wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&gui_sampler),
            }],
        });
        let font_image = image::open("assets/gui/font.png").unwrap().to_rgba8();
        let font_texture = device.create_texture_with_data(
            &queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: font_image.width(), height: font_image.height(), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            font_image.as_raw(),
        );
        let font_view = font_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let font_gui_bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &gui_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&font_view),
            }, wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&gui_sampler),
            }],
        });
        let depth_view: wgpu::TextureView = create_depth_view(&device, config.width, config.height);
        let frustum = [Vec4::ZERO; 6];
        let quad_capacity = 1 << 16;
        let quad_index_buffer = quad_indices(&device, quad_capacity);
        let culler = Culler::new(RENDER_DISTANCE);
        let entity_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (4096 * size_of::<EntityVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entity_vertex_attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32];
        let entity_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<EntityVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &entity_vertex_attributes,
        };
        let entity_vertex_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex_entity"),
                compilation_options: Default::default(),
                buffers: &[Some(entity_vertex_layout.clone())],
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let entity_vertex_bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &entity_vertex_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }, wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&atlas_view),
            }, wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&atlas_sampler),
            }],
        });
        let spawn: Vec<Entity> = Vec::new();
        Self { surface, device, queue, config, pipeline, camera_buffer, 
            camera_bind_group, depth_view, camera, chunk_meshes,
            target: None, line_pipeline, line_bind_group, line_buffer,
            cooldown: 0.0, gui_pipeline, gui_buffer, gui_vertex_count: 0,
            gui_bind_group, selected: 0, atlas_gui_bind_group, gui_part_count: 0, 
            hotbar_part_count: 0, font_gui_bind_group, frames: 0, fps_timer: 0.0,
            fps: 0.0, frustum, water_pipeline, water_bind_group, underwater: false,
            quad_index_buffer, quad_capacity, culler, view_proj: Mat4::IDENTITY,
            start_pocket: [[u64::MAX; 4]; 6], drawn_quads: 0, drawn_sections: 0,
            remesh: Vec::new(), time: DAY_LENGTH * 0.25,
            entity_vertex_buffer, entity_vertex_count: 0, entity_vertex_pipeline,
            entity_vertex_bind_group, spawn }
    }

    pub fn add_chunk(&mut self, m: mesher::MeshData, cx: i32, cz: i32) {
        let quads = (m.vertices.len().max(m.water.len()) / 4) as u32;
        if quads > self.quad_capacity {
            self.quad_capacity = quads.next_power_of_two();
            self.quad_index_buffer = quad_indices(&self.device, self.quad_capacity);
        }
        let vb = |data: &[Vertex]| (!data.is_empty()).then(|| self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None, contents: bytemuck::cast_slice(data), usage: wgpu::BufferUsages::VERTEX,
        }));
        let origin = [cx * WIDTH as i32, cz * WIDTH as i32];
        let chunk_mesh = ChunkMesh {
            vertex_buffer: vb(&m.vertices),
            sections: m.sections,
            pockets: m.pockets,
            top: m.top,
            water_buffer: vb(&m.water),
            water_quads: (m.water.len() / 4) as u32,
            origin_buffer: self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None, contents: bytemuck::cast_slice(&origin), usage: wgpu::BufferUsages::VERTEX,
            }),
        };
        self.chunk_meshes.insert((cx, cz), chunk_mesh);
    }

    pub fn remove_chunk(&mut self, cx: i32, cz: i32) {
        self.chunk_meshes.remove(&(cx, cz));
    }

    pub fn update_gui(&mut self, blocks: &Blocks) {
        let mut gui: Vec<GuiVertex> = Vec::new();
        let sw = self.config.width as f32;
        let sh = self.config.height as f32;
        // cross hair
        let uv_min = px_to_uv(0.0, 0.0);
        let uv_max = px_to_uv(7.0, 7.0);
        let w  = 7.0 * SCALE;
        let h  = 7.0 * SCALE;
        gui.extend(sprite((sw / 2.0 - w / 2.0).floor() , (sh / 2.0 - h / 2.0).floor(), w, h,
            uv_min, uv_max,[1.0, 1.0, 1.0, 1.0], sw, sh));
        // hotbar
        let hotbar_scale = SCALE * 3.0;
        let uv_min = px_to_uv(0.0, 7.0);
        let uv_max = px_to_uv(82.0, 17.0);
        let hotbar_w  = 82.0 * hotbar_scale;
        let h  = 10.0 * hotbar_scale;
        gui.extend(sprite((sw / 2.0 - hotbar_w / 2.0).floor() , (sh - sh / 6.0).floor(), hotbar_w, h,
            uv_min, uv_max,[1.0, 1.0, 1.0, 1.0], sw, sh));
        // selected hotbar
        let uv_min = px_to_uv(0.0, 17.0);
        let uv_max = px_to_uv(12.0, 29.0);
        let w  = 12.0 * hotbar_scale;
        let h  = 12.0 * hotbar_scale;
        gui.extend(sprite((sw / 2.0 - hotbar_w / 2.0 + (self.selected as f32 * 9.0 - 1.0) * hotbar_scale).floor(),
            (sh - sh / 6.0 - 1.0 * hotbar_scale).floor(), w, h, uv_min, uv_max,
            [1.0, 1.0, 1.0, 1.0], sw, sh));
        self.gui_part_count = gui.len() as u32;
        // block icons
        for i in 0..9 {
            let b: &block::BlockInfo = blocks.get(block::HOTBAR[i]);
            gui.extend(iso_cube((sw / 2.0 - hotbar_w / 2.0).floor() + (2 + 9 * i) as f32 * hotbar_scale,
                (sh - sh / 6.0).floor() + 1.5 * hotbar_scale, 6.0 * hotbar_scale, b.top, b.side, sw, sh));
        }
        self.hotbar_part_count = gui.len() as u32;
        // text
        let p = self.camera_position();
        let xyz = format!("X: {:.1} Y: {:.1} Z: {:.1}", p.x, p.y, p.z);
        gui.extend(text(10.0, 50.0, &xyz, sw, sh, [1.0, 1.0, 1.0, 1.0], SCALE));
        let fps = format!("FPS: {:.0}", self.fps);
        gui.extend(text(10.0, 50.0 + SCALE * 20.0, &fps, sw, sh, [1.0, 1.0, 1.0, 1.0], SCALE));
        let drawn = format!("Quads: {}k Sections: {}", self.drawn_quads / 1000, self.drawn_sections);
        gui.extend(text(10.0, 50.0 + SCALE * 40.0, &drawn, sw, sh, [1.0, 1.0, 1.0, 1.0], SCALE));
        let time = format!("Day: {:.2}", daylight(self.time));
        gui.extend(text(10.0, 50.0 + SCALE * 60.0, &time, sw, sh, [1.0, 1.0, 1.0, 1.0], SCALE));
        self.queue.write_buffer(&self.gui_buffer, 0, bytemuck::cast_slice(&gui));
        self.gui_vertex_count = gui.len() as u32;
    }

    pub fn set_selected(&mut self, input: &mut &Input) {
        if let Some(s) = input.selected_slot { self.selected = s as usize }
        if input.scroll > 0 {
            self.selected = (self.selected + 9 - 1) % 9;
        } else if input.scroll < 0 {
            self.selected = (self.selected + 1) % 9;
        }
    }

    pub fn update_camera(&mut self, input: &Input, dt: f32, player: &mut Entity, world: &mut World, blocks: &Blocks) {
        player::update(player, input, self.camera.yaw, dt);
        physics::move_and_collide(player, world, blocks, dt);
        self.camera.update(input, player.position);
        self.target = raycast(self.camera.position, self.camera.forward(), world, blocks);
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.time = (self.time + dt) % DAY_LENGTH;
        if let Some((hit, prev)) = self.target {
            if input.left_held && self.cooldown <= 0.0 {
                let (x, y, z) = hit;
                if world.get_block(x, y, z) == block::TNT {
                    self.spawn.push( Entity::new(
                        EntityKind::Tnt { fuse: 4.0 },
                        Vec3 { x: x as f32 + 0.5, y: y as f32, z: z as f32 + 0.5 },
                        Vec2{ x: 0.98, y: 0.98 })
                    );
                }
                world.set_block(x, y, z, block::AIR);
                self.rebuild_around(x, z, world, blocks);
                self.cooldown = 0.25;
            } else if input.right_held && self.cooldown <= 0.0 {
                let (x, y, z) = prev;
                let old = world.get_block(x, y, z);
                world.set_block(x, y, z, block::HOTBAR[self.selected]);
                if !physics::collides(player.position, world, blocks, player.size) {
                    self.rebuild_around(x, z, world, blocks);
                    self.cooldown = 0.25;
                } else {
                    world.set_block(x, y, z, old);
                }
            }
        }

        let p = self.camera.position;
        self.underwater = world.get_block(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32) == block::WATER;

        self.frames += 1;
        self.fps_timer += dt;
        if self.fps_timer >= 0.5 {
            self.fps = self.frames as f32 / self.fps_timer;
            self.frames = 0;
            self.fps_timer = 0.0;
        }

        if let Some((hit, _)) = self.target {
            let mut vertices = outline_vertices(hit, 0.002);
            vertices.extend(outline_vertices(hit, 0.003));
            self.queue.write_buffer(&self.line_buffer, 0, bytemuck::cast_slice(&vertices));
        }
        let flashing: Vec<(i32, i32, i32)> = Vec::new();
        let uniform = camera_uniform(&self.camera, (self.config.width as f32) / (self.config.height as f32), self.underwater, &flashing, daylight(self.time), sky_colour(self.time));
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&uniform));
        self.view_proj = self.camera.matrix((self.config.width as f32) / (self.config.height as f32));
        self.frustum = frustum_planes(self.view_proj);
        self.start_pocket = culling::camera_pocket(world, blocks, self.camera.position);
    }

    pub fn update_entities(&mut self, entities: &[Entity], player: usize, blocks: &Blocks) {
        let mut vertices: Vec<EntityVertex> = Vec::new();
        for (index, entity) in entities.iter().enumerate() {
            if index != player {
                mesh(entity, &model(&entity.kind, blocks), &mut vertices);
            }
        }
        vertices.truncate(4096);
        self.queue.write_buffer(&self.entity_vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        self.entity_vertex_count = vertices.len() as u32;
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            let uniform = camera_uniform(&self.camera, (width as f32) / (height as f32), self.underwater, &[], 1.0, [0.2, 0.5, 0.9]);
            self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&uniform));
            self.depth_view = create_depth_view(&self.device, width, height);
        }
    }

    pub fn draw(&mut self) {
        let wgpu::CurrentSurfaceTexture::Success(frame) = self.surface.get_current_texture() else {
            self.surface.configure(&self.device, &self.config);
            return;
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let d = daylight(self.time);
        let c = sky_colour(self.time);
        let clear = if self.underwater {
            wgpu::Color { r: 0.1 * d as f64, g: 0.25 * d as f64, b: 0.6 * d as f64, a: 1.0 }
        } else {
            wgpu::Color { r: c[0] as f64, g: c[1] as f64, b: c[2] as f64, a: 1.0 }
        };

        let (ccx, ccz) = culling::camera_chunk(self.camera.position);
        let r = self.culler.radius();
        let w = self.culler.width();
        let mut slots: Vec<Option<&ChunkMesh>> = vec![None; w * w];
        for (&(cx, cz), mesh) in &self.chunk_meshes {
            let (dx, dz) = (cx - ccx, cz - ccz);
            if dx.abs() <= r && dz.abs() <= r {
                slots[((dz + r) * w as i32 + dx + r) as usize] = Some(mesh);
            }
        }
        let pockets: Vec<Option<(&[SectionPockets; SECTIONS], usize)>> = slots.iter().map(|m| m.map(|m| (&m.pockets, m.top))).collect();
        self.culler.cull(self.camera.position, self.view_proj, &self.frustum, &self.start_pocket, &pockets);
        let mut masks = vec![0u32; w * w];
        let mut order: Vec<usize> = Vec::new();
        for &s in &self.culler.visible {
            let (sy, slot) = (s as usize / (w * w), s as usize % (w * w));
            if masks[slot] == 0 {
                order.push(slot);
            }
            masks[slot] |= 1 << sy;
        }

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.camera_bind_group, &[]);
        pass.set_index_buffer(self.quad_index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        self.drawn_quads = 0;
        self.drawn_sections = self.culler.visible.len();
        for &slot in &order {
            let Some(mesh) = slots[slot] else { continue };
            let Some(vb) = &mesh.vertex_buffer else { continue };
            pass.set_vertex_buffer(0, vb.slice(..));
            pass.set_vertex_buffer(1, mesh.origin_buffer.slice(..));
            let mask = masks[slot] | mesh.empty_sections();
            let mut s = 0;
            while s < SECTIONS {
                if mask & (1 << s) == 0 {
                    s += 1;
                    continue;
                }
                let first = s;
                while s < SECTIONS && mask & (1 << s) != 0 {
                    s += 1;
                }
                let (a, b) = (mesh.sections[first], mesh.sections[s]);
                if b > a {
                    pass.draw_indexed(a * 6..b * 6, 0, 0..1);
                    self.drawn_quads += b - a;
                }
            }
        }
        pass.set_pipeline(&self.entity_vertex_pipeline);
        pass.set_bind_group(0, &self.entity_vertex_bind_group, &[]);
        pass.set_vertex_buffer(0, self.entity_vertex_buffer.slice(..));
        pass.draw(0..self.entity_vertex_count, 0..1);
        pass.set_pipeline(&self.water_pipeline);
        pass.set_bind_group(0, &self.water_bind_group, &[]);
        for &slot in order.iter().rev() {
            let Some(mesh) = slots[slot] else { continue };
            let Some(wb) = &mesh.water_buffer else { continue };
            pass.set_vertex_buffer(0, wb.slice(..));
            pass.set_vertex_buffer(1, mesh.origin_buffer.slice(..));
            pass.draw_indexed(0..mesh.water_quads * 6, 0, 0..1);
        }
        if self.target.is_some() {
            pass.set_pipeline(&self.line_pipeline);
            pass.set_bind_group(0, &self.line_bind_group, &[]);
            pass.set_vertex_buffer(0, self.line_buffer.slice(..));
            pass.draw(0..48, 0..1);
        }
        pass.set_pipeline(&self.gui_pipeline);
        pass.set_bind_group(0, &self.gui_bind_group, &[]);
        pass.set_vertex_buffer(0, self.gui_buffer.slice(..));
        pass.draw(0..self.gui_part_count, 0..1);
        pass.set_bind_group(0, &self.atlas_gui_bind_group, &[]);
        pass.draw(self.gui_part_count..self.hotbar_part_count, 0..1);
        pass.set_bind_group(0, &self.font_gui_bind_group, &[]);
        pass.draw(self.hotbar_part_count..self.gui_vertex_count, 0..1);
        drop(pass);

        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }

    pub fn camera_position(&self) -> glam::Vec3 {
        self.camera.position
    }

    pub fn has_chunk(&self, cx: i32, cz: i32) -> bool {
        self.chunk_meshes.contains_key(&(cx, cz))
    }

    pub fn loaded_chunks(&self) -> Vec<(i32, i32)> {
        self.chunk_meshes.keys().copied().collect()
    }

    fn rebuild_chunk(&mut self, cx: i32, cz: i32, world: &World, blocks: &Blocks) {
        let Some(n) = world.neighbourhood(cx, cz) else { return; };
        let refs: [&Chunk; 9] = std::array::from_fn(|i| &**n[i]);
        let m = mesher::build_mesh(&refs, blocks);
        self.add_chunk(m, cx, cz);
    }
        
    fn rebuild_around(&mut self, x: i32, z: i32, world: &World, blocks: &Blocks) {
        let cx = x.div_euclid(WIDTH as i32);
        let cz = z.div_euclid(WIDTH as i32);
        self.rebuild_chunk(cx, cz, world, blocks);
        for dz in -1..=1 {
            for dx in -1..=1 {
                if dx != 0 || dz != 0 {
                    self.remesh.push((cx + dx, cz + dz));
                }
            }
        }
    }

    pub fn explode(&mut self, (cx, cy, cz): (i32, i32, i32), world: &mut World) {
        let r = 4;
        let mut chunks = std::collections::HashSet::new();
        for dx in -r..=r {
            for dy in -r..=r {
                for dz in -r..=r {
                    let jitter = (noise::hash(cx + dx, cz + dz, (cy + dy) as u32) % 100) as f32 / 100.0;
                    if ((dx * dx + dy * dy + dz * dz) as f32) > (r as f32 + jitter - 0.5).powi(2) {
                        continue;
                    }
                    let (x, y, z) = (cx + dx, cy + dy, cz + dz);
                    let id = world.get_block(x, y, z);
                    if id == block::WATER {
                        continue;
                    }
                    if id == block::TNT {
                        world.set_block(x, y, z, block::AIR);
                        chunks.insert((x.div_euclid(WIDTH as i32), z.div_euclid(WIDTH as i32)));
                        let fuse = 0.5 + (noise::hash(x, z, y as u32) % 100) as f32 / 100.0;
                        let pos = Vec3::new(x as f32 + 0.5, y as f32, z as f32 + 0.5);
                        let mut tnt = Entity::new(EntityKind::Tnt { fuse }, pos, Vec2::new(0.98, 0.98));
                        let centre = Vec3::new(cx as f32 + 0.5, cy as f32, cz as f32 + 0.5);
                        tnt.velocity = (pos - centre).normalize_or_zero() * 6.0 + Vec3::Y * 5.0;
                        self.spawn.push(tnt);
                        continue;
                    }                    world.set_block(x, y, z, block::AIR);
                    chunks.insert((x.div_euclid(WIDTH as i32), z.div_euclid(WIDTH as i32)));
                }
            }
        }
        for (chx, chz) in chunks {
            for ddz in -1..=1 {
                for ddx in -1..=1 {
                    self.remesh.push((chx + ddx, chz + ddz));
                }
            }
        }
    }
}

pub struct ChunkMesh {
    pub vertex_buffer: Option<wgpu::Buffer>,
    pub sections: [u32; SECTIONS + 1],
    pub pockets: [SectionPockets; SECTIONS],
    pub top: usize,
    pub water_buffer: Option<wgpu::Buffer>,
    pub water_quads: u32,
    pub origin_buffer: wgpu::Buffer,
}

impl ChunkMesh {
    fn empty_sections(&self) -> u32 {
        let mut mask = 0;
        for s in 0..SECTIONS {
            if self.sections[s] == self.sections[s + 1] {
                mask |= 1 << s;
            }
        }
        mask
    }
}

fn quad_indices(device: &wgpu::Device, quads: u32) -> wgpu::Buffer {
    let mut indices: Vec<u32> = Vec::with_capacity(quads as usize * 6);
    for q in 0..quads {
        let b = q * 4;
        indices.extend_from_slice(&[b, b + 1, b + 2, b + 2, b + 1, b + 3]);
    }
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None, contents: bytemuck::cast_slice(&indices), usage: wgpu::BufferUsages::INDEX,
    })
}

fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    }).create_view(&wgpu::TextureViewDescriptor::default())
}

fn camera_uniform(camera: &Camera, aspect: f32, underwater: bool, flash: &[(i32, i32, i32)], daylight: f32, sky: [f32; 3]) -> [f32; 92] {
    let radius = RENDER_DISTANCE as f32 * WIDTH as f32;
    let m = camera.matrix(aspect).to_cols_array();
    let p = camera.position;
    let mut out = [0.0f32; 92];
    out[..16].copy_from_slice(&m);
    out[16] = p.x;
    out[17] = p.y;
    out[18] = p.z;
    out[19] = daylight;
    if underwater {
        out[20] = 0.0;
        out[21] = 40.0;
    } else {
        let f = 0.5 + 0.5 * (daylight - NIGHT) / (1.0 - NIGHT);
        out[20] = radius * 0.7 * f;
        out[21] = radius * 0.9 * f;
    }
    out[22] = if underwater { 1.0 } else { 0.0 };
    let n = flash.len().min(16);
    out[23] = n as f32;
    for (i, &(x, y, z)) in flash.iter().take(16).enumerate() {
        out[24 + i * 4] = x as f32;
        out[25 + i * 4] = y as f32;
        out[26 + i * 4] = z as f32;
    }
    out[88] = sky[0];
    out[89] = sky[1];
    out[90] = sky[2];
    out
}

const EDGES: [(usize, usize); 12] = [
    (0, 1), (2, 3), (4, 5), (6, 7),
    (0, 2), (1, 3), (4, 6), (5, 7),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

fn outline_vertices(block: (i32, i32, i32), eps: f32) -> Vec<LineVertex> {
    let lo_x = block.0 as f32 - eps;
    let hi_x = block.0 as f32 + 1.0 + eps;
    let lo_y = block.1 as f32 - eps;
    let hi_y = block.1 as f32 + 1.0 + eps;
    let lo_z = block.2 as f32 - eps;
    let hi_z = block.2 as f32 + 1.0 + eps;

    let corners = [
        [lo_x, lo_y, lo_z],
        [hi_x, lo_y, lo_z],
        [lo_x, hi_y, lo_z],
        [hi_x, hi_y, lo_z],
        [lo_x, lo_y, hi_z],
        [hi_x, lo_y, hi_z],
        [lo_x, hi_y, hi_z],
        [hi_x, hi_y, hi_z],
    ];

    let mut vertices = Vec::new();
    for (a, b) in EDGES {
        vertices.push(LineVertex { position: corners[a] });
        vertices.push(LineVertex { position: corners[b] });
    }
    vertices
}

fn daylight(time: f32) -> f32 {
    let sun = (time / DAY_LENGTH * std::f32::consts::TAU).sin();
    let t = ((sun + 0.15) / 0.4).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    NIGHT + (1.0 - NIGHT) * t
}

fn sky_colour(time: f32) -> [f32; 3] {
    let sun = (time / DAY_LENGTH * std::f32::consts::TAU).sin();
    let d = (daylight(time) - NIGHT) / (1.0 - NIGHT);
    let glow = (1.0 - sun.abs() / 0.3).clamp(0.0, 1.0);
    let (day, night, dusk) = ([0.2, 0.5, 0.9], [0.01, 0.02, 0.06], [0.9, 0.45, 0.25]);
    let mut c = [0.0; 3];
    for i in 0..3 {
        let base = night[i] + (day[i] - night[i]) * d;
        c[i] = base + (dusk[i] - base) * glow * 0.6;
    }
    c
}