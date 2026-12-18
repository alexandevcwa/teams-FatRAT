use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, Region};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::slot::SlotPool;
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{
    delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_shm,
    registry_handlers,
};
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{wl_output, wl_shm, wl_surface};
use wayland_client::{Connection, EventQueue, QueueHandle};

use crate::application::{RatTelemetry, SharedTelemetry};
use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::{OverlayCommand, OverlayController};
use crate::domain::rat::{RatEntity, ScreenBounds};
use crate::infrastructure::overlay::{OverlayPair, OverlayRunner};
use crate::presentation::sprites::{render_scaled_rat, sprite_dimensions};

const FRAME_DURATION: Duration = Duration::from_millis(33);

pub struct WaylandLayerController {
    tx: Mutex<Sender<OverlayCommand>>,
}

impl OverlayController for WaylandLayerController {
    fn backend_name(&self) -> &str {
        "Wayland wlr-layer-shell"
    }

    fn dispatch(&self, cmd: OverlayCommand) -> DomainResult<()> {
        let guard = self.tx.lock().map_err(|_| DomainError::ActuatorFailure {
            backend: "Wayland wlr-layer-shell".to_string(),
            message: "channel mutex poisoned".to_string(),
        })?;
        guard.send(cmd).map_err(|_| DomainError::ActuatorFailure {
            backend: "Wayland wlr-layer-shell".to_string(),
            message: "Wayland overlay loop exited".to_string(),
        })
    }
}

/// Probes whether the current session is Wayland AND supports `zwlr_layer_shell_v1`
/// (natively supported on KDE Plasma Wayland, Sway, Hyprland, Wayfire, Cosmic).
pub fn try_create_wayland_layer_overlay(
    initial_scale: u32,
    initial_speed: f32,
    telemetry: Arc<SharedTelemetry>,
) -> Result<OverlayPair, String> {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return Err("WAYLAND_DISPLAY not set".to_string());
    }

    let conn = Connection::connect_to_env().map_err(|e| e.to_string())?;
    let (globals, event_queue) = registry_queue_init(&conn).map_err(|e| e.to_string())?;
    let qh = event_queue.handle();

    let compositor = CompositorState::bind(&globals, &qh).map_err(|e| e.to_string())?;
    let layer_shell = LayerShell::bind(&globals, &qh).map_err(|e| e.to_string())?;
    let shm = Shm::bind(&globals, &qh).map_err(|e| e.to_string())?;

    let (sw, sh) = sprite_dimensions(initial_scale);
    let rat = RatEntity::new(ScreenBounds::new(1920, 1080), sw, sh, initial_speed);

    let state = LayerPetState {
        registry_state: RegistryState::new(&globals),
        output_state: OutputState::new(&globals, &qh),
        compositor,
        layer_shell,
        shm,
        pool: None,
        layer_surface: None,
        configured: false,
        width: 1920,
        height: 1080,
        scale: initial_scale,
        rat,
        prev_rect: None,
        telemetry,
    };

    let (tx, rx) = mpsc::channel();
    let controller: Arc<dyn OverlayController> =
        Arc::new(WaylandLayerController { tx: Mutex::new(tx) });
    let runner = Box::new(WaylandLayerRunner {
        conn,
        event_queue,
        state,
        rx,
    });

    Ok((controller, runner))
}

struct WaylandLayerRunner {
    conn: Connection,
    event_queue: EventQueue<LayerPetState>,
    state: LayerPetState,
    rx: Receiver<OverlayCommand>,
}

