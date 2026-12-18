use std::sync::Mutex;

use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use evdev::{AttributeSet, EventType, InputEvent, Key, RelativeAxisType};

use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::{MouseActuator, MouseDelta};

/// Native Linux `/dev/uinput` virtual relative mouse.
/// Works seamlessly across ALL Wayland compositors (KDE, GNOME, Hyprland, Sway) and X11
/// whenever the user has write access to `/dev/uinput` (via systemd `uaccess` ACL or `input` group).
pub struct LinuxUinputAdapter {
    device: Mutex<Option<VirtualDevice>>,
}

impl LinuxUinputAdapter {
    pub fn try_new() -> Option<Self> {
        // Quick probe during startup so `status`/banner accurately reflects whether uinput is accessible.
        let dev = Self::build_virtual_mouse().ok()?;
        Some(Self {
            device: Mutex::new(Some(dev)),
        })
    }

    pub fn new_lazy() -> Self {
        Self {
            device: Mutex::new(None),
        }
    }

    fn build_virtual_mouse() -> Result<VirtualDevice, String> {
        let mut axes = AttributeSet::<RelativeAxisType>::new();
        axes.insert(RelativeAxisType::REL_X);
        axes.insert(RelativeAxisType::REL_Y);

        // libinput requires BTN_LEFT to classify a uinput device as a pointer (ID_INPUT_MOUSE=1).
        let mut keys = AttributeSet::<Key>::new();
        keys.insert(Key::BTN_LEFT);
        keys.insert(Key::BTN_RIGHT);

        VirtualDeviceBuilder::new()
            .map_err(|e| e.to_string())?
            .name("Teams-FatRAT Virtual Mouse")
            .with_relative_axes(&axes)
            .map_err(|e| e.to_string())?
            .with_keys(&keys)
            .map_err(|e| e.to_string())?
            .build()
            .map_err(|e| e.to_string())
    }
}

impl MouseActuator for LinuxUinputAdapter {
    fn backend_name(&self) -> &str {
        "Linux uinput"
    }

    fn move_relative(&self, delta: MouseDelta) -> DomainResult<()> {
        if delta.is_zero() {
            return Ok(());
        }

        let mut guard = self
            .device
            .lock()
            .map_err(|_| DomainError::ActuatorFailure {
                backend: "Linux uinput".to_string(),
                message: "mutex poisoned".to_string(),
            })?;

        if guard.is_none() {
            let dev = Self::build_virtual_mouse().map_err(|msg| DomainError::ActuatorFailure {
                backend: "Linux uinput".to_string(),
                message: msg,
            })?;
            *guard = Some(dev);
        }

        if let Some(dev) = guard.as_mut() {
            let events = [
                InputEvent::new(EventType::RELATIVE, RelativeAxisType::REL_X.0, delta.dx),
                InputEvent::new(EventType::RELATIVE, RelativeAxisType::REL_Y.0, delta.dy),
            ];
            dev.emit(&events)
                .map_err(|err| DomainError::ActuatorFailure {
                    backend: "Linux uinput".to_string(),
                    message: err.to_string(),
                })?;
        }

        Ok(())
    }
}
