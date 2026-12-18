use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::{MouseActuator, MouseDelta};

static TOKEN_SEQ: AtomicU64 = AtomicU64::new(1);

struct PortalSession {
    conn: Connection,
    session_handle: OwnedObjectPath,
}

/// Wayland XDG Desktop Portal `org.freedesktop.portal.RemoteDesktop` mouse adapter.
/// Used automatically on Wayland (KDE Plasma, GNOME) when `/dev/uinput` is not writable.
pub struct LinuxPortalAdapter {
    session: Mutex<Option<PortalSession>>,
}

impl LinuxPortalAdapter {
    pub fn new_lazy() -> Self {
        Self {
            session: Mutex::new(None),
        }
    }

    fn next_token(prefix: &str) -> String {
        let n = TOKEN_SEQ.fetch_add(1, Ordering::Relaxed);
        format!("fatrat_{prefix}_{}_{n}", std::process::id())
    }

    fn sender_slug(conn: &Connection) -> Result<String, String> {
        let unique = conn
            .unique_name()
            .ok_or_else(|| "D-Bus connection missing unique name".to_string())?;
        Ok(unique.as_str().trim_start_matches(':').replace('.', "_"))
    }

    fn call_portal_request<B>(
        conn: &Connection,
        portal: &Proxy<'_>,
        method: &str,
        token: &str,
        args: B,
    ) -> Result<HashMap<String, OwnedValue>, String>
    where
        B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType,
    {
        let slug = Self::sender_slug(conn)?;
        let expected_req_path = format!("/org/freedesktop/portal/desktop/request/{slug}/{token}");

        let req_proxy = Proxy::new(
            conn,
            "org.freedesktop.portal.Desktop",
            expected_req_path.as_str(),
            "org.freedesktop.portal.Request",
        )
        .map_err(|e| e.to_string())?;

        let mut signals = req_proxy
            .receive_signal("Response")
            .map_err(|e| e.to_string())?;

        let _returned_path: OwnedObjectPath = portal
            .call(method, &args)
            .map_err(|e| format!("{method} failed: {e}"))?;

        let msg = signals
            .next()
            .ok_or_else(|| format!("Portal request {method} closed without Response"))?;

        let (code, results): (u32, HashMap<String, OwnedValue>) =
            msg.body().deserialize().map_err(|e| e.to_string())?;

        if code != 0 {
            return Err(format!(
                "Portal {method} rejected or cancelled by user (response code {code})"
            ));
        }
        Ok(results)
    }

    fn establish_session() -> Result<PortalSession, String> {
        let conn = Connection::session().map_err(|e| e.to_string())?;
        let portal = Proxy::new(
            &conn,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.RemoteDesktop",
        )
        .map_err(|e| e.to_string())?;

        // Step 1: CreateSession
        let req_token = Self::next_token("create");
        let sess_token = Self::next_token("sess");
        let mut create_opts: HashMap<&str, Value<'_>> = HashMap::new();
        create_opts.insert("handle_token", Value::from(req_token.as_str()));
        create_opts.insert("session_handle_token", Value::from(sess_token.as_str()));

        let create_res =
            Self::call_portal_request(&conn, &portal, "CreateSession", &req_token, (create_opts,))?;

        let session_str: String = create_res
            .get("session_handle")
            .ok_or_else(|| "Portal CreateSession missing session_handle".to_string())?
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|_| {
                create_res["session_handle"]
                    .downcast_ref::<zbus::zvariant::ObjectPath<'_>>()
                    .map(|p| p.as_str().to_string())
            })
            .map_err(|_| "Failed to decode session_handle from Portal".to_string())?;

        let session_handle = OwnedObjectPath::try_from(session_str).map_err(|e| e.to_string())?;

        // Step 2: SelectDevices (types = 2 => POINTER)
        let sel_token = Self::next_token("select");
        let mut sel_opts: HashMap<&str, Value<'_>> = HashMap::new();
        sel_opts.insert("handle_token", Value::from(sel_token.as_str()));
        sel_opts.insert("types", Value::from(2u32));
        sel_opts.insert("persist_mode", Value::from(2u32));

        Self::call_portal_request(
            &conn,
            &portal,
            "SelectDevices",
            &sel_token,
            (&session_handle, sel_opts),
        )?;

        // Step 3: Start
        let start_token = Self::next_token("start");
        let mut start_opts: HashMap<&str, Value<'_>> = HashMap::new();
        start_opts.insert("handle_token", Value::from(start_token.as_str()));

        Self::call_portal_request(
            &conn,
            &portal,
            "Start",
            &start_token,
            (&session_handle, "", start_opts),
        )?;

        Ok(PortalSession {
            conn,
            session_handle,
        })
    }
}

impl MouseActuator for LinuxPortalAdapter {
    fn backend_name(&self) -> &str {
        "Wayland Portal"
    }

    fn move_relative(&self, delta: MouseDelta) -> DomainResult<()> {
        if delta.is_zero() {
            return Ok(());
        }

        let mut guard = self
            .session
            .lock()
            .map_err(|_| DomainError::ActuatorFailure {
                backend: "Wayland Portal".to_string(),
                message: "mutex poisoned".to_string(),
            })?;

        if guard.is_none() {
            let sess = Self::establish_session().map_err(|msg| DomainError::ActuatorFailure {
                backend: "Wayland Portal".to_string(),
                message: msg,
            })?;
            *guard = Some(sess);
        }

        if let Some(sess) = guard.as_ref() {
            let portal = Proxy::new(
                &sess.conn,
                "org.freedesktop.portal.Desktop",
                "/org/freedesktop/portal/desktop",
                "org.freedesktop.portal.RemoteDesktop",
            )
            .map_err(|e| DomainError::ActuatorFailure {
                backend: "Wayland Portal".to_string(),
                message: e.to_string(),
            })?;

            let empty_opts: HashMap<&str, Value<'_>> = HashMap::new();
            portal
                .call_noreply(
                    "NotifyPointerMotion",
                    &(
                        &sess.session_handle,
                        empty_opts,
                        delta.dx as f64,
                        delta.dy as f64,
                    ),
                )
                .map_err(|e| DomainError::ActuatorFailure {
                    backend: "Wayland Portal".to_string(),
                    message: e.to_string(),
                })?;
        }

        Ok(())
    }
}