impl OverlayRunner for WaylandLayerRunner {
    fn run_main_loop(mut self: Box<Self>) -> DomainResult<()> {
        let qh = self.event_queue.handle();
        let mut visible = false;
        let mut last_tick = Instant::now();

        // Perform initial roundtrip to receive wl_output geometry
        let _ = self.event_queue.roundtrip(&mut self.state);

        loop {
            // Pump pending Wayland protocol events without blocking indefinitely
            let _ = self.conn.flush();
            if let Some(read_guard) = self.event_queue.prepare_read() {
                let _ = read_guard.read();
            }
            let _ = self.event_queue.dispatch_pending(&mut self.state);

            let timeout = if visible {
                FRAME_DURATION
            } else {
                Duration::from_millis(120)
            };

            match self.rx.recv_timeout(timeout) {
                Ok(cmd) => {
                    let mut should_quit = false;
                    self.handle_cmd(cmd, &qh, &mut visible, &mut last_tick, &mut should_quit);
                    while let Ok(queued) = self.rx.try_recv() {
                        self.handle_cmd(
                            queued,
                            &qh,
                            &mut visible,
                            &mut last_tick,
                            &mut should_quit,
                        );
                    }
                    if should_quit {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }

            if visible && self.state.configured {
                let now = Instant::now();
                let dt = now.duration_since(last_tick).as_secs_f32();
                last_tick = now;
                self.state.step_and_draw(&qh, dt);
                let _ = self.conn.flush();
            }
        }

        self.state.destroy_surface();
        let _ = self.conn.flush();
        Ok(())
    }
}

impl WaylandLayerRunner {
    fn handle_cmd(
        &mut self,
        cmd: OverlayCommand,
        qh: &QueueHandle<LayerPetState>,
        visible: &mut bool,
        last_tick: &mut Instant,
        should_quit: &mut bool,
    ) {
        match cmd {
            OverlayCommand::Show => {
                *visible = true;
                *last_tick = Instant::now();
                self.state.ensure_surface(qh);
                let _ = self.event_queue.roundtrip(&mut self.state);
                if self.state.configured {
                    self.state.step_and_draw(qh, 0.016);
                }
            }
            OverlayCommand::Hide => {
                *visible = false;
                self.state.destroy_surface();
                let _ = self.conn.flush();
            }
            OverlayCommand::SyncConfig { scale, speed } => {
                self.state.scale = scale;
                let (sw, sh) = sprite_dimensions(scale);
                self.state.rat.set_sprite_dimensions(sw, sh);
                self.state.rat.set_speed(speed);
            }
            OverlayCommand::Shutdown => {
                *visible = false;
                *should_quit = true;
            }
        }
    }
}

struct LayerPetState {
    registry_state: RegistryState,
    output_state: OutputState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    shm: Shm,
    pool: Option<SlotPool>,
    layer_surface: Option<LayerSurface>,
    configured: bool,
    width: u32,
    height: u32,
    scale: u32,
    rat: RatEntity,
    prev_rect: Option<(i32, i32, u32, u32)>,
    telemetry: Arc<SharedTelemetry>,
}

impl LayerPetState {
    fn ensure_surface(&mut self, qh: &QueueHandle<Self>) {
        if self.layer_surface.is_some() {
            return;
        }

        let wl_surface = self.compositor.create_surface(qh);

        // Empty wl_region guarantees 100% click-through input passthrough on Wayland!
        if let Ok(empty_region) = Region::new(&self.compositor) {
            wl_surface.set_input_region(Some(empty_region.wl_region()));
        }

        let layer = self.layer_shell.create_layer_surface(
            qh,
            wl_surface,
            Layer::Overlay,
            Some("teams-fatrat"),
            None,
        );
        layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.commit();

        self.configured = false;
        self.prev_rect = None;
        self.layer_surface = Some(layer);
    }

    fn destroy_surface(&mut self) {
        self.layer_surface = None;
        self.pool = None;
        self.configured = false;
        self.prev_rect = None;
    }

    fn step_and_draw(&mut self, _qh: &QueueHandle<Self>, dt: f32) {
        let Some(layer) = self.layer_surface.as_ref() else {
            return;
        };
        let w = self.width.max(128);
        let h = self.height.max(128);
        let byte_len = (w as usize) * (h as usize) * 4;

        if self.pool.is_none() {
            let Ok(pool) = SlotPool::new(byte_len * 2, &self.shm) else {
                return;
            };
            self.pool = Some(pool);
        }

        self.rat.tick(dt);
        let pos = self.rat.position_i32();
        self.telemetry.update_rat(RatTelemetry {
            position: pos,
            velocity: self.rat.velocity(),
            activity: self.rat.activity(),
        });

        let (sw, sh, sprite_argb) = render_scaled_rat(
            self.scale,
            self.rat.facing(),
            self.rat.activity(),
            self.rat.frame_index(),
        );
        let prev = self.prev_rect;
        let curr = (pos.0, pos.1, sw, sh);
        self.prev_rect = Some(curr);

        let Some(pool) = self.pool.as_mut() else {
            return;
        };
        let Ok((buffer, shm_bytes)) =
            pool.create_buffer(w as i32, h as i32, (w * 4) as i32, wl_shm::Format::Argb8888)
        else {
            return;
        };

        // Zero shared memory slot (fast vectorized memset prevents ghosting across multi-slot swapchains)
        shm_bytes.fill(0);

        // Blit only the compact pixel-art rat sprite into the transparent surface
        blit_sprite_to_shm(&sprite_argb, sw, sh, shm_bytes, w, h, curr.0, curr.1);

        let wl_surf = layer.wl_surface();
        if buffer.attach_to(wl_surf).is_ok() {
            if let Some((px, py, pw, ph)) = prev {
                wl_surf.damage_buffer(px.max(0), py.max(0), pw as i32, ph as i32);
            } else {
                wl_surf.damage_buffer(0, 0, w as i32, h as i32);
            }
            wl_surf.damage_buffer(curr.0.max(0), curr.1.max(0), curr.2 as i32, curr.3 as i32);
            wl_surf.commit();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_sprite_to_shm(
    sprite: &[u32],
    sw: u32,
    sh: u32,
    dst: &mut [u8],
    cw: u32,
    ch: u32,
    dest_x: i32,
    dest_y: i32,
) {
    for sy in 0..sh {
        let py = dest_y + sy as i32;
        if py < 0 || py >= ch as i32 {
            continue;
        }
        for sx in 0..sw {
            let px = dest_x + sx as i32;
            if px < 0 || px >= cw as i32 {
                continue;
            }
            let argb = sprite[(sy * sw + sx) as usize];
            if argb == 0 {
                continue;
            }
            let byte_off = ((py as u32 * cw + px as u32) as usize) * 4;
            if byte_off + 4 <= dst.len() {
                dst[byte_off..byte_off + 4].copy_from_slice(&argb.to_ne_bytes());
            }
        }
    }
}

impl CompositorHandler for LayerPetState {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_factor: i32,
    ) {
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
    }

    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for LayerPetState {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }
}

impl LayerShellHandler for LayerPetState {
    fn closed(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _layer: &LayerSurface) {
        self.configured = false;
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        _layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        let new_w = if configure.new_size.0 > 0 {
            configure.new_size.0
        } else {
            1920
        };
        let new_h = if configure.new_size.1 > 0 {
            configure.new_size.1
        } else {
            1080
        };

        if self.width != new_w || self.height != new_h {
            self.width = new_w;
            self.height = new_h;
            self.pool = None;
            self.prev_rect = None;
        }
        self.rat.set_bounds(ScreenBounds::new(new_w, new_h));
        self.configured = true;
        self.step_and_draw(qh, 0.016);
    }
}

impl ShmHandler for LayerPetState {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for LayerPetState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState];
}

delegate_compositor!(LayerPetState);
delegate_output!(LayerPetState);
delegate_shm!(LayerPetState);
delegate_layer!(LayerPetState);
delegate_registry!(LayerPetState);
