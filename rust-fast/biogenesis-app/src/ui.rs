//! The window's user interface, laid out like the Java program's: a menu bar (Game, Global
//! actions, World, Speed, Help), a toolbar for the selected organism, a status bar, and the
//! Statistics, Parameters and New world windows.
use crate::sim_thread::{Cmd, Frame, HistoryPoint, Instance, Stats};
use biogenesis_core::sim::{Settings, Sim};
use biogenesis_core::tools::{OrganismInfo, GAS_NAMES};
use egui_macroquad::egui;
use macroquad::prelude::{is_key_down, is_key_pressed, KeyCode};
use std::collections::BTreeMap;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Instant;

const LIMITS: [Option<f64>; 7] = [None, Some(500.0), Some(250.0), Some(120.0), Some(60.0), Some(30.0), Some(10.0)];

pub struct ContextMenu {
    pub screen: (f32, f32),
    pub world: (i32, i32),
}

#[derive(Clone, Copy, PartialEq)]
enum Graph {
    Population,
    Clades,
    Gas(usize),
}

pub struct App {
    pub stats: Stats,
    pub selected: Option<OrganismInfo>,
    history: Arc<Vec<HistoryPoint>>,
    log: Vec<String>,
    last_message: Option<(String, Instant)>,
    clipboard: Option<String>,

    pub paused: bool,
    pub render: bool,
    pub follow: bool,
    pub fit_requested: bool,
    pub quit: bool,
    pub pointer_on_ui: bool,
    pub keyboard_on_ui: bool,
    pub top_height: f32,
    pub bottom_height: f32,
    pub mouse_world: (i32, i32),
    pub context_menu: Option<ContextMenu>,

    settings: Settings,
    cores: usize,
    limit: usize,
    world_file: Option<std::path::PathBuf>,

    show_new: bool,
    new_world: Settings,
    new_random_seed: bool,
    show_stats: bool,
    graph: Graph,
    show_params: bool,
    param_tab: usize,
    param_filter: String,
    /// Parameter values as text: the defaults, and what the user typed and has not applied.
    param_defaults: BTreeMap<&'static str, String>,
    param_edits: BTreeMap<&'static str, String>,
    show_log: bool,
    show_controls: bool,
    show_about: bool,
}

const PARAM_TABS: [&str; 6] = ["General", "World", "Organisms", "Metabolism", "Genes", "Other"];

/// Which tab of the Parameters window a parameter belongs to (like the Java dialog's tabs).
fn param_tab(name: &str) -> usize {
    let world = name.starts_with("WORLD_")
        || name.starts_with("INITIAL_O2")
        || name.starts_with("INITIAL_C")
        || name.starts_with("INITIAL_N")
        || name.starts_with("INITIAL_DETRITUS")
        || name.ends_with("_TO_CO2_DIVISOR")
        || name.ends_with("_TO_CH4_DIVISOR")
        || name == "RUBBING"
        || name == "ELASTICITY";
    if world {
        1
    } else if name.ends_with("_PROB") {
        4
    } else if name.contains("ENERGY")
        || name.contains("OBTAINED")
        || name.contains("SUBS")
        || name.contains("COST")
        || name.ends_with("_DIVISOR")
        || name == "HEALING"
        || name == "IMMUNE_SYSTEM"
        || name.contains("SHIELD")
        || name.contains("DELAY")
    {
        3
    } else if name.contains("AGE")
        || name.contains("MUTATION")
        || name.contains("CLONE")
        || name.contains("COMPLEXITY")
        || name.starts_with("INITIAL_")
        || name.contains("VEL")
        || name.contains("ROT")
        || name.contains("HOX")
    {
        2
    } else if name == "THREAD_COUNT" || name == "DELAY" || name.starts_with("AUTO") || name.contains("BACKUP") {
        0
    } else {
        5
    }
}

/// Parameters of the Java window and network code that mean nothing here.
fn param_hidden(name: &str) -> bool {
    name.starts_with("WINDOW_")
        || name.contains("PORT")
        || name.contains("CONNECTION")
        || name.contains("HARDWARE")
        || name == "THREAD_COUNT"
        || name == "DELAY"
        || name.starts_with("STATUS_BAR")
        || name.contains("VECTOR_SIZE")
}

