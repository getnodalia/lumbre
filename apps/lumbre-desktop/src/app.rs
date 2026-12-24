use eframe::egui::{
    self, Align, Button, CentralPanel, Color32, ComboBox, Frame, Key, KeyboardShortcut, Layout, Modifiers,
    Panel, ProgressBar, RichText, ScrollArea, TextEdit, Ui,
};
use lumbre_api::{Answer, ModelInfo, Status};
use lumbre_resources::{Mode, Pressure, Reason, Verdict};

use crate::capture::Capture;
use crate::i18n::{self, tr, trf};
use crate::worker::{Bubble, Pull, State, Worker};

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Chat,
    Models,
    Privacy,
    Appearance,
}

pub struct Lumbre {
    worker: Worker,
    view: View,
    input: String,
    search: String,
    /// `None` is automatic selection.
    model: Option<String>,
    capture: Capture,
}

fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / f64::from(1u32 << 30))
}

fn mib(bytes: u64) -> String {
    format!("{:.0} MiB", bytes as f64 / f64::from(1u32 << 20))
}

fn reason_text(reason: &Reason) -> String {
    match reason {
        Reason::MemoryUnknown => tr("available memory could not be read").into(),
        Reason::MemoryPressureElevated => tr("the system is short of memory").into(),
        Reason::MemoryPressureCritical => tr("the system is critically short of memory").into(),
        Reason::RecentPressure => tr("a model was just unloaded because memory ran short").into(),
        Reason::OnBattery => tr("running on battery").into(),
        Reason::LowBattery { percent } => trf("battery at {percent} %", &[("percent", &percent.to_string())]),
        Reason::BusyProcess { name, cores } => {
            trf("`{name}` is using {cores} cores", &[("name", name), ("cores", &format!("{cores:.1}"))])
        }
        Reason::UserLimit { bytes } => trf("your limit of {size}", &[("size", &gib(*bytes))]),
        Reason::CgroupLimit { bytes } => {
            trf("the system limit of {size} for this session", &[("size", &gib(*bytes))])
        }
        Reason::SaverMode => tr("saver mode").into(),
    }
}

fn mode_text(mode: Mode) -> &'static str {
    match mode {
        Mode::Auto => tr("Automatic"),
        Mode::Performance => tr("Performance"),
        Mode::Saver => tr("Saver"),
    }
}

fn verdict_text(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Run => tr("run"),
        Verdict::Degrade => tr("use a smaller model"),
        Verdict::Defer => tr("wait"),
    }
}

fn reasons_text(reasons: &[Reason]) -> String {
    reasons.iter().map(reason_text).collect::<Vec<_>>().join("; ")
}

/// A framed block with the panel's border, used for messages and cards.
fn card(ui: &mut Ui, fill: Color32, add: impl FnOnce(&mut Ui)) {
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    Frame::new().fill(fill).stroke(stroke).corner_radius(6).inner_margin(10).show(ui, add);
}

impl Lumbre {
    pub fn new(ctx: egui::Context) -> Self {
        let view = match Capture::view().as_deref() {
            Some("models") => View::Models,
            Some("privacy") => View::Privacy,
            Some("appearance") => View::Appearance,
            _ => View::Chat,
        };
        Self {
            worker: Worker::start(ctx),
            view,
            input: String::new(),
            search: String::new(),
            model: None,
            capture: Capture::from_env(),
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, state: &State) {
        ui.add_space(4.0);
        ui.heading("Lumbre");
        ui.add_space(8.0);
        if ui.add_sized([ui.available_width(), 0.0], Button::new(tr("New conversation"))).clicked() {
            self.worker.new_conversation();
            self.view = View::Chat;
        }
        ui.add_space(6.0);
        let search = TextEdit::singleline(&mut self.search)
            .hint_text(tr("Search conversations"))
            .desired_width(f32::INFINITY);
        if ui.add(search).changed() {
            self.worker.set_query(&self.search);
        }
        ui.add_space(6.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if state.conversations.is_empty() {
                let empty = if self.search.trim().is_empty() {
                    tr("No conversations yet.")
                } else {
                    tr("Nothing matches.")
                };
                ui.weak(empty);
            }
            for conversation in &state.conversations {
                let selected =
                    state.conversation.as_deref() == Some(&conversation.id) && self.view == View::Chat;
                let response = ui.selectable_label(selected, &conversation.title);
                if let Some(snippet) = &conversation.snippet {
                    ui.weak(RichText::new(snippet).small());
                }
                if response.clicked() {
                    self.worker.open_conversation(conversation.id.clone());
                    self.view = View::Chat;
                }
                response.context_menu(|ui| {
                    if ui.button(tr("Delete conversation")).clicked() {
                        self.worker.delete_conversation(conversation.id.clone());
                        ui.close();
                    }
                });
            }
        });
    }

