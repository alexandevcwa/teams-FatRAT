use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowAttributes, WindowId, WindowLevel};

use crate::application::{RatTelemetry, SharedTelemetry};
use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::{OverlayCommand, OverlayController};
use crate::domain::rat::{RatEntity, ScreenBounds};
use crate::infrastructure::overlay::{OverlayPair, OverlayRunner};
use crate::presentation::sprites::fat_rat_sheet::blit_rat_onto_canvas;
use crate::presentation::sprites::{render_scaled_rat, sprite_dimensions};

const FRAME_DURATION: Duration = Duration::from_millis(33); // ~30 FPS

pub struct WinitOverlayController {
    proxy: Mutex<EventLoopProxy<OverlayCommand>>,
    label: &'static str,
}

impl OverlayController for WinitOverlayController {
    fn backend_name(&self) -> &str {
        self.label
    }

    fn dispatch(&self, cmd: OverlayCommand) -> DomainResult<()> {
        let guard = self
            .proxy
            .lock()
            .map_err(|_| DomainError::ActuatorFailure {
                backend: self.label.to_string(),
                message: "EventLoopProxy mutex poisoned".to_string(),
            })?;
        guard
            .send_event(cmd)
            .map_err(|_| DomainError::ActuatorFailure {
                backend: self.label.to_string(),
                message: "Overlay event loop already closed".to_string(),
            })
    }
}

pub struct WinitOverlayRunner {
    event_loop: EventLoop<OverlayCommand>,
    app: WinitPetApp,
}

impl OverlayRunner for WinitOverlayRunner {
    fn run_main_loop(mut self: Box<Self>) -> DomainResult<()> {
        self.event_loop
            .run_app(&mut self.app)
            .map_err(|err| DomainError::ActuatorFailure {
                backend: "WinitOverlay".to_string(),
                message: err.to_string(),
            })
    }
}

/// Attempts to create a cross-platform `winit` + `softbuffer` desktop pet overlay.
/// Supports Windows 10/11, Linux X11, and Wayland fallback.
pub fn try_create_winit_overlay(
    initial_scale: u32,
    initial_speed: f32,
    telemetry: Arc<SharedTelemetry>,
) -> Result<OverlayPair, String> {
    let event_loop = EventLoop::<OverlayCommand>::with_user_event()
        .build()
        .map_err(|e| e.to_string())?;
    let proxy = event_loop.create_proxy();

    #[cfg(target_os = "windows")]
    let (label, fullscreen_canvas_mode) = ("Win32 Transparent Pet", false);

    #[cfg(target_os = "linux")]
    let (label, fullscreen_canvas_mode) = {
        let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        if is_wayland {
            ("Wayland Winit Canvas", true)
        } else {
            ("X11 Override-Redirect Pet", false)
        }
    };

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let (label, fullscreen_canvas_mode) = ("Winit Desktop Pet", false);

    let (sw, sh) = sprite_dimensions(initial_scale);
    let default_bounds = ScreenBounds::new(1920, 1080);
    let rat = RatEntity::new(default_bounds, sw, sh, initial_speed);

    let controller: Arc<dyn OverlayController> = Arc::new(WinitOverlayController {
        proxy: Mutex::new(proxy),
        label,
    });

    let app = WinitPetApp {
        visible: false,
        fullscreen_canvas_mode,
        scale: initial_scale,
        rat,
        last_tick: Instant::now(),
        prev_draw_pos: None,
        telemetry,
        window_state: None,
    };

    let runner = Box::new(WinitOverlayRunner { event_loop, app });
    Ok((controller, runner))
}

struct ActiveWindowState {
    window: Arc<Window>,
    _context: Context<Arc<Window>>,
    surface: Surface<Arc<Window>, Arc<Window>>,
    canvas_size: (u32, u32),
}

struct WinitPetApp {
    visible: bool,
    fullscreen_canvas_mode: bool,
    scale: u32,
    rat: RatEntity,
    last_tick: Instant,
    prev_draw_pos: Option<(i32, i32, u32, u32)>,
    telemetry: Arc<SharedTelemetry>,
    window_state: Option<ActiveWindowState>,
}

impl WinitPetApp {
    fn detect_monitor_bounds(event_loop: &ActiveEventLoop) -> ScreenBounds {
        let mon = event_loop
            .primary_monitor()
            .or_else(|| event_loop.available_monitors().next());
        if let Some(m) = mon {
            let size = m.size();
            if size.width >= 320 && size.height >= 240 {
                return ScreenBounds::new(size.width, size.height);
            }
        }
        ScreenBounds::new(1920, 1080)
    }

