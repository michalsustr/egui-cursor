// === Imports =================================================================

use std::collections::HashMap;

use eframe::egui;

// === Constants ===============================================================

#[cfg(feature = "cursor-theme-aosp")]
const AOSP_DISPLAY_SCALE: f32 = 1.0 / 16.0;

// === Data Types ==============================================================

#[derive(Clone)]
pub(crate) struct DecodedCursorSprite {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) xhot: u32,
    pub(crate) yhot: u32,
    pub(crate) pixels_rgba: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum CursorTheme {
    /// Use the platform/system cursor; custom cursor rendering is disabled.
    #[default]
    System,
    #[cfg(feature = "cursor-theme-aosp")]
    Aosp,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneBlack,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneBlackSlim,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneWhite,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneWhiteSlim,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneIce,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneIceSlim,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneFire,
    #[cfg(feature = "cursor-theme-openzone")]
    OpenZoneFireSlim,
}

// === Functions ===============================================================

pub(crate) const fn cursor_icon_key(icon: egui::CursorIcon) -> &'static str {
    match icon {
        egui::CursorIcon::Default => "Default",
        egui::CursorIcon::None => "None",
        egui::CursorIcon::ContextMenu => "ContextMenu",
        egui::CursorIcon::Help => "Help",
        egui::CursorIcon::PointingHand => "PointingHand",
        egui::CursorIcon::Progress => "Progress",
        egui::CursorIcon::Wait => "Wait",
        egui::CursorIcon::Cell => "Cell",
        egui::CursorIcon::Crosshair => "Crosshair",
        egui::CursorIcon::Text => "Text",
        egui::CursorIcon::VerticalText => "VerticalText",
        egui::CursorIcon::Alias => "Alias",
        egui::CursorIcon::Copy => "Copy",
        egui::CursorIcon::Move => "Move",
        egui::CursorIcon::NoDrop => "NoDrop",
        egui::CursorIcon::NotAllowed => "NotAllowed",
        egui::CursorIcon::Grab => "Grab",
        egui::CursorIcon::Grabbing => "Grabbing",
        egui::CursorIcon::AllScroll => "AllScroll",
        egui::CursorIcon::ResizeHorizontal => "ResizeHorizontal",
        egui::CursorIcon::ResizeNeSw => "ResizeNeSw",
        egui::CursorIcon::ResizeNwSe => "ResizeNwSe",
        egui::CursorIcon::ResizeVertical => "ResizeVertical",
        egui::CursorIcon::ResizeEast => "ResizeEast",
        egui::CursorIcon::ResizeSouthEast => "ResizeSouthEast",
        egui::CursorIcon::ResizeSouth => "ResizeSouth",
        egui::CursorIcon::ResizeSouthWest => "ResizeSouthWest",
        egui::CursorIcon::ResizeWest => "ResizeWest",
        egui::CursorIcon::ResizeNorthWest => "ResizeNorthWest",
        egui::CursorIcon::ResizeNorth => "ResizeNorth",
        egui::CursorIcon::ResizeNorthEast => "ResizeNorthEast",
        egui::CursorIcon::ResizeColumn => "ResizeColumn",
        egui::CursorIcon::ResizeRow => "ResizeRow",
        egui::CursorIcon::ZoomIn => "ZoomIn",
        egui::CursorIcon::ZoomOut => "ZoomOut",
    }
}

fn decode_xcursor(bytes: &'static [u8]) -> Option<DecodedCursorSprite> {
    let images = xcursor::parser::parse_xcursor(bytes)?;
    let image = images.into_iter().max_by_key(|img| img.size)?;
    Some(DecodedCursorSprite {
        width: image.width,
        height: image.height,
        xhot: image.xhot,
        yhot: image.yhot,
        pixels_rgba: image.pixels_rgba,
    })
}

#[cfg(feature = "cursor-theme-aosp")]
fn load_aosp_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "Aosp", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_black_slim_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneBlackSlim", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_black_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneBlack", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_fire_slim_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneFireSlim", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_fire_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneFire", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_ice_slim_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneIceSlim", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_ice_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneIce", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_white_slim_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneWhiteSlim", decode_xcursor, cursor_icon_key);
    out
}

#[cfg(feature = "cursor-theme-openzone")]
fn load_openzone_white_sprites() -> HashMap<&'static str, DecodedCursorSprite> {
    let mut out = HashMap::new();
    add_cursor_theme!(&mut out, "OpenZoneWhite", decode_xcursor, cursor_icon_key);
    out
}

pub(crate) fn load_sprites(theme: CursorTheme) -> HashMap<&'static str, DecodedCursorSprite> {
    match theme {
        CursorTheme::System => HashMap::new(),
        #[cfg(feature = "cursor-theme-aosp")]
        CursorTheme::Aosp => load_aosp_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneBlack => load_openzone_black_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneBlackSlim => load_openzone_black_slim_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneWhite => load_openzone_white_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneWhiteSlim => load_openzone_white_slim_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneIce => load_openzone_ice_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneIceSlim => load_openzone_ice_slim_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneFire => load_openzone_fire_sprites(),
        #[cfg(feature = "cursor-theme-openzone")]
        CursorTheme::OpenZoneFireSlim => load_openzone_fire_slim_sprites(),
    }
}

pub(crate) fn sprite_display_scale(theme: CursorTheme) -> f32 {
    match theme {
        #[cfg(feature = "cursor-theme-aosp")]
        CursorTheme::Aosp => AOSP_DISPLAY_SCALE,
        _ => 1.0,
    }
}