    /// The discreet indicator: what is loaded and what it costs, straight from the daemon.
    fn indicator(ui: &mut Ui, status: &Status) {
        let mut parts = Vec::new();
        match &status.loaded {
            Some(model) => parts.push(format!(
                "{} {} · {}",
                model.id,
                model.quant,
                model.memory_bytes.map_or_else(|| tr("memory unknown").into(), gib)
            )),
            None => parts.push(tr("no model loaded").into()),
        }
        match status.snapshot.memory.pressure {
            Pressure::Elevated => parts.push(tr("memory pressure").into()),
            Pressure::Critical => parts.push(tr("critical memory pressure").into()),
            Pressure::Normal | Pressure::Unknown => {}
        }
        if let Some(rss) = status.snapshot.self_rss_bytes {
            parts.push(trf("daemon {size}", &[("size", &mib(rss))]));
        }
        let because = if status.budget.reasons.is_empty() {
            tr("No limits apply.").into()
        } else {
            trf("Because: {reasons}", &[("reasons", &reasons_text(&status.budget.reasons))])
        };
        let hover = [
            trf("Mode: {mode}", &[("mode", mode_text(status.mode))]),
            trf(
                "Memory available: {available} of {total}",
                &[
                    ("available", &gib(status.snapshot.memory.available_bytes)),
                    ("total", &gib(status.snapshot.memory.total_bytes)),
                ],
            ),
            trf(
                "Budget for a model: {size} ({verdict})",
                &[
                    ("size", &gib(status.budget.model_bytes)),
                    ("verdict", verdict_text(status.budget.verdict)),
                ],
            ),
            because,
        ]
        .join("\n");
        ui.weak(RichText::new(parts.join("   ·   ")).small()).on_hover_text(hover);
    }

    fn top_bar(&mut self, ui: &mut Ui, state: &State) {
        ui.horizontal(|ui| {
            // The icon's own words, in every language of the suite.
            let app_icon = nodalia_app_icon::texts(i18n::code()).title;
            for (view, label) in [
                (View::Chat, tr("Chat")),
                (View::Models, tr("Models")),
                (View::Privacy, tr("Privacy")),
                (View::Appearance, app_icon),
            ] {
                if ui.selectable_label(self.view == view, label).clicked() {
                    self.view = view;
                    self.worker.refresh();
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(Ok(status)) = &state.status {
                    Self::indicator(ui, status);
                }
            });
        });
    }

    fn unanswered(&mut self, ui: &mut Ui, answer: &Answer) {
        let warn = ui.visuals().warn_fg_color;
        match answer {
            Answer::Deferred { reasons, retry_after_secs } => {
                ui.colored_label(warn, tr("Not answered: nothing was loaded, to leave the computer to you."));
                ui.label(trf("Why: {reasons}.", &[("reasons", &reasons_text(reasons))]));
                if let Some(secs) = retry_after_secs {
                    ui.label(trf("Try again in about {secs} s.", &[("secs", &secs.to_string())]));
                }
            }
            Answer::NoModel { detail, suggestion, budget_bytes, .. } => {
                ui.colored_label(warn, tr("Not answered: no installed model fits right now."));
                ui.label(trf(
                    "{detail} (budget {size}).",
                    &[("detail", detail), ("size", &gib(*budget_bytes))],
                ));
                if suggestion.is_some() && ui.button(tr("Open Models")).clicked() {
                    self.view = View::Models;
                    self.worker.refresh();
                }
            }
            Answer::BackendMissing { detail } => {
                ui.colored_label(warn, tr("Not answered: the inference backend is missing."));
                ui.label(detail);
            }
            Answer::Error { message } => {
                ui.colored_label(ui.visuals().error_fg_color, tr("Not answered: the request failed."));
                ui.label(message);
            }
            Answer::Tool { .. } | Answer::Model { .. } => {}
        }
    }

