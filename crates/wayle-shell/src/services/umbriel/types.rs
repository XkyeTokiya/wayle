//! Wire types and error definitions for Umbriel's JSON-lines IPC protocol.

use serde::Deserialize;
use thiserror::Error;

/// Errors returned by [`super::UmbrielService`].
#[derive(Debug, Error)]
pub enum UmbrielError {
    /// Neither `UMBRIEL_SOCKET` nor `$XDG_RUNTIME_DIR/umbriel-$WAYLAND_DISPLAY.sock` is available.
    #[error("umbriel IPC socket path is unavailable")]
    SocketNotFound,

    /// Underlying Unix socket I/O error.
    #[error("umbriel IPC I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization or deserialization error.
    #[error("umbriel IPC JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Error message reported by Umbriel (`{"err": "..."}`).
    #[error("umbriel IPC error: {0}")]
    Remote(String),

    /// Subscribe connection closed before sending initial snapshots.
    #[error("umbriel IPC closed before initial state was received")]
    ClosedEarly,
}

/// Workspace snapshot entry emitted by Umbriel `workspaces` queries/events.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UmbrielWorkspace {
    /// Stable compositor workspace identifier (e.g. `"ws-7"`).
    pub id: String,
    /// Display name (may be numeric even when explicitly named).
    pub name: String,
    /// Whether the workspace has an explicit user-assigned name.
    #[serde(default)]
    pub named: bool,
    /// One-based position on its output.
    pub index: u32,
    /// Output connector name (e.g. `"DP-3"`).
    pub output: String,
    /// Whether this workspace is currently shown on its output.
    #[serde(default)]
    pub active: bool,
    /// Whether this workspace belongs to the focused output and is active.
    #[serde(default)]
    pub focused: bool,
    /// Whether this workspace contains mapped non-pinned windows.
    #[serde(default)]
    pub occupied: bool,
    /// Whether any window on this workspace is urgent.
    #[serde(default)]
    pub urgent: bool,
    /// Number of mapped windows on this workspace.
    #[serde(default)]
    pub window_count: usize,
    /// Active layout mode (`"scrolling"`, `"dwindle"`, `"master"`, `"stacking"`).
    #[serde(default)]
    pub layout: String,
    /// Previously active workspace flag.
    #[serde(default)]
    pub previous: bool,
    /// Whether the workspace is persistent.
    #[serde(default)]
    pub persistent: bool,
    /// ID of the last focused window on this workspace, or empty string.
    #[serde(default)]
    pub focused_window: String,
}

/// Window snapshot entry emitted by Umbriel `windows` queries/events.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UmbrielWindow {
    /// Unique compositor window identifier.
    pub id: String,
    /// Application identifier (`app_id` or WM class).
    #[serde(default)]
    pub app_id: String,
    /// Window title.
    #[serde(default)]
    pub title: String,
    /// Output connector name containing the window.
    #[serde(default)]
    pub output: String,
    /// Workspace ID containing the window.
    #[serde(default)]
    pub workspace: String,
    /// Globally active (keyboard-focused) window.
    #[serde(default)]
    pub active: bool,
    /// Workspace-local remembered focus flag.
    #[serde(default)]
    pub focused: bool,
    /// Whether the window requests urgent attention.
    #[serde(default)]
    pub urgent: bool,
    /// Whether the window is currently visible on its output.
    #[serde(default)]
    pub visible: bool,
    /// Whether the window is floating.
    #[serde(default)]
    pub floating: bool,
    /// Whether the window is minimized.
    #[serde(default)]
    pub minimized: bool,
    /// Layout column index (left-to-right order in tiled layouts).
    #[serde(default)]
    pub column: i32,
    /// Layout row index within a column (top-to-bottom order).
    #[serde(default)]
    pub row: i32,
    /// Tab index within a tab group (`-1` when not tabbed).
    #[serde(default)]
    pub tab_index: i32,
    /// Window X position in logical coordinates.
    #[serde(default)]
    pub x: i32,
    /// Window Y position in logical coordinates.
    #[serde(default)]
    pub y: i32,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "event", content = "data")]
pub(crate) enum EventMessage {
    #[serde(rename = "workspaces")]
    Workspaces(Vec<UmbrielWorkspace>),
    #[serde(rename = "windows")]
    Windows(Vec<UmbrielWindow>),
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum ActionReply {
    Ok {
        #[allow(dead_code)]
        ok: serde_json::Value,
    },
    Err {
        err: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_live_workspaces_snapshot() {
        let raw = r#"{"data":[{"active":true,"focused":false,"focused_window":"c3c3b197734cab47721aef19c731db91","home_output":null,"id":"ws-7","index":1,"layout":"scrolling","layout_override":false,"name":"1","named":false,"occupied":true,"output":"DP-3","persistent":false,"previous":false,"urgent":false,"window_count":1},{"active":true,"focused":true,"focused_window":"cad8255db51a032d843d63846ebf99a8","home_output":null,"id":"ws-2","index":1,"layout":"scrolling","layout_override":false,"name":"1","named":false,"occupied":true,"output":"eDP-1","persistent":false,"previous":false,"urgent":false,"window_count":2}],"event":"workspaces"}"#;
        let msg: EventMessage = serde_json::from_str(raw).unwrap();
        let EventMessage::Workspaces(list) = msg else {
            panic!("expected workspaces event");
        };
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "ws-7");
        assert_eq!(list[0].output, "DP-3");
        assert!(list[0].active);
        assert!(!list[0].focused);
        assert!(!list[0].named);
        assert_eq!(list[1].output, "eDP-1");
        assert!(list[1].focused);
        assert_eq!(list[1].window_count, 2);
    }

    #[test]
    fn parses_live_windows_snapshot_and_picks_active() {
        let raw = r#"{"data":[{"active":true,"app_id":"QQ","focused":true,"id":"cad8255d","output":"eDP-1","title":"QQ","urgent":false,"visible":true,"workspace":"ws-2"},{"active":false,"app_id":"antigravity-app","focused":true,"id":"c3c3b197","output":"DP-3","title":"Wayle","urgent":false,"visible":true,"workspace":"ws-7"}],"event":"windows"}"#;
        let msg: EventMessage = serde_json::from_str(raw).unwrap();
        let EventMessage::Windows(list) = msg else {
            panic!("expected windows event");
        };
        assert_eq!(list.len(), 2);
        let active = list.iter().find(|w| w.active).unwrap();
        assert_eq!(active.app_id, "QQ");
        assert_eq!(active.title, "QQ");
    }

    #[test]
    fn parses_action_replies() {
        let ok: ActionReply = serde_json::from_str(r#"{"ok":null}"#).unwrap();
        assert!(matches!(ok, ActionReply::Ok { .. }));
        let err: ActionReply = serde_json::from_str(r#"{"err":"bad workspace"}"#).unwrap();
        assert!(matches!(err, ActionReply::Err { err } if err == "bad workspace"));
    }
}
