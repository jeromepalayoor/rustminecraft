mod renderer;
mod camera;
mod input;
mod block;
mod chunk;
mod vertex;
mod mesher;
mod world;
mod noise;
mod textures;
mod player;
mod biome;
mod terrain;
mod gui;
mod tree;
mod chunk_loader;
mod mesh_loader;

use renderer::Renderer;
use winit::event::MouseScrollDelta::LineDelta;
use std::sync::Arc;
use std::time::{Instant};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId, CursorGrabMode};
use crate::block::Blocks;
use crate::chunk::{WIDTH, RENDER_DISTANCE};
use crate::chunk_loader::ChunkLoader;
use crate::input::Input;
use crate::mesh_loader::{MeshLoader, MeshRequest};
use crate::player::Player;
use crate::textures::Atlas;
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
    player: Player,
    loader: ChunkLoader,
    mesh_loader: Option<MeshLoader>,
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
        self.player = Player::new();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed: bool = event.state == ElementState::Pressed;
                if event.physical_key == PhysicalKey::Code(KeyCode::Escape) && pressed {
                    if let Some(window) = &self.window {
                        self.mouse_captured = false;
                        self.input = Input::default();
                        set_mouse_capture(window, false);
                    }
                }
                if (event.physical_key == PhysicalKey::Code(KeyCode::KeyP)) && pressed && self.mouse_captured && !event.repeat{
                    self.player.is_flying = !self.player.is_flying;
                }
                if let PhysicalKey::Code(key) = event.physical_key {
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
                match delta {
                    LineDelta(_, y) => {
                        self.input.scroll = y.floor() as i32;
                    }
                    _ => {}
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
                    renderer.update_camera(&mut &self.input, dt, &mut self.player, &mut self.world, &self.blocks);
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
            WindowEvent::Focused(focused) => {
                if !focused {
                    if let Some(window) = &self.window {
                        set_mouse_capture(window, false);
                        self.mouse_captured = false;
                    }
                    self.input = Input::default();
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        match event {
            DeviceEvent::MouseMotion { delta } => {
                if self.mouse_captured {
                    self.input.mouse_dx += delta.0 as f32;
                    self.input.mouse_dy += delta.1 as f32;
                }
            }
            _ => {}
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
    for cx in ccx-RENDER_DISTANCE-1..=ccx+RENDER_DISTANCE+1 {
        for cz in ccz-RENDER_DISTANCE-1..=ccz+RENDER_DISTANCE+1 {
            if ((ccz - cz) * (ccz - cz) + (ccx - cx) * (ccx - cx)) > (RENDER_DISTANCE + 1) * (RENDER_DISTANCE + 1) {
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
            if !renderer.has_chunk(cx, cz) {
                if world.get_chunk(cx, cz).is_some() {
                    missing.push((cx, cz));
                }
            }
        }
    }
    missing.sort_by_key(|&(cx, cz)| (cx - ccx).pow(2) + (cz - ccz).pow(2));
    for (cx, cz) in missing {
        if mesh_loader.pending_count() >= 16 { break; }
        if let (Some(c), Some(px), Some(nx), Some(pz), Some(nz)) = (
            world.get_chunk(cx, cz), world.get_chunk(cx + 1, cz), world.get_chunk(cx - 1, cz),
            world.get_chunk(cx, cz + 1), world.get_chunk(cx, cz - 1)) {
            mesh_loader.request(MeshRequest {
                cx, cz,
                chunk: c.clone(), pos_x: px.clone(), neg_x: nx.clone(),
                pos_z: pz.clone(), neg_z: nz.clone(),
            });
        }
    }

    let mut uploaded = 0;
    while uploaded < 4 {
        let Some(r) = mesh_loader.poll() else { break; };
        if world.get_chunk(r.cx, r.cz).is_some() {
            renderer.add_chunk(&r.vertices, &r.indices, r.cx, r.cz, &r.water_v, &r.water_i);
        }
        uploaded += 1;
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
        if ((cx - ccx).abs() > RENDER_DISTANCE + 2) || ((cz - ccz).abs() > RENDER_DISTANCE + 2) {
            remove.push((*cx, *cz));
        }
    }
    for (cx, cz) in remove {
        world.remove_chunk(cx, cz);
    }
}