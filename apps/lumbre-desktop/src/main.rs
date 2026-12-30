//! Lumbre — the desktop assistant.
//!
//! This binary is only an interface: it holds no model and makes no decisions. Everything it
//! shows comes from the local daemon through `lumbre-api`, and when the daemon has nothing to
//! say (not running, no backend, no model) the interface says exactly that.

mod app;
mod capture;
mod i18n;
mod worker;

use nodalia_app_icon::{apps::LUMBRE, Chooser};
use nodalia_theme::for_egui::{apply_system, Appearance};
use nodalia_theme::Accent;

fn main() -> eframe::Result {
    let icon = Chooser::load(&LUMBRE, Some(lumbre_api::Paths::discover().config_dir));
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Lumbre")
            .with_app_id("com.nodalia.Lumbre")
            .with_inner_size([1040.0, 700.0])
            .with_min_inner_size([640.0, 420.0])
            .with_icon(icon.window_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Lumbre",
        options,
        Box::new(move |creation| {
            // Nodalia Arco draws the interface; egui's own faces stay behind it.
            use eframe::egui;
            let mut fonts = egui::FontDefinitions::default();
            nodalia_arco::install!(egui, fonts, UI);
            creation.egui_ctx.set_fonts(fonts);
            // Nodalia Design Language, following the system's light/dark preference. Lumbre's
            // ember accent is not in NDL yet, so it uses the default Nodalia accent for now.
            apply_system(
                &creation.egui_ctx,
                &Appearance { accent: Accent::Nodalia, ..Appearance::default() },
            );
            if let Err(error) = icon.install(&creation.egui_ctx) {
                eprintln!("lumbre: the chosen icon could not be shown: {error}");
            }
            Ok(Box::new(app::Lumbre::new(creation.egui_ctx.clone())))
        }),
    )
}
