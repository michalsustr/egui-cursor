use eframe::egui;

const SQUARE_SIZE: f32 = 50.0;

#[derive(Default)]
struct DragSquareDemo {
    square_center: egui::Pos2,
}

impl eframe::App for DragSquareDemo {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        egui::CentralPanel::default().show(ctx, |ui| {
            let available = ui.available_rect_before_wrap();

            // Make the full panel interactive so we keep receiving pointer hover input.
            ui.allocate_rect(available, egui::Sense::hover());

            if let Some(cursor) = ctx.input(|i| i.pointer.hover_pos()) {
                self.square_center = cursor;
                ctx.request_repaint();
            }

            ui.painter().rect_filled(
                egui::Rect::from_center_size(self.square_center, egui::Vec2::splat(SQUARE_SIZE)),
                4.0,
                egui::Color32::GREEN,
            );
        });
    }
}

fn build_app(
    _cc: &eframe::CreationContext<'_>,
) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(Box::new(DragSquareDemo::default()))
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 480.0])
            .with_title("egui drag square demo"),
        ..Default::default()
    };

    eframe::run_native(
        "egui drag square demo",
        options,
        Box::new(build_app),
    )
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