    fn chat(&mut self, ui: &mut Ui, state: &State) {
        let busy = state.streaming.is_some();
        Panel::bottom("composer").show_separator_line(false).show(ui, |ui| {
            ui.add_space(6.0);
            let installed: Vec<String> = state
                .models
                .iter()
                .flat_map(|model| {
                    model
                        .variants
                        .iter()
                        .filter(|variant| variant.installed)
                        .map(move |variant| format!("{}:{}", model.id, variant.quant))
                })
                .collect();
            ui.horizontal(|ui| {
                ui.weak(tr("Model"));
                ComboBox::from_id_salt("model")
                    .selected_text(self.model.clone().unwrap_or_else(|| tr("Automatic").into()))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.model, None, tr("Automatic"));
                        for name in &installed {
                            ui.selectable_value(&mut self.model, Some(name.clone()), name);
                        }
                    });
                if installed.is_empty() {
                    ui.weak(tr("(no model installed; tools still answer)"));
                }
                if let Some(phase) = &state.phase {
                    ui.spinner();
                    ui.weak(phase);
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let send_width = 72.0;
                let editor = TextEdit::multiline(&mut self.input)
                    .hint_text(tr("Ask something. Enter sends, Shift+Enter adds a line."))
                    .desired_rows(2)
                    .desired_width(ui.available_width() - send_width - ui.spacing().item_spacing.x)
                    .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter));
                let response = ui.add(editor);
                let enter = response.has_focus()
                    && ui.input(|input| input.key_pressed(Key::Enter) && !input.modifiers.shift);
                let clicked = if busy {
                    if ui.add_sized([send_width, 32.0], Button::new(tr("Stop"))).clicked() {
                        self.worker.stop_generation();
                    }
                    false
                } else {
                    ui.add_enabled_ui(state.daemon_running, |ui| {
                        ui.add_sized([send_width, 32.0], Button::new(tr("Send"))).clicked()
                    })
                    .inner
                };
                if (enter || clicked) && !busy && state.daemon_running && !self.input.trim().is_empty() {
                    self.worker.send(std::mem::take(&mut self.input).trim().to_owned(), self.model.clone());
                    response.request_focus();
                }
            });
            ui.add_space(8.0);
        });

        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
                if state.bubbles.is_empty() && !busy {
                    ui.add_space(24.0);
                    ui.weak(tr(
                        "Ask for the time, a sum or a file and a tool answers at once, with no model.",
                    ));
                    ui.weak(tr(
                        "Anything else is routed to the smallest installed model that can handle it.",
                    ));
                }
                let own = ui.visuals().selection.bg_fill.gamma_multiply(0.25);
                let other = ui.visuals().faint_bg_color;
                for bubble in &state.bubbles {
                    match bubble {
                        Bubble::User(text) => {
                            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                ui.set_max_width(ui.available_width() * 0.8);
                                card(ui, own, |ui| {
                                    ui.label(text);
                                });
                            });
                        }
                        Bubble::Assistant { text, via } => {
                            card(ui, other, |ui| {
                                ui.label(text);
                                if !via.is_empty() {
                                    ui.weak(RichText::new(via).small());
                                }
                            });
                        }
                        Bubble::Unanswered(answer) => card(ui, other, |ui| self.unanswered(ui, answer)),
                    }
                    ui.add_space(6.0);
                }
                if let Some(partial) = state.streaming.as_ref().filter(|partial| !partial.is_empty()) {
                    card(ui, other, |ui| {
                        ui.label(partial);
                    });
                }
            });
        });
    }

    fn model_card(&mut self, ui: &mut Ui, state: &State, model: &ModelInfo) {
        card(ui, ui.visuals().faint_bg_color, |ui| {
            ui.horizontal(|ui| {
                ui.strong(&model.name);
                ui.weak(trf(
                    "{tier} · {parameters} parameters · {publisher}",
                    &[
                        ("tier", model.tier.as_str()),
                        ("parameters", &model.parameters),
                        ("publisher", &model.publisher),
                    ],
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.hyperlink_to(&model.license, &model.license_url);
                    ui.hyperlink_to(tr("model card"), &model.upstream);
                });
            });
            ui.add_space(4.0);
            for variant in &model.variants {
                let key = (model.id.clone(), variant.quant.clone());
                ui.horizontal(|ui| {
                    ui.monospace(format!("{:<7}", variant.quant));
                    ui.label(trf("{size} on disk", &[("size", &gib(variant.size_bytes))]));
                    ui.weak(trf("≈ {size} in memory", &[("size", &gib(variant.estimated_ram_bytes))])).on_hover_text(
                        tr("Estimated from the file size and the configured context; not yet a measurement."),
                    );
                    if !variant.fits_budget {
                        ui.colored_label(ui.visuals().warn_fg_color, tr("does not fit right now"));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match state.pulls.get(&key) {
                        Some(Pull::Running { done_bytes, total_bytes }) => {
                            let fraction = if *total_bytes == 0 {
                                0.0
                            } else {
                                *done_bytes as f32 / *total_bytes as f32
                            };
                            ui.add(ProgressBar::new(fraction).desired_width(180.0).text(format!(
                                "{} / {}",
                                gib(*done_bytes),
                                gib(*total_bytes)
                            )));
                        }
                        Some(Pull::Failed(message)) => {
                            if ui.small_button(tr("Dismiss")).clicked() {
                                self.worker.dismiss_pull(&key);
                            }
                            ui.colored_label(ui.visuals().error_fg_color, message);
                        }
                        None if variant.installed => {
                            if ui.button(tr("Remove")).clicked() {
                                self.worker.remove_model(key.0.clone(), key.1.clone());
                            }
                            ui.weak(tr("installed"));
                        }
                        None => {
                            let download = ui.button(tr("Download")).on_hover_text(format!(
                                "{}\n{}",
                                trf(
                                    "Downloads {size} from the address below and checks its SHA-256 before installing.",
                                    &[("size", &gib(variant.size_bytes))],
                                ),
                                variant.download_url
                            ));
                            if download.clicked() {
                                self.worker.pull(key.0.clone(), key.1.clone());
                            }
                        }
                    });
                });
            }
        });
    }

    fn models(&mut self, ui: &mut Ui, state: &State) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if let Some(Ok(status)) = &state.status {
                ui.label(trf(
                    "Right now a model may use up to {budget} ({available} of {total} memory available).",
                    &[
                        ("budget", &gib(status.budget.model_bytes)),
                        ("available", &gib(status.snapshot.memory.available_bytes)),
                        ("total", &gib(status.snapshot.memory.total_bytes)),
                    ],
                ));
                if status.budget.verdict != Verdict::Run || !status.budget.reasons.is_empty() {
                    ui.weak(trf("Limited because: {reasons}.", &[("reasons", &reasons_text(&status.budget.reasons))]));
                }
                if !status.backend.available {
                    ui.colored_label(ui.visuals().warn_fg_color, status.backend.detail.clone().unwrap_or_default());
                }
                if let Some(model) = &status.loaded {
                    ui.horizontal(|ui| {
                        ui.label(trf(
                            "Loaded: {model} {quant} — idle {secs} s.",
                            &[
                                ("model", &model.id),
                                ("quant", &model.quant),
                                ("secs", &model.idle_secs.to_string()),
                            ],
                        ));
                        if ui.small_button(tr("Unload now")).clicked() {
                            self.worker.unload();
                        }
                    });
                }
                ui.add_space(8.0);
            }
            ui.weak(tr("Open-weight models. Nothing is downloaded until you press Download; files go to the Lumbre data folder."));
            ui.add_space(8.0);
            for model in &state.models {
                self.model_card(ui, state, model);
                ui.add_space(6.0);
            }
        });
    }

    fn privacy(&self, ui: &mut Ui, state: &State) {
        let paths = &self.worker.paths;
        let token = paths.token_file().display().to_string();
        let conversations = paths.conversations_dir().display().to_string();
        let models = paths.models_dir().display().to_string();
        let config = paths.config_file().display().to_string();
        let facts = [
            (tr("Where it runs"), tr("On this computer. There is no account, no telemetry and no cloud service.").to_owned()),
            (tr("Network"), tr("Lumbre only connects to the internet to download a model you asked for, from the address shown on the Download button.").to_owned()),
            (tr("Local API"), trf("Loopback only, protected by a token only your user can read: {path}", &[("path", &token)])),
            (tr("Conversations"), trf("Plain JSON files in {path}", &[("path", &conversations)])),
            (tr("Models"), trf("Stored in {path}", &[("path", &models)])),
            (tr("Files"), trf("File search reads file names only, and only in the folders listed under `search_roots` in {path}. None are configured by default.", &[("path", &config)])),
        ];
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (title, body) in facts {
                ui.strong(title);
                ui.label(body);
                ui.add_space(10.0);
            }
            if let Some(Ok(status)) = &state.status {
                ui.strong(tr("Daemon"));
                ui.label(trf(
                    "Lumbre {version} · API {api} · up {secs} s",
                    &[
                        ("version", &status.version),
                        ("api", &status.api.to_string()),
                        ("secs", &status.uptime_secs.to_string()),
                    ],
                ));
            }
        });
    }

    fn offline(&self, ui: &mut Ui, state: &State) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.heading(tr("The Lumbre daemon is not running"));
            ui.add_space(6.0);
            if let Some(Err(error)) = &state.status {
                ui.weak(error);
            }
            ui.add_space(12.0);
            if ui.button(tr("Start it")).clicked() {
                self.worker.start_daemon();
            }
            ui.add_space(6.0);
            ui.weak(tr(
                "It uses a few megabytes while idle and loads a model only when a request needs one.",
            ));
        });
    }
}

