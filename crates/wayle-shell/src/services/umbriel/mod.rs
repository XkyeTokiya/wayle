//! Lightweight client service for Umbriel's Unix socket JSON-lines IPC.

mod types;

use std::{env, path::PathBuf};

use futures::{StreamExt, stream::BoxStream};
use serde_json::json;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    sync::watch,
    task::JoinHandle,
};
use tokio_stream::wrappers::WatchStream;
use tracing::{debug, warn};
pub use types::{UmbrielError, UmbrielWindow, UmbrielWorkspace};
use types::{ActionReply, EventMessage};

/// Reactive IPC client for a running Umbriel compositor instance.
pub struct UmbrielService {
    socket_path: PathBuf,
    workspaces_rx: watch::Receiver<Vec<UmbrielWorkspace>>,
    windows_rx: watch::Receiver<Vec<UmbrielWindow>>,
    _listener: JoinHandle<()>,
}

impl UmbrielService {
    /// Connects to Umbriel's IPC socket and subscribes to `workspaces` and `windows`.
    ///
    /// Waits for the initial snapshot of both event families before returning so
    /// components can render immediately on first frame.
    ///
    /// # Errors
    ///
    /// Returns [`UmbrielError`] when the socket cannot be located, connected to,
    /// or closes before emitting the initial snapshots.
    pub async fn new() -> Result<Self, UmbrielError> {
        let socket_path = resolve_socket_path()?;
        let stream = UnixStream::connect(&socket_path).await?;
        let (read_half, mut write_half) = stream.into_split();

        let subscribe = json!({
            "cmd": "subscribe",
            "events": ["workspaces", "windows"],
        });
        let mut line = serde_json::to_string(&subscribe)?;
        line.push('\n');
        write_half.write_all(line.as_bytes()).await?;
        write_half.flush().await?;

        let mut reader = BufReader::new(read_half).lines();
        let mut initial_workspaces: Option<Vec<UmbrielWorkspace>> = None;
        let mut initial_windows: Option<Vec<UmbrielWindow>> = None;

        while initial_workspaces.is_none() || initial_windows.is_none() {
            let Some(raw) = reader.next_line().await? else {
                return Err(UmbrielError::ClosedEarly);
            };
            match serde_json::from_str::<EventMessage>(&raw) {
                Ok(EventMessage::Workspaces(ws)) => initial_workspaces = Some(ws),
                Ok(EventMessage::Windows(wins)) => initial_windows = Some(wins),
                Ok(EventMessage::Other) => {}
                Err(err) => {
                    warn!(error = %err, "Failed to parse Umbriel initial IPC event");
                }
            }
        }

        let (workspaces_tx, workspaces_rx) = watch::channel(initial_workspaces.unwrap_or_default());
        let (windows_tx, windows_rx) = watch::channel(initial_windows.unwrap_or_default());

        let listener = tokio::spawn(async move {
            let _keep_writer_alive = write_half;
            loop {
                match reader.next_line().await {
                    Ok(Some(raw)) => match serde_json::from_str::<EventMessage>(&raw) {
                        Ok(EventMessage::Workspaces(ws)) => {
                            let _ = workspaces_tx.send(ws);
                        }
                        Ok(EventMessage::Windows(wins)) => {
                            let _ = windows_tx.send(wins);
                        }
                        Ok(EventMessage::Other) => {}
                        Err(err) => {
                            warn!(error = %err, "Failed to parse Umbriel IPC event");
                        }
                    },
                    Ok(None) => {
                        debug!("Umbriel IPC event stream closed");
                        break;
                    }
                    Err(err) => {
                        warn!(error = %err, "Umbriel IPC event stream error");
                        break;
                    }
                }
            }
        });

        Ok(Self {
            socket_path,
            workspaces_rx,
            windows_rx,
            _listener: listener,
        })
    }

    /// Returns the latest workspace snapshot.
    pub fn workspaces(&self) -> Vec<UmbrielWorkspace> {
        self.workspaces_rx.borrow().clone()
    }

