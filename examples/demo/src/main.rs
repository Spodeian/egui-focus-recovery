//! Browser demo: controls that remove or disable themselves, with focus recovery switchable at
//! run time, so the difference is visible with the keyboard or a screen reader.

#[cfg(target_arch = "wasm32")]
use eframe::egui;
#[cfg(target_arch = "wasm32")]
use egui_focus_recovery::FocusRecoveryPlugin;

#[cfg(target_arch = "wasm32")]
struct App {
    dismissed: bool,
    submitted: bool,
    items: Vec<&'static str>,
}

#[cfg(target_arch = "wasm32")]
const ITEMS: [&str; 4] = ["Apples", "Bread", "Cheese", "Dates"];

#[cfg(target_arch = "wasm32")]
impl App {
    fn new() -> Self {
        Self {
            dismissed: false,
            submitted: false,
            items: ITEMS.to_vec(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("egui-focus-recovery demo");
            ui.label(
                "Tab to a control and press Enter or Space. When the control removes or \
                 disables itself, focus moves to the next one with recovery on, and is dropped \
                 (Tab restarts from the top) with it off.",
            );

            let mut on = FocusRecoveryPlugin::is_enabled(ui.ctx());
            if ui.checkbox(&mut on, "Focus recovery").changed() {
                FocusRecoveryPlugin::set_enabled(ui.ctx(), on);
            }
            ui.separator();

            if !self.dismissed && ui.button("Dismiss (removes itself)").clicked() {
                self.dismissed = true;
            }
            ui.add_enabled_ui(!self.submitted, |ui| {
                if ui.button("Submit (disables itself)").clicked() {
                    self.submitted = true;
                }
            });
            ui.separator();

            ui.label("Shopping list (each Delete removes its row):");
            let mut delete = None;
            for (i, item) in self.items.iter().enumerate() {
                // Stable ids per row, so deleting one does not hand its id (and focus) to the next
                // row by accident: only the plugin should move focus here.
                ui.push_id(item, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(*item);
                        if ui.button(format!("Delete {item}")).clicked() {
                            delete = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = delete {
                self.items.remove(i);
            }
            ui.separator();

            if ui.button("Reset").clicked() {
                *self = Self::new();
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!(
        "egui-focus-recovery-demo is browser-only (wasm32-unknown-unknown). \
         Run it with `trunk serve` in examples/demo."
    );
    std::process::exit(1);
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("the_canvas_id"))
            .expect("missing #the_canvas_id canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#the_canvas_id is not an HtmlCanvasElement");
        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    cc.egui_ctx
                        .add_plugin(egui_web_accesskit::WebAccessKitPlugin::new("the_canvas_id"));
                    cc.egui_ctx.add_plugin(FocusRecoveryPlugin::default());
                    Ok(Box::new(App::new()))
                }),
            )
            .await
            .expect("failed to start eframe");
    });
}
