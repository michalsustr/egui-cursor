// === Imports =================================================================

use eframe::egui;
use egui_cursor::paint_cursor;
use egui_cursor::set_cursor_theme_with_scale;
use egui_cursor::CursorTheme;

// === Data Types ==============================================================

struct FollowCursorDemo {
    square_center: egui::Pos2,
    cursor_theme: CursorTheme,
    cursor_icon: egui::CursorIcon,
    cursor_scale: f32,
}

// === Impl Blocks =============================================================

impl FollowCursorDemo {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let cursor_theme = CursorTheme::default();
        let cursor_scale = 1.0;
        set_cursor_theme_with_scale(cursor_theme, cursor_scale);
        Self {
            square_center: egui::Pos2::ZERO,
            cursor_theme,
            cursor_icon: egui::CursorIcon::Default,
            cursor_scale,
        }
    }

    #[rustfmt::skip]
    fn theme_choices(&mut self, ui: &mut egui::Ui) {
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::System, "System");
        #[cfg(feature = "cursor-theme-aosp")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::Aosp, "AOSP (vector)");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneBlack, "OpenZone Black");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneBlackSlim,  "OpenZone Black Slim");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneWhite, "OpenZone White");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneWhiteSlim, "OpenZone White Slim");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneIce, "OpenZone Ice");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneIceSlim, "OpenZone Ice Slim");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneFire, "OpenZone Fire");
        #[cfg(feature = "cursor-theme-openzone")]
        ui.selectable_value(&mut self.cursor_theme, CursorTheme::OpenZoneFireSlim, "OpenZone Fire Slim");
    }

    fn render_controls(&mut self, ui: &mut egui::Ui) {
        let previous_theme = self.cursor_theme;
        let previous_scale = self.cursor_scale;

        ui.horizontal(|ui| {
            ui.label("Theme");
            egui::ComboBox::from_id_salt("theme_select")
                .selected_text(format!("{:?}", self.cursor_theme))
                .show_ui(ui, |ui| self.theme_choices(ui));
            ui.separator();

            ui.label("Cursor");
            egui::ComboBox::from_id_salt("cursor_select")
                .selected_text(format!("{:?}", self.cursor_icon))
                .show_ui(ui, |ui| {
                    for icon in egui::CursorIcon::ALL {
                        ui.selectable_value(&mut self.cursor_icon, icon, format!("{icon:?}"));
                    }
                });
            ui.separator();

            // The System theme uses the OS cursor, which we can't scale, so
            // lock the slider to 1.0 and disable it.
            let scaling_enabled = !matches!(self.cursor_theme, CursorTheme::System);
            if !scaling_enabled {
                self.cursor_scale = 1.0;
            }

            ui.label("Scale");
            ui.add_enabled(
                scaling_enabled,
                egui::Slider::new(&mut self.cursor_scale, 0.2..=4.0)
                    .step_by(0.1)
                    .fixed_decimals(1),
            );
            if !scaling_enabled {
                ui.weak("(disabled for System theme)");
            }
        });

        if self.cursor_theme != previous_theme || self.cursor_scale != previous_scale {
            set_cursor_theme_with_scale(self.cursor_theme, self.cursor_scale);
        }
    }

    /// Lay out the central area, follow the pointer with the square, and draw
    /// it. Returns whether the pointer falls inside the central panel's visible
    /// content area.
    fn render_square(&mut self, ui: &mut egui::Ui) -> bool {
        let available = ui.available_rect_before_wrap();

        // Make the full panel interactive so we keep receiving pointer hover input.
        ui.allocate_rect(available, egui::Sense::hover());

        let pointer_pos = ui.ctx().input(|i| i.pointer.hover_pos());

        // Only treat the pointer as "ours" when it is within the central
        // panel's visible content area. Outside of it (e.g. over the
        // resizable top panel or its resize handle) we leave egui's
        // built-in cursors untouched.
        let pointer_in_central = pointer_pos.is_some_and(|pos| available.contains(pos));

        if let Some(cursor) = pointer_pos {
            if pointer_in_central {
                self.square_center = cursor;
            }
        }

        ui.painter().rect_filled(
            egui::Rect::from_center_size(self.square_center, egui::Vec2::splat(50.0)),
            4.0,
            egui::Color32::GREEN,
        );
        self.render_motivation(ui, available);

        pointer_in_central
    }

    fn render_motivation(&self, ui: &egui::Ui, available: egui::Rect) {
        let mut text_format = egui::TextFormat {
            font_id: egui::TextStyle::Body.resolve(ui.style()),
            color: ui.visuals().text_color(),
            ..Default::default()
        };
        text_format.font_id.size *= 1.25;
        text_format.line_height = Some(text_format.font_id.size * 1.35);

        let mut job = egui::text::LayoutJob::default();
        job.halign = egui::Align::Min;
        job.wrap.max_width = available.width() * 0.9;
        const MOTIVATION_TEXT: &str = concat!(
            "Getting ~zero input-to-display latency on a 120 Hz screen is hard\n",
            "due to different rendering paths of OS vs egui app.\n\n",
            "This can be seen by screen-capture of moving the mouse\n",
            "and desyncing of rectangle and cursor position.\n\n",
            "This crate allows you to seamlessly render cursor yourself\n",
            "to have perfect sync.\n\n",
            "All you need to do is add `paint_cursor` at the end of your\n",
            "`eframe::App::update` implementation."
        );
        job.append(MOTIVATION_TEXT, 0.0, text_format);

        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        // Center the text block in the available area while keeping the text
        // itself left-aligned.
        let text_pos = available.center() - 0.5 * galley.size();
        ui.painter().galley(text_pos, galley, ui.visuals().text_color());
    }
}

// === Trait Implementations ===================================================

impl eframe::App for FollowCursorDemo {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        egui::TopBottomPanel::top("controls_panel")
            .resizable(true)
            .show(ctx, |ui| {
                ui.add_space(3.0);
                self.render_controls(ui);
                ui.add_space(3.0);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let pointer_in_central = self.render_square(ui);

            // Override the cursor with the selected icon only inside the central
            // area, and only when a built-in widget hasn't already requested one
            // (e.g. the panel resize cursor). This keeps the override logic while
            // letting `paint_cursor` simply render whatever icon is set.
            if pointer_in_central && ui.ctx().output(|output| output.cursor_icon) == egui::CursorIcon::Default {
                ui.ctx().set_cursor_icon(self.cursor_icon);
            }
        });

        paint_cursor(ctx);
    }
}

// === Functions ===============================================================

fn build_app(
    cc: &eframe::CreationContext<'_>,
) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(Box::new(FollowCursorDemo::new(cc)))
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("egui drag square demo"),
        ..Default::default()
    };

    eframe::run_native("egui drag square demo", options, Box::new(build_app))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast;

    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("app"))
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("missing <canvas id=\"app\"> element");

        let web_options = eframe::WebOptions::default();
        eframe::WebRunner::new()
            .start(canvas, web_options, Box::new(build_app))
            .await
            .expect("failed to start web runner");
    });
}
