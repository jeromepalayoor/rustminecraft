mod input;
mod world;
mod render;
mod entity;

use glam::{Vec2, Vec3};
use render::Renderer;
use winit::event::MouseScrollDelta::LineDelta;
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId, CursorGrabMode};
use crate::entity::physics::move_and_collide;
use crate::entity::{Entity, EntityKind};
use crate::world::block::Blocks;
use crate::world::chunk::{WIDTH, RENDER_DISTANCE};
use crate::world::chunk_loader::ChunkLoader;
use crate::input::Input;
use crate::render::mesh_loader::{MeshLoader, MeshRequest};
use crate::render::textures::Atlas;
use crate::world::World;

#[derive(Default)]
struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    input: Input,
    last_frame: Option<Instant>,
    mouse_captured: bool,
    world: World,
    blocks: Blocks,
    loader: ChunkLoader,
    mesh_loader: Option<MeshLoader>,
    entities: Vec<Entity>,
    player: usize,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_title("Rust Minecraft")
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
        let window = Arc::new(event_loop.create_window(attributes).unwrap());
        set_mouse_capture(&window, false);
        let atlas = Atlas::load();
        let renderer = Renderer::new(window.clone(), &atlas);
        self.blocks = Blocks::new(&atlas);
        self.mesh_loader = Some(MeshLoader::new(self.blocks.clone()));
        self.world = World::new();
        self.renderer = Some(renderer);
        window.request_redraw();
        self.window = Some(window);
        self.entities = Vec::new();
        self.entities.push(Entity::new(
            EntityKind::Player { is_flying: false },
            Vec3 { x: 0.0, y: 140.0, z: 0.0},
            Vec2 { x: 0.6, y: 1.8 }
        ));
        self.player = 0;
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed: bool = event.state == ElementState::Pressed;
                if event.physical_key == PhysicalKey::Code(KeyCode::Escape) && pressed
                    && let Some(window) = &self.window {
                        self.mouse_captured = false;
                        self.input = Input::default();
                        set_mouse_capture(window, false);
                    }
                if (event.physical_key == PhysicalKey::Code(KeyCode::KeyP)) && pressed && self.mouse_captured && !event.repeat{
                    let player = &mut self.entities[self.player];
                    if let EntityKind::Player { is_flying} = &mut player.kind {
                        *is_flying = !*is_flying;
                    }
                }
                if let PhysicalKey::Code(key) = event.physical_key && self.mouse_captured {
                    if pressed && !event.repeat {
                        let slot = match key {
                            KeyCode::Digit1 => Some(0),
                            KeyCode::Digit2 => Some(1),
                            KeyCode::Digit3 => Some(2),
                            KeyCode::Digit4 => Some(3),
                            KeyCode::Digit5 => Some(4),
                            KeyCode::Digit6 => Some(5),
                            KeyCode::Digit7 => Some(6),
                            KeyCode::Digit8 => Some(7),
                            KeyCode::Digit9 => Some(8),
                             _ => None };
                        if slot.is_some() {
                            self.input.selected_slot = slot;
                        }
                    }
                    let flag: &mut bool = match key {
                        KeyCode::KeyW => &mut self.input.forward,
                        KeyCode::KeyS => &mut self.input.back,
                        KeyCode::KeyA => &mut self.input.left,
                        KeyCode::KeyD => &mut self.input.right,
                        KeyCode::Space => &mut self.input.up,
                        KeyCode::ShiftLeft => &mut self.input.down,
                        KeyCode::ControlLeft => &mut self.input.sprint,
                        _ => return,
                    };
                    *flag = pressed && self.mouse_captured;
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if state == ElementState::Pressed && button == MouseButton::Left && !self.mouse_captured{
                    if let Some(window) = &self.window {
                        self.mouse_captured = true;
                        set_mouse_capture(window, true);
                    }
                } else if state == ElementState::Pressed {
                    if button == MouseButton::Left {
                        self.input.left_held = true;
                    } else if button == MouseButton::Right {
                        self.input.right_held = true;
                    }
                } else if state == ElementState::Released {
                    if button == MouseButton::Left {
                        self.input.left_held = false;
                    } else if button == MouseButton::Right {
                        self.input.right_held = false;
                    }
                }
            }
            WindowEvent::MouseWheel {delta, ..} => {
                if let LineDelta(_, y) = delta && self.mouse_captured {
                    self.input.scroll = y.floor() as i32;
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    let now = Instant::now();
                    let dt: f32 = match self.last_frame {
                        Some(last) => now.duration_since(last).as_secs_f32(),
                        None => 0.0,
                    };
                    self.last_frame = Some(now);
                    renderer.update_camera(&self.input, dt, &mut self.entities[self.player], &mut self.world, &self.blocks);
                    if let Some(ml) = self.mesh_loader.as_mut() {
                        for (cx, cz) in std::mem::take(&mut renderer.remesh) {
                            if let Some(n) = self.world.neighbourhood(cx, cz) {
                                ml.request(MeshRequest { cx, cz, chunks: n.map(Arc::clone) });
                            }
                        }
                    }
                    self.entities.extend(std::mem::take(&mut renderer.spawn));
                    for (index, entity) in self.entities.iter_mut().enumerate() {
                        if index != self.player {
                            let cx = (entity.position.x / WIDTH as f32).floor() as i32;
                            let cz = (entity.position.z / WIDTH as f32).floor() as i32;
                            if self.world.get_chunk(cx, cz).is_some() {
                                move_and_collide(entity, &self.world, &self.blocks, dt);
                            }
                        }
                    }
                    let mut booms: Vec<(i32, i32, i32)> = Vec::new();
                    for entity in self.entities.iter_mut() {
                        entity.age += dt;
                        if let EntityKind::Tnt { fuse } = &mut entity.kind {
                            *fuse -= dt;
                            if entity.on_ground {
                                let keep = (1.0 - 8.0 * dt).max(0.0);
                                entity.velocity.x *= keep;
                                entity.velocity.z *= keep;
                            }
                            if *fuse <= 0.0 {
                                let p = entity.position;
                                booms.push((p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32));
                            }
                        }
                    }
                    self.entities.retain(|e| !matches!(e.kind, EntityKind::Tnt { fuse } if fuse <= 0.0));
                    for pos in booms {
                        renderer.explode(pos, &mut self.world);
                    }
                    renderer.update_entities(&self.entities, self.player, &self.blocks);
                    renderer.set_selected(&mut &self.input);
                    renderer.update_gui(&self.blocks);
                    if let Some(ml) = self.mesh_loader.as_mut() {
                        update_chunks(renderer, &mut self.world, &mut self.loader, ml)
                    };
                    self.input.mouse_dx = 0.0;
                    self.input.mouse_dy = 0.0;
                    self.input.selected_slot = None;
                    if self.input.scroll > 0 {
                        self.input.scroll -= 1;
                    } else if self.input.scroll < 0 {
                        self.input.scroll += 1;
                    }
                    renderer.draw();
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::Focused(focused)
                if !focused => {
                    if let Some(window) = &self.window {
                        set_mouse_capture(window, false);
                        self.mouse_captured = false;
                    }
                    self.input = Input::default();
                }
            _ => {}
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && self.mouse_captured {
                self.input.mouse_dx += delta.0 as f32;
                self.input.mouse_dy += delta.1 as f32;
            }
    }
}

