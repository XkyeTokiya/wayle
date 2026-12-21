use std::time::Duration;

use gtk::{
    gdk,
    gdk_pixbuf::{InterpType, Pixbuf},
    gio::prelude::AppInfoExt,
    prelude::IconExt,
};
use relm4::gtk;
use wayle_media::core::player::Player;
use wayle_widgets::icons::icon_exists;

use crate::shell::bar::icons;

pub(crate) fn decode_file_path(raw: &str) -> String {
    let stripped = raw.strip_prefix("file://").unwrap_or(raw);
    let bytes = stripped.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Loads album art center-cropped to a square and scaled with high-quality interpolation
/// to `target_px` physical pixels so GTK4 never relies on blurry CSS `background-image` scaling.
pub(crate) fn load_square_artwork_texture(path: &str, target_px: i32) -> Option<gdk::Texture> {
    let target_px = target_px.max(1);
    let decoded = decode_file_path(path);
    let pixbuf = Pixbuf::from_file(&decoded).ok()?;
    let width = pixbuf.width();
    let height = pixbuf.height();
    if width <= 0 || height <= 0 {
        return None;
    }

    let side = width.min(height);
    let src_x = (width - side) / 2;
    let src_y = (height - side) / 2;

    let square = if width == height {
        pixbuf
    } else {
        pixbuf.new_subpixbuf(src_x, src_y, side, side)
    };

    let final_pixbuf = if side > target_px {
        square.scale_simple(target_px, target_px, InterpType::Hyper)?
    } else {
        square
    };

    Some(gdk::Texture::for_pixbuf(&final_pixbuf))
}

fn lookup_desktop_icon(desktop_entry: &str) -> Option<String> {
    let candidates = [
        desktop_entry.to_string(),
        format!("{desktop_entry}.desktop"),
    ];
    for candidate in candidates {
        if let Some(info) = gio_unix::DesktopAppInfo::new(&candidate)
            && let Some(icon) = info.icon()
            && let Some(name) = icon.to_string()
        {
            return Some(name.into());
        }
    }
    None
}

pub(super) fn resolve_source_icon(player: &Player) -> String {
    let identity = player.identity.get();
    if let Some(icon) = icons::lookup_app_icon(&identity) {
        return icon.to_string();
    }

    let bus_name = player.id.bus_name();
    if let Some(icon) = icons::lookup_app_icon(bus_name) {
        return icon.to_string();
    }

    let Some(desktop_entry) = player.desktop_entry.get() else {
        return String::from("ld-music-symbolic");
    };

    if let Some(icon) = icons::lookup_app_icon(&desktop_entry) {
        return icon.to_string();
    }

    let symbolic = format!("{desktop_entry}-symbolic");
    if icon_exists(&symbolic) {
        return symbolic;
    }

    lookup_desktop_icon(&desktop_entry).unwrap_or_else(|| String::from("ld-music-symbolic"))
}

pub(super) struct DurationParts {
    pub hours: u64,
    pub minutes: u64,
    pub seconds: u64,
}

pub(super) fn duration_parts(duration: Duration) -> DurationParts {
    let total_secs = duration.as_secs();
    DurationParts {
        hours: total_secs / 3600,
        minutes: (total_secs % 3600) / 60,
        seconds: total_secs % 60,
    }
}

pub(super) fn format_duration(duration: Duration) -> String {
    let parts = duration_parts(duration);
    if parts.hours > 0 {
        return format!("{}:{:02}:{:02}", parts.hours, parts.minutes, parts.seconds);
    }
    format!("{}:{:02}", parts.minutes, parts.seconds)
}

pub(super) fn progress_fraction(position: Duration, length: Duration) -> f64 {
    let length_secs = length.as_secs_f64();
    if length_secs <= 0.0 {
        return 0.0;
    }
    (position.as_secs_f64() / length_secs).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_parts_zero() {
        let parts = duration_parts(Duration::ZERO);
        assert_eq!(parts.minutes, 0);
        assert_eq!(parts.seconds, 0);
    }

    #[test]
    fn duration_parts_mixed() {
        let parts = duration_parts(Duration::from_secs(142));
        assert_eq!(parts.minutes, 2);
        assert_eq!(parts.seconds, 22);
    }

    #[test]
    fn format_duration_zero() {
        assert_eq!(format_duration(Duration::ZERO), "0:00");
    }

    #[test]
    fn format_duration_seconds_padded() {
        assert_eq!(format_duration(Duration::from_secs(65)), "1:05");
    }

    #[test]
    fn format_duration_long() {
        assert_eq!(format_duration(Duration::from_secs(354)), "5:54");
    }

    #[test]
    fn format_duration_very_long() {
        assert_eq!(
            format_duration(
                Duration::from_hours(2) + Duration::from_mins(35) + Duration::from_secs(49)
            ),
            "2:35:49"
        );
    }

    #[test]
    fn progress_fraction_zero_length() {
        assert_eq!(
            progress_fraction(Duration::from_secs(10), Duration::ZERO),
            0.0
        );
    }

    #[test]
    fn progress_fraction_midway() {
        let frac = progress_fraction(Duration::from_secs(50), Duration::from_secs(100));
        assert!((frac - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn decode_file_path_strips_scheme_and_percent_escapes() {
        assert_eq!(
            decode_file_path("file:///tmp/my%20cover%20%E9%9F%B3.png"),
            "/tmp/my cover 音.png"
        );
        assert_eq!(decode_file_path("/tmp/plain.jpg"), "/tmp/plain.jpg");
    }

    #[test]
    fn progress_fraction_clamped() {
        let frac = progress_fraction(Duration::from_secs(200), Duration::from_secs(100));
        assert_eq!(frac, 1.0);
    }
}