impl App {
    pub fn new(settings: Settings, cores: usize) -> App {
        let mut param_defaults = BTreeMap::new();
        for (name, _) in Sim::parameters() {
            if let Some(v) = Sim::parameter(name) {
                param_defaults.insert(*name, v);
            }
        }
        App {
            stats: Stats::default(),
            selected: None,
            history: Arc::new(Vec::new()),
            log: Vec::new(),
            last_message: None,
            clipboard: None,
            paused: false,
            render: true,
            follow: false,
            fit_requested: false,
            quit: false,
            pointer_on_ui: false,
            keyboard_on_ui: false,
            top_height: 24.0,
            bottom_height: 24.0,
            mouse_world: (0, 0),
            context_menu: None,
            new_world: settings.clone(),
            settings,
            cores,
            limit: 0,
            world_file: None,
            show_new: false,
            new_random_seed: true,
            show_stats: false,
            graph: Graph::Population,
            show_params: false,
            param_tab: 1,
            param_filter: String::new(),
            param_defaults,
            param_edits: BTreeMap::new(),
            show_log: false,
            show_controls: false,
            show_about: false,
        }
    }

    /// Takes what a finished frame brought; returns its instance buffer for reuse.
    pub fn take_frame(&mut self, f: Frame) -> Vec<Instance> {
        self.stats = f.stats;
        self.selected = f.selected;
        self.history = f.history;
        if let Some(c) = f.copied {
            self.clipboard = Some(c);
        }
        for m in f.messages {
            self.last_message = Some((m.clone(), Instant::now()));
            self.log.push(m);
        }
        if self.log.len() > 500 {
            self.log.drain(..250);
        }
        if self.selected.is_none() {
            self.follow = false;
        }
        f.instances
    }

