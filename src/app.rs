use std::sync::Arc;

use glam::vec3;
use tracing::debug;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

use crate::{camera::CameraUniform, resolution::ResolutionUniform, wgpu_ctx::WgpuCtx};

pub struct App<'window> {
    window: Option<Arc<Window>>,
    wgpu_ctx: Option<WgpuCtx<'window>>,

    camera: CameraUniform,
    last_mouse_pos: Option<(f32, f32)>,
    mouse_sensitivity: f32,
    move_speed: f32,

    yaw: f32,
    pitch: f32,
}

impl<'window> Default for App<'window> {
    fn default() -> Self {
        Self {
            window: Default::default(),
            wgpu_ctx: Default::default(),
            camera: CameraUniform::new(vec3(0.0, 0.0, 0.0), 90.0),
            last_mouse_pos: None,
            mouse_sensitivity: 0.1,
            move_speed: 0.2,
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

impl<'window> ApplicationHandler for App<'window> {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_none() {
            let attributes = Window::default_attributes().with_title("Fractals 3D");
            let window = Arc::new(event_loop.create_window(attributes).unwrap());
            self.window = Some(window.clone());
            self.wgpu_ctx = Some(WgpuCtx::new(window.clone()).unwrap());
            window.request_redraw();
        }
        debug!("App resumed");
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        debug!("Window event: {:?}", event);
        match event {
            WindowEvent::Resized(new_size) => {
                if let (Some(wgpu_ctx), Some(window)) =
                    (self.wgpu_ctx.as_mut(), self.window.as_ref())
                {
                    wgpu_ctx.resize(new_size.into());
                    let resolution = ResolutionUniform::new(new_size.width as f32, new_size.height as f32);
                    wgpu_ctx.queue.write_buffer(
                        &wgpu_ctx.resolution_buffer,
                        0,
                        bytemuck::cast_slice(&[resolution]),
                    );
                    window.request_redraw();
                }
            }
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Destroyed => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Some(wgpu_ctx) = self.wgpu_ctx.as_mut() {
                    wgpu_ctx.queue.write_buffer(
                        &wgpu_ctx.camera_buffer,
                        0,
                        bytemuck::cast_slice(&[self.camera]),
                    );

                    wgpu_ctx.draw().unwrap();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => self.move_speed += y * 0.1 * self.move_speed,
                    _ => (),
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(keycode) = event.physical_key {
                    match (keycode, event.state) {
                        (KeyCode::KeyW, ElementState::Pressed) => {
                            self.camera.move_forward(self.move_speed);
                        }
                        (KeyCode::KeyS, ElementState::Pressed) => {
                            self.camera.move_forward(-self.move_speed);
                        }
                        (KeyCode::KeyA, ElementState::Pressed) => {
                            self.camera.move_right(-self.move_speed);
                        }
                        (KeyCode::KeyD, ElementState::Pressed) => {
                            self.camera.move_right(self.move_speed);
                        }
                        (KeyCode::Space, ElementState::Pressed) => {
                            self.camera.position.y -= self.move_speed;
                        }
                        (KeyCode::ShiftLeft, ElementState::Pressed) => {
                            self.camera.position.y += self.move_speed;
                        }
                        _ => {}
                    }

                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = (position.x as f32, position.y as f32);
                if let Some((last_x, last_y)) = self.last_mouse_pos {
                    let dx = x - last_x;
                    let dy = y - last_y;

                    self.yaw += dx * self.mouse_sensitivity * 0.1;
                    self.pitch += dy * self.mouse_sensitivity * 0.1;

                    let max_pitch = std::f32::consts::FRAC_PI_2 - 0.01;
                    self.pitch = self.pitch.clamp(-max_pitch, max_pitch);

                    self.camera.set_direction_from_angles(self.yaw, self.pitch);


                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
                self.last_mouse_pos = Some((x, y));
            }
            _ => (),
        }
    }
}