    /// Streams workspace snapshots as they change (starting after the current value).
    pub fn watch_workspaces(&self) -> BoxStream<'static, Vec<UmbrielWorkspace>> {
        Box::pin(WatchStream::from_changes(self.workspaces_rx.clone()))
    }

    /// Returns the latest window snapshot.
    pub fn windows(&self) -> Vec<UmbrielWindow> {
        self.windows_rx.borrow().clone()
    }

    /// Streams window snapshots as they change (starting after the current value).
    pub fn watch_windows(&self) -> BoxStream<'static, Vec<UmbrielWindow>> {
        Box::pin(WatchStream::from_changes(self.windows_rx.clone()))
    }

    /// Returns the currently active (globally focused) window, if any.
    pub fn focused_window(&self) -> Option<UmbrielWindow> {
        pick_focused_window(&self.windows_rx.borrow())
    }

    /// Streams changes to the globally focused window, deduplicated by `(id, title, app_id)`.
    pub fn watch_focused_window(&self) -> BoxStream<'static, Option<UmbrielWindow>> {
        let initial = self
            .focused_window()
            .map(|w| (w.id, w.title, w.app_id));

        let stream = WatchStream::from_changes(self.windows_rx.clone()).scan(
            initial,
            |last, windows| {
                let next = pick_focused_window(&windows);
                let key = next.as_ref().map(|w| (w.id.clone(), w.title.clone(), w.app_id.clone()));
                if key == *last {
                    std::future::ready(Some(None))
                } else {
                    *last = key;
                    std::future::ready(Some(Some(next)))
                }
            },
        );

        Box::pin(stream.filter_map(std::future::ready))
    }

    /// Switches to the given workspace on its output.
    ///
    /// Uses integer `index` for unnamed workspaces and string `name` for
    /// explicitly named workspaces (per Umbriel's IPC specification).
    ///
    /// # Errors
    ///
    /// Returns [`UmbrielError`] if sending the request or executing the action fails.
    pub async fn switch_workspace(&self, ws: &UmbrielWorkspace) -> Result<(), UmbrielError> {
        let payload = if ws.named {
            json!({
                "cmd": "action",
                "action": "workspace-switch",
                "workspace": ws.name,
                "output": ws.output,
            })
        } else {
            json!({
                "cmd": "action",
                "action": "workspace-switch",
                "workspace": ws.index,
                "output": ws.output,
            })
        };
        self.send_action(&payload).await
    }

    /// Switches to the next workspace on the active output.
    ///
    /// # Errors
    ///
    /// Returns [`UmbrielError`] if the action fails.
    pub async fn focus_next_workspace(&self) -> Result<(), UmbrielError> {
        self.send_action(&json!({
            "cmd": "action",
            "action": "workspace-next",
        }))
        .await
    }

    /// Switches to the previous workspace on the active output.
    ///
    /// # Errors
    ///
    /// Returns [`UmbrielError`] if the action fails.
    pub async fn focus_previous_workspace(&self) -> Result<(), UmbrielError> {
        self.send_action(&json!({
            "cmd": "action",
            "action": "workspace-previous",
        }))
        .await
    }

    /// Focuses the given window by ID (revealing it if minimized or hidden).
    ///
    /// # Errors
    ///
    /// Returns [`UmbrielError`] if the action fails.
    pub async fn focus_window(&self, window_id: &str) -> Result<(), UmbrielError> {
        self.send_action(&json!({
            "cmd": "action",
            "action": "window-focus",
            "window": window_id,
        }))
        .await
    }

    /// Closes the given window by ID.
    ///
    /// # Errors
    ///
    /// Returns [`UmbrielError`] if the action fails.
    pub async fn close_window(&self, window_id: &str) -> Result<(), UmbrielError> {
        self.send_action(&json!({
            "cmd": "action",
            "action": "window-close",
            "window": window_id,
        }))
        .await
    }

    async fn send_action(&self, payload: &serde_json::Value) -> Result<(), UmbrielError> {
        let stream = UnixStream::connect(&self.socket_path).await?;
        let (read_half, mut write_half) = stream.into_split();

        let mut line = serde_json::to_string(payload)?;
        line.push('\n');
        write_half.write_all(line.as_bytes()).await?;
        write_half.flush().await?;

        let mut reader = BufReader::new(read_half).lines();
        let Some(reply_raw) = reader.next_line().await? else {
            return Err(UmbrielError::ClosedEarly);
        };
        match serde_json::from_str::<ActionReply>(&reply_raw)? {
            ActionReply::Ok { .. } => Ok(()),
            ActionReply::Err { err } => Err(UmbrielError::Remote(err)),
        }
    }
}

fn pick_focused_window(windows: &[UmbrielWindow]) -> Option<UmbrielWindow> {
    windows.iter().find(|w| w.active).cloned()
}

fn resolve_socket_path() -> Result<PathBuf, UmbrielError> {
    if let Ok(path) = env::var("UMBRIEL_SOCKET")
        && !path.is_empty()
    {
        return Ok(PathBuf::from(path));
    }

    let runtime_dir = env::var("XDG_RUNTIME_DIR").map_err(|_| UmbrielError::SocketNotFound)?;
    let display = env::var("WAYLAND_DISPLAY").map_err(|_| UmbrielError::SocketNotFound)?;
    let fallback = PathBuf::from(runtime_dir).join(format!("umbriel-{display}.sock"));
    if fallback.exists() {
        Ok(fallback)
    } else {
        Err(UmbrielError::SocketNotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_focused_window_returns_only_active() {
        let windows = vec![
            UmbrielWindow {
                id: "1".into(),
                app_id: "kitty".into(),
                title: "fish".into(),
                output: "DP-3".into(),
                workspace: "ws-1".into(),
                active: false,
                focused: true,
                urgent: false,
                visible: true,
                floating: false,
                minimized: false,
                column: 0,
                row: 0,
                tab_index: -1,
                x: 0,
                y: 0,
            },
            UmbrielWindow {
                id: "2".into(),
                app_id: "QQ".into(),
                title: "QQ".into(),
                output: "eDP-1".into(),
                workspace: "ws-2".into(),
                active: true,
                focused: true,
                urgent: false,
                visible: true,
                floating: false,
                minimized: false,
                column: 0,
                row: 0,
                tab_index: -1,
                x: 0,
                y: 0,
            },
        ];

        assert_eq!(pick_focused_window(&windows).unwrap().id, "2");
        let none_active: Vec<_> = windows
            .into_iter()
            .map(|mut w| {
                w.active = false;
                w
            })
            .collect();
        assert!(pick_focused_window(&none_active).is_none());
    }
}
