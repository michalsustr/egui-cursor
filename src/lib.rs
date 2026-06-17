// === Imports =================================================================

pub use state::paint_cursor;
pub use state::paint_custom_cursor;
pub use state::set_cursor_theme;
pub use state::set_cursor_theme_with_scale;
pub use theme::CursorTheme;

// === Modules =================================================================

#[macro_use]
mod macros;
mod state;
mod theme;