    fn toggle_pause(&mut self, tx: &Sender<Cmd>) {
        self.paused = !self.paused;
        let _ = tx.send(Cmd::Pause(self.paused));
    }
    fn toggle_render(&mut self, tx: &Sender<Cmd>) {
        self.render = !self.render;
        let _ = tx.send(Cmd::Render(self.render));
    }
    fn set_threads(&mut self, n: usize, tx: &Sender<Cmd>) {
        self.settings.threads = n;
        let _ = tx.send(Cmd::Threads(n));
    }
    fn set_limit(&mut self, i: usize, tx: &Sender<Cmd>) {
        self.limit = i;
        let _ = tx.send(Cmd::Limit(LIMITS[i]));
    }
    fn open_world(&mut self, tx: &Sender<Cmd>) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Biogenesis world", &["bgrw"]).pick_file() {
            self.world_file = Some(p.clone());
            let _ = tx.send(Cmd::Load(p));
        }
    }
    fn save_world(&mut self, ask: bool, tx: &Sender<Cmd>) {
        let path = match (&self.world_file, ask) {
            (Some(p), false) => Some(p.clone()),
            _ => rfd::FileDialog::new().add_filter("Biogenesis world", &["bgrw"]).set_file_name("world.bgrw").save_file(),
        };
        if let Some(p) = path {
            self.world_file = Some(p.clone());
            let _ = tx.send(Cmd::Save(p));
        }
    }
    fn export_selected(&mut self, tx: &Sender<Cmd>) {
        if let Some(p) =
            rfd::FileDialog::new().add_filter("Biogenesis organism", &["bgg"]).set_file_name("organism.bgg").save_file()
        {
            let _ = tx.send(Cmd::ExportSelected(p));
        }
    }
    fn import_at(&mut self, at: (i32, i32), tx: &Sender<Cmd>) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Biogenesis organism", &["bgg"]).pick_file() {
            let _ = tx.send(Cmd::Import(at.0, at.1, p));
        }
    }
    fn paste_at(&mut self, at: (i32, i32), tx: &Sender<Cmd>) {
        let text = self.clipboard.clone().or_else(macroquad::miniquad::window::clipboard_get);
        match text {
            Some(t) if t.contains("<genetic_code") => {
                let _ = tx.send(Cmd::Paste(t, at.0, at.1));
            }
            _ => self.last_message = Some(("Nothing to paste: copy an organism first".into(), Instant::now())),
        }
    }
    fn open_new_world(&mut self) {
        self.new_world = self.settings.clone();
        self.show_new = true;
    }

    /// Keyboard shortcuts (when no text field has the keyboard).
    pub fn keys(&mut self, tx: &Sender<Cmd>) {
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if ctrl {
            if is_key_pressed(KeyCode::O) {
                self.open_world(tx);
            }
            if is_key_pressed(KeyCode::S) {
                self.save_world(false, tx);
            }
            if is_key_pressed(KeyCode::C) {
                let _ = tx.send(Cmd::Copy);
            }
            if is_key_pressed(KeyCode::V) {
                self.paste_at(self.mouse_world, tx);
            }
            return;
        }
        if is_key_pressed(KeyCode::Space) {
            self.toggle_pause(tx);
        }
        if is_key_pressed(KeyCode::Period) {
            let _ = tx.send(Cmd::Step);
        }
        if is_key_pressed(KeyCode::R) {
            self.toggle_render(tx);
        }
        if is_key_pressed(KeyCode::N) {
            self.open_new_world();
        }
        if is_key_pressed(KeyCode::P) {
            let n = if self.stats.threads == 1 { self.cores } else { 1 };
            self.set_threads(n, tx);
        }
        if is_key_pressed(KeyCode::F) && self.selected.is_some() {
            self.follow = !self.follow;
        }
        if is_key_pressed(KeyCode::Home) || is_key_pressed(KeyCode::Key0) {
            self.fit_requested = true;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.context_menu = None;
            let _ = tx.send(Cmd::Deselect);
        }
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            self.set_limit(self.limit.saturating_sub(1), tx);
        }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            self.set_limit((self.limit + 1).min(LIMITS.len() - 1), tx);
        }
        if is_key_pressed(KeyCode::Delete) {
            let _ = tx.send(Cmd::Kill);
        }
    }

    pub fn ui(&mut self, ctx: &egui::Context, tx: &Sender<Cmd>) {
        self.menu_bar(ctx, tx);
        self.bottom_panels(ctx, tx);
        self.context_menu_ui(ctx, tx);
        self.new_world_window(ctx, tx);
        self.statistics_window(ctx);
        self.parameters_window(ctx, tx);
        self.small_windows(ctx);
        self.pointer_on_ui = ctx.is_pointer_over_area() || ctx.wants_pointer_input();
        self.keyboard_on_ui = ctx.wants_keyboard_input();
    }

    fn menu_bar(&mut self, ctx: &egui::Context, tx: &Sender<Cmd>) {
        let panel = egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("Game", |ui| {
                    if ui.button("New world...   N").clicked() {
                        self.open_new_world();
                        ui.close_menu();
                    }
                    if ui.button(if self.paused { "Start   Space" } else { "Stop   Space" }).clicked() {
                        self.toggle_pause(tx);
                        ui.close_menu();
                    }
                    if ui.button("One frame   .").clicked() {
                        let _ = tx.send(Cmd::Step);
                    }
                    ui.separator();
                    if ui.button("Open world...   Ctrl+O").clicked() {
                        ui.close_menu();
                        self.open_world(tx);
                    }
                    if ui.button("Save world   Ctrl+S").clicked() {
                        ui.close_menu();
                        self.save_world(false, tx);
                    }
                    if ui.button("Save world as...").clicked() {
                        ui.close_menu();
                        self.save_world(true, tx);
                    }
                    ui.separator();
                    if ui.button("Quit").clicked() {
                        self.quit = true;
                    }
                });
                ui.menu_button("Global actions", |ui| {
                    // Java's order: CO2, CO, CH4, detritus, N2, NH3.
                    for (g, label) in [(1, "CO2"), (3, "CO"), (2, "CH4"), (4, "detritus"), (5, "N2"), (6, "NH3")] {
                        if ui.button(format!("Increase {label}")).clicked() {
                            let _ = tx.send(Cmd::ChangeGas(g, true));
                        }
                        if ui.button(format!("Decrease {label}")).clicked() {
                            let _ = tx.send(Cmd::ChangeGas(g, false));
                        }
                    }
                    ui.separator();
                    if ui.button("Kill all").clicked() {
                        let _ = tx.send(Cmd::KillAll);
                        ui.close_menu();
                    }
                    if ui.button("Disperse all dead").clicked() {
                        let _ = tx.send(Cmd::DisperseAll);
                        ui.close_menu();
                    }
                });
                ui.menu_button("World", |ui| {
                    if ui.button("Statistics").clicked() {
                        self.show_stats = true;
                        ui.close_menu();
                    }
                    if ui.button("Parameters...").clicked() {
                        self.show_params = true;
                        ui.close_menu();
                    }
                    if ui.button("Logs").clicked() {
                        self.show_log = true;
                        ui.close_menu();
                    }
                    ui.add_enabled(false, egui::Button::new("Genetic laboratory (not in this port)"));
                });
                ui.menu_button("Speed", |ui| {
                    for (i, l) in LIMITS.iter().enumerate() {
                        let label = match l {
                            None => "As fast as possible".to_string(),
                            Some(f) => format!("{f:.0} frames per second"),
                        };
                        if ui.radio(self.limit == i, label).clicked() {
                            self.set_limit(i, tx);
                        }
                    }
                    ui.separator();
                    let half = (self.cores / 2).max(1);
                    let mut choices = vec![(1, "1 thread: exactly like Java".to_string())];
                    if half > 1 && half < self.cores {
                        choices.push((half, format!("{half} threads: half the cores (quieter)")));
                    }
                    if self.cores > 1 {
                        choices.push((self.cores, format!("{} threads: one per core", self.cores)));
                    }
                    for (n, label) in choices {
                        if ui.radio(self.stats.threads == n, label).clicked() {
                            self.set_threads(n, tx);
                        }
                    }
                });
                ui.menu_button("Help", |ui| {
                    if ui.button("Controls").clicked() {
                        self.show_controls = true;
                        ui.close_menu();
                    }
                    if ui.button("About").clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                });
                ui.separator();
                let mut render = self.render;
                if ui.checkbox(&mut render, "Render (R)").changed() {
                    self.toggle_render(tx);
                }
            });
        });
        self.top_height = panel.response.rect.height();
    }

    fn bottom_panels(&mut self, ctx: &egui::Context, tx: &Sender<Cmd>) {
        let st = self.stats.clone();
        let status = egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "FPS: {:.0}   Time: {}   Current population: {}   Corpses: {}   Clades: {}",
                    st.frames_per_second,
                    st.time,
                    st.population,
                    st.organisms as i64 - st.population as i64,
                    st.clades
                ));
                ui.separator();
                ui.label(format!(
                    "O2: {:.1}  CO2: {:.1}  CO: {:.1}  CH4: {:.1}  Detritus: {:.1}  N2: {:.1}  NH3: {:.1}",
                    st.gas[0], st.gas[1], st.gas[3], st.gas[2], st.gas[4], st.gas[5], st.gas[6]
                ));
                ui.separator();
                {
                    let threads = if st.threads == 1 {
                        "1 thread (Java order)".to_string()
                    } else {
                        format!("{} threads", st.threads)
                    };
                    let speed = match LIMITS[self.limit] {
                        None => "speed unlimited".to_string(),
                        Some(f) => format!("at most {f:.0} frames/s"),
                    };
                    let state = if self.paused { "stopped | " } else { "" };
                    ui.weak(format!("{state}{threads} | {:.2} ms per frame | {speed}", st.ms_per_frame));
                    if let Some((m, t)) = &self.last_message {
                        if t.elapsed().as_secs_f32() < 6.0 {
                            ui.separator();
                            ui.colored_label(egui::Color32::from_rgb(120, 190, 255), m);
                        }
                    }
                }
            });
        });
        let mut h = status.response.rect.height();
        // The selected organism: Java's information toolbar and its buttons.
        if let Some(info) = self.selected.clone() {
            let tool = egui::TopBottomPanel::bottom("organism").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(if info.alive { format!("Organism {}", info.id) } else { format!("Corpse {}", info.id) });
                    ui.label(format!(
                        "Generation: {}   Age: {} / {}   Energy: {:.1}   Reproduction energy: {}   Mass: {:.1}",
                        info.generation, info.age, info.max_age, info.energy, info.reproduce_energy, info.mass
                    ));
                    ui.label(format!(
                        "Children: {}   Kills: {}   Infected: {}   Symmetry: {}   Genes: {}   Mutation rate: {}   Clone rate: {}",
                        info.children,
                        info.kills,
                        info.infected,
                        info.symmetry,
                        info.genes,
                        info.mutation_rate,
                        info.clone_rate
                    ));
                    ui.label(format!("Clade: {}", info.clade));
                    if info.has_virus {
                        ui.colored_label(egui::Color32::from_rgb(255, 160, 160), "infected");
                    }
                });
                ui.horizontal(|ui| {
                    if info.alive {
                        for (label, cmd) in [
                            ("Feed", Cmd::Feed),
                            ("Weaken", Cmd::Weaken),
                            ("Kill", Cmd::Kill),
                            ("Force reproduction", Cmd::Reproduce),
                            ("Rejuvenate", Cmd::Rejuvenate),
                            ("Copy", Cmd::Copy),
                        ] {
                            if ui.button(label).clicked() {
                                let _ = tx.send(cmd);
                            }
                        }
                        if ui.button("Export...").clicked() {
                            self.export_selected(tx);
                        }
                    } else {
                        if ui.button("Revive").clicked() {
                            let _ = tx.send(Cmd::Revive);
                        }
                        if ui.button("Disperse").clicked() {
                            let _ = tx.send(Cmd::Disperse);
                        }
                    }
                    ui.toggle_value(&mut self.follow, "Track (F)");
                    if ui.button("Deselect (Esc)").clicked() {
                        let _ = tx.send(Cmd::Deselect);
                    }
                });
            });
            h += tool.response.rect.height();
        }
        self.bottom_height = h;
    }

    fn context_menu_ui(&mut self, ctx: &egui::Context, tx: &Sender<Cmd>) {
        let Some(menu) = &self.context_menu else { return };
        let (screen, at) = (menu.screen, menu.world);
        let ppp = ctx.pixels_per_point();
        let mut close = false;
        egui::Area::new(egui::Id::new("world_menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(screen.0 / ppp, screen.1 / ppp))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(210.0);
                    if let Some(info) = self.selected.clone() {
                        ui.weak(if info.alive { format!("Organism {}", info.id) } else { format!("Corpse {}", info.id) });
                        if info.alive {
                            for (label, cmd) in [
                                ("Copy", Cmd::Copy),
                                ("Feed", Cmd::Feed),
                                ("Weaken", Cmd::Weaken),
                                ("Force reproduction", Cmd::Reproduce),
                                ("Rejuvenate", Cmd::Rejuvenate),
                                ("Kill", Cmd::Kill),
                            ] {
                                if ui.button(label).clicked() {
                                    let _ = tx.send(cmd);
                                    close = true;
                                }
                            }
                            if ui.button("Export organism...").clicked() {
                                close = true;
                                self.export_selected(tx);
                            }
                            if ui.button("Track").clicked() {
                                self.follow = true;
                                close = true;
                            }
                        } else {
                            if ui.button("Revive").clicked() {
                                let _ = tx.send(Cmd::Revive);
                                close = true;
                            }
                            if ui.button("Disperse").clicked() {
                                let _ = tx.send(Cmd::Disperse);
                                close = true;
                            }
                        }
                        ui.separator();
                    }
                    if ui.button("Paste here").clicked() {
                        self.paste_at(at, tx);
                        close = true;
                    }
                    if ui.button("Create random organism here").clicked() {
                        let _ = tx.send(Cmd::CreateRandom(at.0, at.1));
                        close = true;
                    }
                    if ui.button("Import organism here...").clicked() {
                        close = true;
                        self.import_at(at, tx);
                    }
                });
            });
        if close {
            self.context_menu = None;
        }
    }

    fn new_world_window(&mut self, ctx: &egui::Context, tx: &Sender<Cmd>) {
        if !self.show_new {
            return;
        }
        let mut open = true;
        let mut create = false;
        egui::Window::new("New world").open(&mut open).resizable(false).collapsible(false).show(ctx, |ui| {
            let s = &mut self.new_world;
            ui.horizontal(|ui| {
                ui.label("Presets:");
                if ui.button("Java's 7200 x 7200").clicked() {
                    (s.width, s.height) = (7200, 7200);
                }
                if ui.button("Large 20000 x 20000").clicked() {
                    (s.width, s.height) = (20000, 20000);
                }
                if ui.button("Huge 40000 x 40000").clicked() {
                    (s.width, s.height) = (40000, 40000);
                }
            });
            egui::Grid::new("new_world").num_columns(2).show(ui, |ui| {
                ui.label("Width");
                ui.add(egui::DragValue::new(&mut s.width).range(200..=200_000).speed(100));
                ui.end_row();
                ui.label("Height");
                ui.add(egui::DragValue::new(&mut s.height).range(200..=200_000).speed(100));
                ui.end_row();
                ui.label("Seed");
                ui.horizontal(|ui| {
                    ui.add_enabled(!self.new_random_seed, egui::DragValue::new(&mut s.seed));
                    ui.checkbox(&mut self.new_random_seed, "a new one every time");
                });
                ui.end_row();
                ui.label("Organisms");
                ui.horizontal(|ui| {
                    let mut auto = s.organisms == 0;
                    if ui.checkbox(&mut auto, "for the size").changed() {
                        s.organisms = if auto { 0 } else { s.organism_count() };
                    }
                    if s.organisms > 0 {
                        ui.add(egui::DragValue::new(&mut s.organisms).range(1..=4_000_000).speed(100));
                    } else {
                        ui.label(format!("{}", s.organism_count()));
                    }
                });
                ui.end_row();
            });
            ui.checkbox(&mut s.scale_atmosphere, "Scale the starting settings to the world's size");
            let k = s.scale();
            ui.weak(if s.scale_atmosphere {
                format!(
                    "This world is {k:.2} times Java's: it starts with {k:.2} times Java's atmosphere and organisms,\n\
                     and the chemistry an organism lives in is the same as in Java's world."
                )
            } else {
                "Java's absolute numbers whatever the size (a bigger world is thinner).".to_string()
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Create").clicked() {
                    create = true;
                }
                ui.weak("Parameters (World > Parameters) apply to the new world.");
            });
        });
        if create {
            let mut s = self.new_world.clone();
            if self.new_random_seed {
                s.seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(1, |d| (d.as_nanos() & 0xFFFF_FFFF_FFFF) as i64);
                self.new_world.seed = s.seed;
            }
            s.threads = self.stats.threads.max(1);
            self.settings = s.clone();
            self.world_file = None;
            self.fit_requested = true;
            let _ = tx.send(Cmd::NewWorld(s));
            open = false;
        }
        self.show_new = open;
    }

    fn statistics_window(&mut self, ctx: &egui::Context) {
        if !self.show_stats {
            return;
        }
        let mut open = true;
        let st = self.stats.clone();
        let history = self.history.clone();
        egui::Window::new("Statistics").open(&mut open).default_width(560.0).show(ctx, |ui| {
            egui::Grid::new("stat_numbers").num_columns(4).spacing([24.0, 4.0]).show(ui, |ui| {
                ui.label("Time");
                ui.label(format!("{} ({} frames)", st.time, st.frames));
                ui.label("World");
                ui.label(format!("{} x {} ({:.2} x Java's)", st.width, st.height, st.scale));
                ui.end_row();
                ui.label("Population");
                ui.label(format!("{}", st.population));
                ui.label("Corpses");
                ui.label(format!("{}", st.organisms as i64 - st.population as i64));
                ui.end_row();
                ui.label("Maximum population");
                ui.label(format!("{}", st.max_population));
                ui.label("Minimum population");
                ui.label(if st.min_population == i32::MAX { "-".to_string() } else { format!("{}", st.min_population) });
                ui.end_row();
                ui.label("Created organisms");
                ui.label(format!("{}", st.created));
                ui.label("Births");
                ui.label(format!("{}", st.births));
                ui.end_row();
                ui.label("Deaths");
                ui.label(format!("{}", st.deaths));
                ui.label("Infections");
                ui.label(format!("{}", st.infections));
                ui.end_row();
                ui.label("Distinct clades");
                ui.label(format!("{}", st.clades));
                ui.end_row();
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.graph, Graph::Population, "Population");
                ui.selectable_value(&mut self.graph, Graph::Clades, "Clades");
                for (g, name) in GAS_NAMES.iter().enumerate() {
                    ui.selectable_value(&mut self.graph, Graph::Gas(g), *name);
                }
            });
            let value = |h: &HistoryPoint| match self.graph {
                Graph::Population => h.population as f64,
                Graph::Clades => h.clades as f64,
                Graph::Gas(g) => h.gas[g],
            };
            let size = egui::vec2(ui.available_width().max(300.0), 220.0);
            let (resp, painter) = ui.allocate_painter(size, egui::Sense::hover());
            let rect = resp.rect;
            painter.rect_filled(rect, 2.0, egui::Color32::from_gray(18));
            if history.len() >= 2 {
                let (mut lo, mut hi) = (f64::MAX, f64::MIN);
                for h in history.iter() {
                    let v = value(h);
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
                if hi - lo < 1e-9 {
                    hi = lo + 1.0;
                }
                let (t0, t1) = (history[0].time as f64, history[history.len() - 1].time as f64);
                let step = (history.len() / 1200).max(1);
                let points: Vec<egui::Pos2> = history
                    .iter()
                    .step_by(step)
                    .map(|h| {
                        let x = rect.left() + ((h.time as f64 - t0) / (t1 - t0).max(1.0)) as f32 * rect.width();
                        let y = rect.bottom() - 4.0 - ((value(h) - lo) / (hi - lo)) as f32 * (rect.height() - 8.0);
                        egui::pos2(x, y)
                    })
                    .collect();
                painter.add(egui::Shape::line(points, egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(120, 220, 120))));
                let text = egui::Color32::from_gray(190);
                let font = egui::FontId::proportional(12.0);
                painter.text(rect.left_top() + egui::vec2(4.0, 2.0), egui::Align2::LEFT_TOP, format!("{hi:.0}"), font.clone(), text);
                painter.text(
                    rect.left_bottom() + egui::vec2(4.0, -2.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!("{lo:.0}"),
                    font.clone(),
                    text,
                );
                painter.text(
                    rect.right_bottom() + egui::vec2(-4.0, -2.0),
                    egui::Align2::RIGHT_BOTTOM,
                    format!("time {t0:.0} to {t1:.0}"),
                    font,
                    text,
                );
            } else {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "One point per time unit (256 frames): nothing to show yet",
                    egui::FontId::proportional(13.0),
                    egui::Color32::from_gray(150),
                );
            }
        });
        self.show_stats = open;
    }

    fn parameters_window(&mut self, ctx: &egui::Context, tx: &Sender<Cmd>) {
        if !self.show_params {
            return;
        }
        let mut open = true;
        let mut apply = false;
        let mut defaults = false;
        egui::Window::new("Parameters").open(&mut open).default_width(520.0).default_height(520.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (i, name) in PARAM_TABS.iter().enumerate() {
                    ui.selectable_value(&mut self.param_tab, i, *name);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Find:");
                ui.text_edit_singleline(&mut self.param_filter);
            });
            ui.separator();
            let filter = self.param_filter.to_uppercase();
            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                egui::Grid::new("params").num_columns(3).striped(true).min_col_width(130.0).show(ui, |ui| {
                    if self.param_tab == 0 && filter.is_empty() {
                        ui.label("Thread count and frames per second");
                        ui.label("see the Speed menu");
                        ui.end_row();
                        ui.label("Render the world");
                        ui.label("the Render checkbox (R)");
                        ui.end_row();
                    }
                    for (name, ty) in Sim::parameters() {
                        if param_hidden(name) {
                            continue;
                        }
                        let shown = if filter.is_empty() { param_tab(name) == self.param_tab } else { name.contains(&filter) };
                        if !shown {
                            continue;
                        }
                        let current = Sim::parameter(name).unwrap_or_default();
                        ui.label(name.replace('_', " ").to_lowercase());
                        let text = self.param_edits.entry(*name).or_insert_with(|| current.clone());
                        if *ty == "bool" {
                            let mut b = text == "true";
                            if ui.checkbox(&mut b, "").changed() {
                                *text = b.to_string();
                            }
                        } else {
                            ui.add_sized([130.0, 20.0], egui::TextEdit::singleline(text));
                        }
                        let changed = *text != current;
                        let default = self.param_defaults.get(name).cloned().unwrap_or_default();
                        ui.weak(if changed {
                            format!("was {current}")
                        } else if current != default {
                            format!("default {default}")
                        } else {
                            String::new()
                        });
                        ui.end_row();
                    }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    apply = true;
                }
                if ui.button("Default").clicked() {
                    defaults = true;
                }
                ui.weak("World size and initial values apply to the next new world.");
            });
        });
        if defaults {
            for (name, v) in &self.param_defaults {
                self.param_edits.insert(*name, v.clone());
            }
        }
        if apply {
            for (name, text) in &self.param_edits {
                if Sim::parameter(name).as_deref() != Some(text.as_str()) {
                    let _ = tx.send(Cmd::SetParameter(name.to_string(), text.trim().to_string()));
                }
            }
            self.param_edits.clear();
            open = false;
        }
        if !open {
            self.param_edits.clear();
        }
        self.show_params = open;
    }

    fn small_windows(&mut self, ctx: &egui::Context) {
        egui::Window::new("Logs").open(&mut self.show_log).default_width(480.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(300.0).stick_to_bottom(true).show(ui, |ui| {
                if self.log.is_empty() {
                    ui.weak("Nothing yet.");
                }
                for m in &self.log {
                    ui.label(m);
                }
            });
        });
        egui::Window::new("Controls").open(&mut self.show_controls).resizable(false).show(ctx, |ui| {
            egui::Grid::new("controls").num_columns(2).spacing([24.0, 4.0]).show(ui, |ui| {
                for (k, v) in [
                    ("Mouse wheel", "zoom at the pointer"),
                    ("Drag", "move the view"),
                    ("Click", "select an organism"),
                    ("Right click", "organism and world menu"),
                    ("Esc", "deselect"),
                    ("F", "track the selected organism"),
                    ("Home or 0", "fit the world to the window"),
                    ("Space", "start / stop"),
                    (". (period)", "one frame"),
                    ("+ / -", "faster / slower"),
                    ("R", "render on / off"),
                    ("P", "1 thread (exact Java order) <-> parallel"),
                    ("N", "new world"),
                    ("Ctrl+O / Ctrl+S", "open / save world"),
                    ("Ctrl+C / Ctrl+V", "copy organism / paste at the pointer"),
                    ("Delete", "kill the selected organism"),
                ] {
                    ui.strong(k);
                    ui.label(v);
                    ui.end_row();
                }
            });
        });
        egui::Window::new("About").open(&mut self.show_about).resizable(false).show(ctx, |ui| {
            ui.heading("Biogenesis (Color Mod), Rust port");
            ui.label("Biogenesis by Joan Queralt Molina. Color Mod by MarcoDBAA.");
            ui.label("Performance work by Richard David Williams and Andras Suller.");
            ui.label("License: GNU General Public License, version 2 or later.");
            ui.separator();
            ui.label("With 1 thread the world is bit for bit the Java program's.");
            ui.label("With more threads it is much faster, and the same for any thread count.");
        });
    }
}
