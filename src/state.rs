// === Imports =================================================================

use std::collections::HashMap;
use std::cell::RefCell;

use eframe::egui;

use crate::theme::cursor_icon_key;
use crate::theme::load_sprites;
use crate::theme::sprite_display_scale;
use crate::theme::CursorTheme;
use crate::theme::DecodedCursorSprite;

// === Constants ===============================================================

thread_local! {
    static GLOBAL_CURSOR_SPRITES: RefCell<HashMap<CursorTheme, HashMap<&'static str, DecodedCursorSprite>>> =
        RefCell::new(HashMap::new());
    static CURRENT_CURSOR_THEME: RefCell<Option<CursorTheme>> = const { RefCell::new(None) };
    static HIDE_OS_CURSOR: RefCell<bool> = const { RefCell::new(false) };
    static CURSOR_SCALE: RefCell<f32> = const { RefCell::new(DEFAULT_CURSOR_SCALE) };
}

const DEFAULT_CURSOR_SCALE: f32 = 1.0;

// === Data Types ==============================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct TextureKey {
    theme: CursorTheme,
    icon_key: &'static str,
}

#[derive(Clone, Default)]
struct CursorTextureCache {
    textures: HashMap<TextureKey, egui::TextureHandle>,
}

// === Functions ===============================================================

fn current_cursor_scale() -> f32 {
    CURSOR_SCALE.with(|scale| *scale.borrow())
}

fn current_cursor_theme() -> Option<CursorTheme> {
    CURRENT_CURSOR_THEME.with(|theme| *theme.borrow())
}

fn get_cursor_sprite(theme: CursorTheme, icon: egui::CursorIcon) -> Option<DecodedCursorSprite> {
    GLOBAL_CURSOR_SPRITES.with(|global| {
        global
            .borrow()
            .get(&theme)
            .and_then(|theme_sprites| theme_sprites.get(cursor_icon_key(icon)))
            .cloned()
    })
}

/// Paint the themed cursor at the current pointer position, using whatever
/// cursor icon egui has set in its output this frame. Call this once at the
/// very end of your [`eframe::App::update`] implementation.
///
/// Because the icon is read straight from the frame's output, built-in cursors
/// (e.g. the resize cursor on a resizable panel's edge) are honored
/// automatically. Does nothing for [`CursorTheme::System`], leaving the OS to
/// draw the cursor.
pub fn paint_cursor(ctx: &egui::Context) -> bool {
    let Some(theme) = current_cursor_theme() else {
        return false;
    };
    if matches!(theme, CursorTheme::System) {
        return false;
    }

    let Some(pointer_pos) = ctx.input(|input| input.pointer.hover_pos()) else {
        return false;
    };

    let icon = ctx.output(|output| output.cursor_icon);

    // Hide the platform cursor so custom sprite painting is visible.
    ctx.output_mut(|output| output.cursor_icon = egui::CursorIcon::None);
    paint_custom_cursor(ctx, pointer_pos, icon)
}

pub fn paint_custom_cursor(ctx: &egui::Context, pointer_pos: egui::Pos2, icon: egui::CursorIcon) -> bool {
    let Some(theme) = current_cursor_theme() else {
        return false;
    };

    if matches!(theme, CursorTheme::System) {
        ctx.set_cursor_icon(icon);
        return true;
    }

    if icon == egui::CursorIcon::None {
        return false;
    }
    if should_hide_os_cursor() {
        ctx.set_cursor_icon(egui::CursorIcon::None);
    }

    let sprite = get_cursor_sprite(theme, icon).or_else(|| get_cursor_sprite(theme, egui::CursorIcon::Default));
    let Some(sprite) = sprite else {
        return false;
    };

    let icon_key = cursor_icon_key(icon);
    let texture_key = TextureKey { theme, icon_key };
    let cache_id = egui::Id::new("cursor_texture_cache");

    let cached = ctx.data_mut(|data| {
        data.get_temp::<CursorTextureCache>(cache_id)
            .and_then(|cache| cache.textures.get(&texture_key).cloned())
    });

    let texture = match cached {
        Some(texture) => texture,
        None => {
            // Load the texture OUTSIDE of any `data_mut` guard. `load_texture`
            // locks the egui context internally, so calling it while holding the
            // data lock would deadlock (re-entrant lock on the same RwLock).
            let handle = ctx.load_texture(
                format!("cursor::{theme:?}::{icon:?}"),
                egui::ColorImage::from_rgba_unmultiplied(
                    [sprite.width as usize, sprite.height as usize],
                    &sprite.pixels_rgba,
                ),
                egui::TextureOptions::LINEAR,
            );
            ctx.data_mut(|data| {
                let cache = data.get_temp_mut_or_insert_with::<CursorTextureCache>(cache_id, Default::default);
                cache.textures.insert(texture_key, handle.clone());
            });
            handle
        }
    };

    let resolved_scale =
        (current_cursor_scale() * sprite_display_scale(theme) / ctx.pixels_per_point()).max(f32::EPSILON);
    let size = egui::vec2(
        sprite.width as f32 * resolved_scale,
        sprite.height as f32 * resolved_scale,
    );
    let hot_spot = egui::vec2(sprite.xhot as f32 * resolved_scale, sprite.yhot as f32 * resolved_scale);

    // Paint on a dedicated top-most layer so the cursor is drawn above all
    // panels and widgets, regardless of where `paint_cursor` is called from.
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("egui_cursor_overlay"),
    ));
    painter.image(
        texture.id(),
        egui::Rect::from_min_size(pointer_pos - hot_spot, size),
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
    true
}

/// Set active cursor theme and lazy-load its sprites, rendered at the default
/// (`1.0`) scale.
pub fn set_cursor_theme(theme: CursorTheme) {
    set_cursor_theme_with_scale(theme, DEFAULT_CURSOR_SCALE);
}

/// Set active cursor theme and lazy-load its sprites, rendering them at the
/// given `scale`. A `scale` of `1.0` matches the theme's native sprite size;
/// larger values enlarge the cursor and smaller values shrink it. The scale can
/// be changed at any time by calling this again with the same theme.
pub fn set_cursor_theme_with_scale(theme: CursorTheme, scale: f32) {
    CURRENT_CURSOR_THEME.with(|current_theme| {
        *current_theme.borrow_mut() = Some(theme);
    });
    CURSOR_SCALE.with(|cursor_scale| {
        *cursor_scale.borrow_mut() = scale;
    });
    let hide_os_cursor = !matches!(theme, CursorTheme::System);
    HIDE_OS_CURSOR.with(|hide_cursor| {
        *hide_cursor.borrow_mut() = hide_os_cursor;
    });

    let already_loaded = GLOBAL_CURSOR_SPRITES.with(|global| global.borrow().contains_key(&theme));
    if already_loaded {
        return;
    }

    let sprites = load_sprites(theme);
    GLOBAL_CURSOR_SPRITES.with(|global| {
        global.borrow_mut().entry(theme).or_insert(sprites);
    });
}

fn should_hide_os_cursor() -> bool {
    HIDE_OS_CURSOR.with(|hide_cursor| *hide_cursor.borrow())
}