fn set_mouse_capture(window: &Window, capture: bool) {
    let mode = if capture { CursorGrabMode::Confined } else { CursorGrabMode::None };
    let _ = window.set_cursor_grab(mode);
    window.set_cursor_visible(!capture);
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}

fn update_chunks(renderer: &mut Renderer, world: &mut World, loader: &mut ChunkLoader, mesh_loader: &mut MeshLoader) {
    let pos = renderer.camera_position();
    let ccx = (pos.x / WIDTH as f32).floor() as i32;
    let ccz = (pos.z / WIDTH as f32).floor() as i32;
    let mut missing: Vec<(i32, i32)> = Vec::new();
    for cx in ccx-RENDER_DISTANCE-2..=ccx+RENDER_DISTANCE+2 {
        for cz in ccz-RENDER_DISTANCE-2..=ccz+RENDER_DISTANCE+2 {
            if ((ccz - cz) * (ccz - cz) + (ccx - cx) * (ccx - cx)) > (RENDER_DISTANCE + 2) * (RENDER_DISTANCE + 2) {
                continue;
            }
            if world.get_chunk(cx, cz).is_none() {
                missing.push((cx, cz));
            }
        }
    }
    missing.sort_by_key(|&(cx, cz)| (cx - ccx).pow(2) + (cz - ccz).pow(2));
    for (cx, cz) in missing {
        if loader.pending_count() >= 48 {
            break
        }
        loader.request(cx, cz);
    }
    while let Some(chunk) = loader.poll() {
        let cx: i32 = chunk.cx;
        let cz: i32 = chunk.cz;
        world.add_chunk(chunk, cx, cz);
    }

    let mut missing: Vec<(i32, i32)> = Vec::new();
    for cx in ccx-RENDER_DISTANCE..=ccx+RENDER_DISTANCE {
        for cz in ccz-RENDER_DISTANCE..=ccz+RENDER_DISTANCE {
            if ((ccz - cz) * (ccz - cz) + (ccx - cx) * (ccx - cx)) > RENDER_DISTANCE * RENDER_DISTANCE {
                continue;
            }
            if !renderer.has_chunk(cx, cz)
                && world.get_chunk(cx, cz).is_some() {
                    missing.push((cx, cz));
                }
        }
    }
    missing.sort_by_key(|&(cx, cz)| (cx - ccx).pow(2) + (cz - ccz).pow(2));
    for (cx, cz) in missing {
        if mesh_loader.pending_count() >= 48 { break; }
                if let Some(n) = world.neighbourhood(cx, cz) {
            mesh_loader.request(MeshRequest { cx, cz, chunks: n.map(Arc::clone) });
        }
    }

    let budget = Instant::now();
    while budget.elapsed().as_micros() < 1500 {
        let Some(r) = mesh_loader.poll() else { break; };
        if world.get_chunk(r.cx, r.cz).is_some() {
            renderer.add_chunk(r.data, r.cx, r.cz);
        }
    }
    
    let loaded: Vec<(i32, i32)> = renderer.loaded_chunks();
    for (cx, cz) in loaded {
        if ((cx - ccx).abs() > RENDER_DISTANCE + 1) || ((cz - ccz).abs() > RENDER_DISTANCE + 1 ) {
            renderer.remove_chunk(cx, cz);
        }
    }
    let loaded = world.chunks.keys();
    let mut remove: Vec<(i32, i32)> = Vec::new();
    for (cx, cz) in loaded {
        if ((cx - ccx).abs() > RENDER_DISTANCE + 3) || ((cz - ccz).abs() > RENDER_DISTANCE + 3) {
            remove.push((*cx, *cz));
        }
    }
    for (cx, cz) in remove {
        world.remove_chunk(cx, cz);
    }
}