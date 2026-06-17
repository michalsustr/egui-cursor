// === Macros ==================================================================

macro_rules! add_cursor {
    ($out:expr, $theme:literal, $variant:ident, $decode:path, $icon_key:path) => {
        if let Some(sprite) = $decode(include_cursor_xcursor!($theme, $variant)) {
            $out.insert($icon_key(eframe::egui::CursorIcon::$variant), sprite);
        }
    };
}

macro_rules! add_cursor_theme {
    ($out:expr, $theme:literal, $decode:path, $icon_key:path) => {
        add_cursor!($out, $theme, Default, $decode, $icon_key);
        add_cursor!($out, $theme, ContextMenu, $decode, $icon_key);
        add_cursor!($out, $theme, Help, $decode, $icon_key);
        add_cursor!($out, $theme, PointingHand, $decode, $icon_key);
        add_cursor!($out, $theme, Progress, $decode, $icon_key);
        add_cursor!($out, $theme, Wait, $decode, $icon_key);
        add_cursor!($out, $theme, Cell, $decode, $icon_key);
        add_cursor!($out, $theme, Crosshair, $decode, $icon_key);
        add_cursor!($out, $theme, Text, $decode, $icon_key);
        add_cursor!($out, $theme, VerticalText, $decode, $icon_key);
        add_cursor!($out, $theme, Alias, $decode, $icon_key);
        add_cursor!($out, $theme, Copy, $decode, $icon_key);
        add_cursor!($out, $theme, Move, $decode, $icon_key);
        add_cursor!($out, $theme, NoDrop, $decode, $icon_key);
        add_cursor!($out, $theme, NotAllowed, $decode, $icon_key);
        add_cursor!($out, $theme, Grab, $decode, $icon_key);
        add_cursor!($out, $theme, Grabbing, $decode, $icon_key);
        add_cursor!($out, $theme, AllScroll, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeHorizontal, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeNeSw, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeNwSe, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeVertical, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeEast, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeSouthEast, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeSouth, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeSouthWest, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeWest, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeNorthWest, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeNorth, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeNorthEast, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeColumn, $decode, $icon_key);
        add_cursor!($out, $theme, ResizeRow, $decode, $icon_key);
        add_cursor!($out, $theme, ZoomIn, $decode, $icon_key);
        add_cursor!($out, $theme, ZoomOut, $decode, $icon_key);
    };
}

macro_rules! include_cursor_xcursor {
    ($theme:literal, $variant:ident) => {
        include_bytes!(concat!(
            "../assets/cursors/",
            $theme,
            "/",
            stringify!($variant),
            ".xcursor"
        ))
    };
}
