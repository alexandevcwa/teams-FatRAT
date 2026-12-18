use std::sync::Arc;

use crate::application::SharedTelemetry;
use crate::domain::ports::{MouseActuator, OverlayController, SleepInhibitor};
use crate::infrastructure::keepawake_adapter::KeepAwakeAdapter;
use crate::infrastructure::mouse::enigo_adapter::EnigoMouseAdapter;
use crate::infrastructure::mouse::fallback::FallbackMouseActuator;
use crate::infrastructure::overlay::OverlayRunner;
use crate::infrastructure::overlay::headless::create_headless_overlay;
use crate::infrastructure::overlay::winit_overlay::try_create_winit_overlay;

/// Abstract Factory assembling platform-appropriate OS adapters (Windows vs Linux Wayland/X11).
pub struct PlatformFactory;

impl PlatformFactory {
    /// Builds the mouse movement actuator chain for the current OS and session type.
    pub fn create_mouse_actuator() -> Arc<dyn MouseActuator> {
        #[cfg(target_os = "linux")]
        {
            use crate::infrastructure::mouse::linux_portal::LinuxPortalAdapter;
            use crate::infrastructure::mouse::linux_uinput::LinuxUinputAdapter;

            let mut chain: Vec<Box<dyn MouseActuator>> = Vec::new();
            let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();

            // 1. Prefer kernel-level /dev/uinput if immediately accessible (works on Wayland & X11 without prompts)
            if let Some(uinput) = LinuxUinputAdapter::try_new() {
                chain.push(Box::new(uinput));
            } else {
                // Keep lazy uinput candidate only if not Wayland, or let Portal take priority on Wayland
                if !is_wayland {
                    chain.push(Box::new(LinuxUinputAdapter::new_lazy()));
                }
            }

            // 2. On Wayland sessions, add XDG Desktop Portal RemoteDesktop (KDE Plasma / GNOME native)
            if is_wayland {
                chain.push(Box::new(LinuxPortalAdapter::new_lazy()));
            }

            // 3. Always append X11/XWayland Enigo adapter as final fallback
            chain.push(Box::new(EnigoMouseAdapter::new()));

            Arc::new(FallbackMouseActuator::new(chain))
        }

        #[cfg(not(target_os = "linux"))]
        {
            Arc::new(FallbackMouseActuator::new(vec![Box::new(
                EnigoMouseAdapter::new(),
            )]))
        }
    }

    /// Builds the OS display/system sleep inhibitor.
    pub fn create_sleep_inhibitor() -> Box<dyn SleepInhibitor> {
        Box::new(KeepAwakeAdapter::new())
    }

    /// Builds the transparent desktop overlay controller and main-thread event loop runner.
    pub fn create_overlay(
        initial_scale: u32,
        initial_speed: f32,
        disable_overlay: bool,
        telemetry: Arc<SharedTelemetry>,
    ) -> (Arc<dyn OverlayController>, Box<dyn OverlayRunner>) {
        if disable_overlay {
            let (ctrl, runner) = create_headless_overlay();
            return (Arc::new(ctrl), runner);
        }

        // On Linux Wayland, prefer native `zwlr_layer_shell_v1` (`Layer::Overlay`) so the pixel-art
        // FatRAT floats above all windows with 100% click-through and no taskbar entry.
        #[cfg(target_os = "linux")]
        {
            use crate::infrastructure::overlay::wayland_layer::try_create_wayland_layer_overlay;
            if let Ok(pair) = try_create_wayland_layer_overlay(
                initial_scale,
                initial_speed,
                Arc::clone(&telemetry),
            ) {
                return pair;
            }
        }

        // Cross-platform Winit + Softbuffer overlay (Windows 10/11, Linux X11, GNOME Wayland fallback).
        if let Ok(pair) = try_create_winit_overlay(initial_scale, initial_speed, telemetry) {
            return pair;
        }

        // Graceful fallback if running inside a headless SSH session without DISPLAY/WAYLAND_DISPLAY.
        let (ctrl, runner) = create_headless_overlay();
        (Arc::new(ctrl), runner)
    }
}
