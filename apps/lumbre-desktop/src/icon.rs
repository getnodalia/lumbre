//! Lumbre's icon: the three drawings of it, the one the person chose, and choosing another.
//!
//! The drawings, the saved choice and showing it in the dock come from `nodalia-app-icon`. Its own
//! Preferences control is for another version of egui, so the one here is drawn by Lumbre.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    self, vec2, ColorImage, IconData, Image, Sense, Stroke, StrokeKind, TextureHandle, Ui, ViewportCommand,
    ViewportId, WidgetInfo, WidgetType,
};
use nodalia_app_icon::{apps::LUMBRE, preference, show_in_system, texts, Style};

/// The interface is in English.
const LANGUAGE: &str = "en";
/// The side of each drawing, in points.
const SIDE: f32 = 72.0;

pub struct AppIcon {
    dir: PathBuf,
    style: Style,
    failed: bool,
    drawings: Vec<(Style, TextureHandle)>,
}

impl AppIcon {
    /// Reads the choice from Lumbre's configuration folder.
    pub fn load(dir: PathBuf) -> Self {
        let style = preference::style(Some(&dir));
        Self { dir, style, failed: false, drawings: Vec::new() }
    }

    /// The icon to open the window with. macOS takes the bundle's.
    pub fn window(&self) -> IconData {
        if cfg!(target_os = "macos") {
            IconData::default()
        } else {
            picture(self.style)
        }
    }

    /// Shows the choice in the dock and the app menu. Called once, when the window exists.
    pub fn start(&self) {
        if let Err(error) = show_in_system(&LUMBRE, self.style) {
            eprintln!("lumbre: the chosen icon could not be shown: {error}");
        }
    }

    fn choose(&mut self, ctx: &egui::Context, style: Style) {
        self.style = style;
        // Windows would only change the small icon this way; `show_in_system` changes both there.
        if cfg!(not(any(target_os = "macos", windows))) {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Icon(Some(Arc::new(picture(style)))));
        }
        let saved = preference::set_style(&self.dir, style);
        let shown = show_in_system(&LUMBRE, style);
        self.failed = saved.is_err() || shown.is_err();
    }

    /// The three drawings side by side with their names. A click saves the choice and shows it.
    pub fn ui(&mut self, ui: &mut Ui) {
        let words = texts(LANGUAGE);
        ui.strong(words.title);
        ui.add_space(8.0);
        if self.drawings.is_empty() {
            self.drawings = Style::ALL
                .into_iter()
                .map(|style| {
                    let icon = picture(style);
                    let size = [icon.width as usize, icon.height as usize];
                    let image = ColorImage::from_rgba_unmultiplied(size, &icon.rgba);
                    let name = format!("app-icon-{}", style.key());
                    (style, ui.ctx().load_texture(name, image, egui::TextureOptions::LINEAR))
                })
                .collect();
        }
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            for (style, drawing) in &self.drawings {
                let (name, on) = (words.style(*style), *style == self.style);
                ui.vertical(|ui| {
                    ui.set_width(SIDE);
                    let (rect, response) = ui.allocate_exact_size(vec2(SIDE, SIDE), Sense::click());
                    response.widget_info(|| {
                        WidgetInfo::selected(WidgetType::RadioButton, ui.is_enabled(), on, name)
                    });
                    Image::from_texture((drawing.id(), rect.size())).paint_at(ui, rect);
                    if on || response.hovered() || response.has_focus() {
                        let visuals = ui.visuals();
                        let color = if on { visuals.selection.bg_fill } else { visuals.weak_text_color() };
                        let ring = rect.expand(4.0);
                        ui.painter().rect_stroke(ring, 19.0, Stroke::new(2.0, color), StrokeKind::Middle);
                    }
                    ui.add_space(6.0);
                    ui.vertical_centered(|ui| ui.label(name));
                    if response.clicked() {
                        chosen = Some(*style);
                    }
                });
            }
        });
        if let Some(style) = chosen.filter(|style| *style != self.style || self.failed) {
            self.choose(ui.ctx(), style);
        }
        ui.add_space(6.0);
        if self.failed {
            ui.colored_label(ui.visuals().error_fg_color, words.failed);
        } else if cfg!(any(target_os = "macos", windows)) && self.style != Style::default() {
            ui.weak(words.closed);
        }
    }
}

/// A drawing, 256 pixels wide. Empty only if the crate's own file did not decode.
fn picture(style: Style) -> IconData {
    LUMBRE.pixels(style, 256).map_or_else(IconData::default, |pixels| {
        let side = pixels.side;
        IconData { rgba: pixels.rgba, width: side as u32, height: side as u32 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_on_another_drawing_saves_it() {
        let dir = std::env::temp_dir().join(format!("lumbre-icon-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let ctx = egui::Context::default();
        let mut icon = AppIcon::load(dir.clone());
        assert_eq!(icon.style, Style::default());
        let other = Style::ALL[1];
        // What the click does, without `show_in_system` finding a desktop entry to change.
        icon.choose(&ctx, other);
        assert_eq!(AppIcon::load(dir.clone()).style, other);
        assert_eq!(picture(other).width, 256);
        std::fs::remove_dir_all(&dir).expect("the scratch folder goes");
    }
}
