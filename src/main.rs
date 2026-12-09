mod renderer;
mod camera;
mod input;
mod block;
mod chunk;
mod vertex;
mod mesher;
mod world;
mod noise;

use renderer::Renderer;
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId, CursorGrabMode};
use crate::block::Blocks;
use crate::chunk::Chunk;
use crate::input::Input;
use crate::world::World;

#[derive(Default)]
struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    input: Input,
    last_frame: Option<Instant>,
    captured: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_title("Rust Minecraft")
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
        let window = Arc::new(event_loop.create_window(attributes).unwrap());
        set_mouse_capture(&window, false);
        let mut renderer = Renderer::new(window.clone());
        let blocks: Blocks = Blocks::new();
        let mut world: World = World::new();
        for cx in -20..20 {
            for cz in -20..20 {
                let chunk: Chunk = Chunk::new(cx, cz);
                world.add_chunk(chunk, cx, cz);
            }
        }
        for cx in -20..20 {
            for cz in -20..20 {
                let chunk = world.get_chunk(cx, cz);
                match chunk {
                    Some(chunk) => {
                        let (vertices, indices) =  mesher::build_mesh(&chunk, &world, &blocks);
                        renderer.add_chunk(&vertices, &indices);
                    }
                    None => {}
                }
            }
        }
        self.renderer = Some(renderer);
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } => {
                if event.physical_key == PhysicalKey::Code(KeyCode::Escape) && event.state == ElementState::Pressed {
                    if let Some(window) = &self.window {
                        self.captured = false;
                        self.input = Input::default();
                        set_mouse_capture(window, false);
                    }
                }
                let pressed: bool = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(key) = event.physical_key {
                    let flag: &mut bool = match key {
                        KeyCode::KeyW => &mut self.input.forward,
                        KeyCode::KeyS => &mut self.input.back,
                        KeyCode::KeyA => &mut self.input.left,
                        KeyCode::KeyD => &mut self.input.right,
                        KeyCode::Space => &mut self.input.up,
                        KeyCode::ShiftLeft => &mut self.input.down,
                        _ => return,
                    };
                    *flag = pressed && self.captured;
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if state == ElementState::Pressed && button == MouseButton::Left && !self.captured{
                    if let Some(window) = &self.window {
                        self.captured = true;
                        set_mouse_capture(window, true);
                    }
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
                    renderer.update_camera(&self.input, dt);
                    self.input.mouse_dx = 0.0;
                    self.input.mouse_dy = 0.0;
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
                        self.captured = false;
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
                if self.captured {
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