    fn ensure_window(&mut self, event_loop: &ActiveEventLoop) {
        if self.window_state.is_some() {
            return;
        }

        let bounds = Self::detect_monitor_bounds(event_loop);
        let (sw, sh) = sprite_dimensions(self.scale);
        self.rat.set_bounds(bounds);
        self.rat.set_sprite_dimensions(sw, sh);

        let (win_w, win_h) = if self.fullscreen_canvas_mode {
            (bounds.width, bounds.height)
        } else {
            (sw, sh)
        };

        let mut attrs = WindowAttributes::default()
            .with_title("Teams-FatRAT Overlay")
            .with_transparent(true)
            .with_decorations(false)
            .with_resizable(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_inner_size(PhysicalSize::new(win_w, win_h));

        if !self.fullscreen_canvas_mode {
            let (rx, ry) = self.rat.position_i32();
            attrs = attrs.with_position(PhysicalPosition::new(rx, ry));
        } else {
            attrs = attrs.with_maximized(true);
        }

        #[cfg(target_os = "windows")]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs = attrs.with_skip_taskbar(true);
        }

        #[cfg(target_os = "linux")]
        {
            if !self.fullscreen_canvas_mode {
                use winit::platform::x11::WindowAttributesExtX11;
                attrs = attrs.with_override_redirect(true);
            }
        }

        let Ok(raw_win) = event_loop.create_window(attrs) else {
            return;
        };
        // Make the entire overlay 100% click-through so mouse/keyboard events pass to apps beneath.
        let _ = raw_win.set_cursor_hittest(false);

        let window = Arc::new(raw_win);
        let Ok(context) = Context::new(Arc::clone(&window)) else {
            return;
        };
        let Ok(mut surface) = Surface::new(&context, Arc::clone(&window)) else {
            return;
        };

        if let (Some(nz_w), Some(nz_h)) = (NonZeroU32::new(win_w), NonZeroU32::new(win_h)) {
            let _ = surface.resize(nz_w, nz_h);
        }

        self.prev_draw_pos = None;
        self.last_tick = Instant::now();
        self.window_state = Some(ActiveWindowState {
            window,
            _context: context,
            surface,
            canvas_size: (win_w, win_h),
        });
    }

    fn step_and_render(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;

        self.rat.tick(dt);
        let pos = self.rat.position_i32();
        self.telemetry.update_rat(RatTelemetry {
            position: pos,
            velocity: self.rat.velocity(),
            activity: self.rat.activity(),
        });

        let Some(ws) = self.window_state.as_mut() else {
            return;
        };

        if self.fullscreen_canvas_mode {
            let (cw, ch) = ws.canvas_size;
            let Ok(mut buf) = ws.surface.buffer_mut() else {
                return;
            };
            if buf.len() < (cw * ch) as usize {
                return;
            }

            // Dirty-rectangle clear of previous frame's rat bounding box
            if let Some((px, py, pw, ph)) = self.prev_draw_pos {
                clear_rect(&mut buf, cw, ch, px, py, pw, ph);
            } else {
                buf.fill(0);
            }

            let (sw, sh) = sprite_dimensions(self.scale);
            blit_rat_onto_canvas(
                &mut buf,
                cw,
                ch,
                pos.0,
                pos.1,
                self.scale,
                self.rat.facing(),
                self.rat.activity(),
                self.rat.frame_index(),
            );
            self.prev_draw_pos = Some((pos.0, pos.1, sw, sh));
            let _ = buf.present();
        } else {
            let (sw, sh, sprite_buf) = render_scaled_rat(
                self.scale,
                self.rat.facing(),
                self.rat.activity(),
                self.rat.frame_index(),
            );
            if ws.canvas_size != (sw, sh) {
                let _ = ws.window.request_inner_size(PhysicalSize::new(sw, sh));
                if let (Some(nz_w), Some(nz_h)) = (NonZeroU32::new(sw), NonZeroU32::new(sh)) {
                    let _ = ws.surface.resize(nz_w, nz_h);
                }
                ws.canvas_size = (sw, sh);
            }
            ws.window
                .set_outer_position(PhysicalPosition::new(pos.0, pos.1));

            if let Ok(mut buf) = ws.surface.buffer_mut() {
                let copy_len = buf.len().min(sprite_buf.len());
                buf[..copy_len].copy_from_slice(&sprite_buf[..copy_len]);
                let _ = buf.present();
            }
        }
    }
}

fn clear_rect(canvas: &mut [u32], cw: u32, ch: u32, x: i32, y: i32, w: u32, h: u32) {
    let x0 = x.max(0) as u32;
    let y0 = y.max(0) as u32;
    let x1 = ((x + w as i32).max(0) as u32).min(cw);
    let y1 = ((y + h as i32).max(0) as u32).min(ch);
    for row in y0..y1 {
        let start = (row * cw + x0) as usize;
        let end = (row * cw + x1) as usize;
        canvas[start..end].fill(0);
    }
}

impl ApplicationHandler<OverlayCommand> for WinitPetApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.visible {
            self.ensure_window(event_loop);
            event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + FRAME_DURATION));
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: OverlayCommand) {
        match event {
            OverlayCommand::Show => {
                self.visible = true;
                self.ensure_window(event_loop);
                self.step_and_render();
                event_loop
                    .set_control_flow(ControlFlow::WaitUntil(Instant::now() + FRAME_DURATION));
            }
            OverlayCommand::Hide => {
                self.visible = false;
                self.window_state = None;
                self.prev_draw_pos = None;
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            OverlayCommand::SyncConfig { scale, speed } => {
                self.scale = scale;
                let (sw, sh) = sprite_dimensions(scale);
                self.rat.set_sprite_dimensions(sw, sh);
                self.rat.set_speed(speed);
            }
            OverlayCommand::Shutdown => {
                self.window_state = None;
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::Resized(new_size) => {
                if self.fullscreen_canvas_mode && new_size.width > 0 && new_size.height > 0 {
                    if let Some(ws) = self.window_state.as_mut() {
                        ws.canvas_size = (new_size.width, new_size.height);
                        if let (Some(w), Some(h)) = (
                            NonZeroU32::new(new_size.width),
                            NonZeroU32::new(new_size.height),
                        ) {
                            let _ = ws.surface.resize(w, h);
                        }
                        self.prev_draw_pos = None;
                    }
                    self.rat
                        .set_bounds(ScreenBounds::new(new_size.width, new_size.height));
                }
            }
            WindowEvent::RedrawRequested if self.visible => {
                self.step_and_render();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.visible {
            if self.last_tick.elapsed() >= FRAME_DURATION {
                self.step_and_render();
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + FRAME_DURATION));
        } else {
            event_loop.set_control_flow(ControlFlow::Wait);
        }
    }
}
