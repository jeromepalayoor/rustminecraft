pub mod camera;
pub mod gui;
pub mod mesher;
pub mod mesh_loader;
pub mod textures;
pub mod vertex;

use std::{collections::HashMap, sync::Arc};
use glam::{Vec3, Vec4};
use winit::window::Window;
use wgpu::{PresentMode, util::DeviceExt};
use crate::{input::Input, player::{Player, check_collide}, render::{camera::{Camera, box_visible, frustum_planes, raycast}, gui::{GuiVertex, SCALE, iso_cube, px_to_uv, sprite, text}, textures::{Atlas, mipmaps}, vertex::Vertex}, world::{World, block::{self, Blocks}, chunk::{Chunk, RENDER_DISTANCE, WIDTH}}};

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
    underground: bool,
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
        let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attributes,
        };
        let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(vertex_layout.clone())],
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
                buffers: &[Some(vertex_layout.clone())],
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
                buffers: &[Some(vertex_layout.clone())],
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
        let uniform = camera_uniform(&camera, (config.width as f32) / (config.height as f32), false);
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
            size: (48 * size_of::<Vertex>()) as u64,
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
        Self { surface, device, queue, config, pipeline, camera_buffer, 
            camera_bind_group, depth_view, camera, chunk_meshes,
            target: None, line_pipeline, line_bind_group, line_buffer,
            cooldown: 0.0, gui_pipeline, gui_buffer, gui_vertex_count: 0,
            gui_bind_group, selected: 0, atlas_gui_bind_group, gui_part_count: 0, 
            hotbar_part_count: 0, font_gui_bind_group, frames: 0, fps_timer: 0.0,
            fps: 0.0, frustum, water_pipeline, water_bind_group, underwater: false, underground: false}
    }

    pub fn add_chunk(&mut self, m: &mesher::MeshData, cx: i32, cz: i32, edited: bool) {
        let edited = edited || self.chunk_meshes.get(&(cx, cz)).is_some_and(|c| c.edited);
        let vb = |data: &[Vertex]| self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None, contents: bytemuck::cast_slice(data), usage: wgpu::BufferUsages::VERTEX,
        });
        let ib = |data: &[u32]| self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None, contents: bytemuck::cast_slice(data), usage: wgpu::BufferUsages::INDEX,
        });
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);
        for v in m.vertices.iter().chain(&m.water_v).chain(&m.deep_v) {
            min = min.min(Vec3::from(v.position));
            max = max.max(Vec3::from(v.position));
        }
        let chunk_mesh = ChunkMesh {
            vertex_buffer: vb(&m.vertices),
            index_buffer: ib(&m.indices),
            index_count: m.indices.len() as u32,
            min, max,
            water_vertex_buffer: vb(&m.water_v),
            water_index_buffer: ib(&m.water_i),
            water_index_count: m.water_i.len() as u32,
            deep_vertex_buffer: vb(&m.deep_v),
            deep_index_buffer: ib(&m.deep_i),
            deep_index_count: m.deep_i.len() as u32,
            edited: edited,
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

    pub fn update_camera(&mut self, input: &mut &Input, dt: f32, player: &mut Player, world: &mut World, blocks: &Blocks) {
        player.update(input, self.camera.yaw, dt, world, blocks);
        self.camera.update(input, player.position);
        self.target = raycast(self.camera.position, self.camera.forward(), world, blocks);
        self.cooldown = (self.cooldown - dt).max(0.0);
        if let Some((hit, prev)) = self.target {
            if input.left_held && self.cooldown <= 0.0{
                let (x, y, z) = hit;
                world.set_block(x, y, z, block::AIR);
                self.rebuild_around(x, z, world, blocks);
                self.cooldown = 0.25;
            } else if input.right_held && self.cooldown <= 0.0 {
                let (x, y, z) = prev;
                let old = world.get_block(x, y, z);
                world.set_block(x, y, z, block::HOTBAR[self.selected]);
                if !check_collide(player.position, world, blocks) {
                    self.rebuild_around(x, z, world, blocks);
                    self.cooldown = 0.25;
                } else {
                    world.set_block(x, y, z, old);
                }
            }
        }

        let p = self.camera.position;
        self.underwater = world.get_block(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32) == block::WATER;

        let (bx, bz) = (p.x.floor() as i32, p.z.floor() as i32);
        let w = WIDTH as i32;
        self.underground = world
            .get_chunk(bx.div_euclid(w), bz.div_euclid(w))
            .is_some_and(|c| p.y < c.safe[bx.rem_euclid(w) as usize][bz.rem_euclid(w) as usize] as f32);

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
        
        let uniform = camera_uniform(&self.camera, (self.config.width as f32) / (self.config.height as f32), self.underwater);
        self.queue.write_buffer(&self.camera_buffer, 0, bytemuck::cast_slice(&uniform));
        self.frustum = frustum_planes(self.camera.matrix((self.config.width as f32) / (self.config.height as f32)));
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            let uniform = camera_uniform(&self.camera, (width as f32) / (height as f32), self.underwater);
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
        let clear = if self.underwater {
            wgpu::Color { r: 0.1, g: 0.25, b: 0.6, a: 1.0 }
        } else {
            wgpu::Color { r: 0.2, g: 0.5, b: 0.9, a: 1.0 }
        };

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
        for chunk_mesh in self.chunk_meshes.values() {
            if !box_visible(&self.frustum, chunk_mesh.min, chunk_mesh.max) {
                continue;
            }
            pass.set_index_buffer(chunk_mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            pass.set_vertex_buffer(0, chunk_mesh.vertex_buffer.slice(..));
            pass.draw_indexed(0..chunk_mesh.index_count, 0, 0..1);

            if (self.underground || chunk_mesh.edited) && chunk_mesh.deep_index_count != 0 {
                pass.set_index_buffer(chunk_mesh.deep_index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_vertex_buffer(0, chunk_mesh.deep_vertex_buffer.slice(..));
                pass.draw_indexed(0..chunk_mesh.deep_index_count, 0, 0..1);
            }
        }
        pass.set_pipeline(&self.water_pipeline);
        pass.set_bind_group(0, &self.water_bind_group, &[]);
        for chunk_mesh in self.chunk_meshes.values() {
            if !box_visible(&self.frustum, chunk_mesh.min, chunk_mesh.max) {
                continue;
            }
            if chunk_mesh.water_index_count != 0 {
                pass.set_index_buffer(chunk_mesh.water_index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_vertex_buffer(0, chunk_mesh.water_vertex_buffer.slice(..));
                pass.draw_indexed(0..chunk_mesh.water_index_count, 0, 0..1);
            }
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
        self.add_chunk(&m, cx, cz, true);
    }
        
    fn rebuild_around(&mut self, x: i32, z: i32, world: &World, blocks: &Blocks) {
        let cx = x.div_euclid(WIDTH as i32);
        let cz = z.div_euclid(WIDTH as i32);
        let lx = x.rem_euclid(WIDTH as i32);
        let lz = z.rem_euclid(WIDTH as i32);
        self.rebuild_chunk(cx, cz, world, blocks);
        if lx == 0 {
            self.rebuild_chunk(cx - 1, cz, world, blocks);
        }
        if lx == WIDTH as i32 - 1 {
            self.rebuild_chunk(cx + 1, cz, world, blocks);
        }
        if lz == 0 {
            self.rebuild_chunk(cx, cz - 1, world, blocks);
        }
        if lz == WIDTH as i32 - 1 {
            self.rebuild_chunk(cx, cz + 1, world, blocks);
        }
        let w = WIDTH as i32;
        let ex = if lx == 0 { -1 } else if lx == w - 1 { 1 } else { 0 };
        let ez = if lz == 0 { -1 } else if lz == w - 1 { 1 } else { 0 };
        if ex != 0 && ez != 0 {
            self.rebuild_chunk(cx + ex, cz + ez, world, blocks);
        }
    }
}

pub struct ChunkMesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
    pub min: Vec3,
    pub max: Vec3,
    pub water_vertex_buffer: wgpu::Buffer,
    pub water_index_buffer: wgpu::Buffer,
    pub water_index_count: u32,
    pub deep_vertex_buffer: wgpu::Buffer,
    pub deep_index_buffer: wgpu::Buffer,
    pub deep_index_count: u32,
    pub edited: bool,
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

fn camera_uniform(camera: &Camera, aspect: f32, underwater: bool) -> [f32; 24] {
    let radius = RENDER_DISTANCE as f32 * WIDTH as f32;
    let m = camera.matrix(aspect).to_cols_array();
    let p = camera.position;
    let mut out = [0.0f32; 24];
    out[..16].copy_from_slice(&m);
    out[16] = p.x;
    out[17] = p.y;
    out[18] = p.z;
    if underwater {
        out[20] = 0.0;
        out[21] = 40.0;
    } else {
        out[20] = radius * 0.7;
        out[21] = radius * 0.9;
    }
    out[22] = if underwater { 1.0 } else { 0.0 };
    out
}

const EDGES: [(usize, usize); 12] = [
    (0, 1), (2, 3), (4, 5), (6, 7),
    (0, 2), (1, 3), (4, 6), (5, 7),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

fn outline_vertices(block: (i32, i32, i32), eps: f32) -> Vec<Vertex> {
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
        vertices.push(Vertex { position: corners[a], colour: [0.0; 3], uv: [0.0; 2] });
        vertices.push(Vertex { position: corners[b], colour: [0.0; 3], uv: [0.0; 2] });
    }
    vertices
}