impl eframe::App for Lumbre {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let state = self.worker.state();
        self.capture.tick(ui.ctx());
        // A capture of the chat view shows the latest stored conversation rather than an empty one.
        if self.capture.wants_conversation() && self.view == View::Chat {
            if let Some(latest) = state.conversations.first() {
                self.worker.open_conversation(latest.id.clone());
                self.capture.conversation_opened();
            }
        }

        Panel::left("conversations")
            .default_size(230.0)
            .min_size(180.0)
            .show(ui, |ui| self.sidebar(ui, &state));
        Panel::top("views").show(ui, |ui| {
            ui.add_space(4.0);
            self.top_bar(ui, &state);
            ui.add_space(4.0);
        });
        if let Some(error) = &state.error {
            Panel::top("error").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                    if ui.small_button(tr("Dismiss")).clicked() {
                        self.worker.dismiss_error();
                    }
                });
            });
        }
        CentralPanel::default().show(ui, |ui| match (state.daemon_running, self.view) {
            (_, View::Appearance) => {
                ui.heading(nodalia_app_icon::texts(i18n::code()).title);
                ui.add_space(8.0);
                nodalia_app_icon::preferences(ui, i18n::code());
            }
            (false, View::Privacy) => self.privacy(ui, &state),
            (false, _) => self.offline(ui, &state),
            (true, View::Chat) => self.chat(ui, &state),
            (true, View::Models) => self.models(ui, &state),
            (true, View::Privacy) => self.privacy(ui, &state),
        });
    }
}
