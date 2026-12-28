use crate::account::AccountStore;
use crate::instance::{Instance, InstanceStore, ModLoader};
use crate::launch::{launch_instance, RunningInstance};
use crate::settings::{LauncherSettings, ProxyType};
use crate::theme;
use chrono::Utc;
use egui::{Align, Color32, Layout, RichText, ScrollArea, Vec2};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditTab {
    Version,
    Mods,
    ResourcePacks,
    ShaderPacks,
    Screenshots,
    Worlds,
    Settings,
    Notes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Launcher,
    Minecraft,
    Java,
    Proxy,
}

pub struct PrismApp {
    store: InstanceStore,
    accounts: AccountStore,
    settings: LauncherSettings,
    running: HashMap<String, RunningInstance>,

    selected_id: Option<String>,
    search: String,
    status_message: String,

    show_new_instance: bool,
    new_name: String,
    new_group: String,
    new_mc_version: String,
    new_loader: ModLoader,
    new_loader_version: String,

    show_edit_instance: bool,
    edit_tab: EditTab,

    show_settings: bool,
    settings_tab: SettingsTab,

    show_accounts: bool,
    new_account_name: String,

    show_console: bool,
    console_instance_id: Option<String>,
    console_filter: String,
}

impl PrismApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_dark_theme(&cc.egui_ctx);
        let store = InstanceStore::load();
        let selected_id = store.instances.first().map(|i| i.id.clone());
        Self {
            store,
            accounts: AccountStore::load(),
            settings: LauncherSettings::load(),
            running: HashMap::new(),
            selected_id,
            search: String::new(),
            status_message: "Ready".to_string(),
            show_new_instance: false,
            new_name: "New Instance".to_string(),
            new_group: String::new(),
            new_mc_version: "1.21.4".to_string(),
            new_loader: ModLoader::Vanilla,
            new_loader_version: String::new(),
            show_edit_instance: false,
            edit_tab: EditTab::Version,
            show_settings: false,
            settings_tab: SettingsTab::Launcher,
            show_accounts: false,
            new_account_name: String::new(),
            show_console: false,
            console_instance_id: None,
            console_filter: String::new(),
        }
    }

    fn poll_running(&mut self) {
        let mut finished = Vec::new();
        for (id, proc) in &mut self.running {
            if !proc.is_alive() {
                finished.push((id.clone(), proc.started_at));
            }
        }
        for (id, started_at) in finished {
            let elapsed = (Utc::now() - started_at).num_seconds().max(0) as u64;
            if let Some(inst) = self.store.instances.iter_mut().find(|i| i.id == id) {
                inst.total_playtime_secs += elapsed;
                let _ = self.store.save();
            }
            self.running.remove(&id);
            self.status_message = "Instance exited.".to_string();
        }
    }

    fn launch_selected(&mut self) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        if self.running.contains_key(&id) {
            self.status_message = "Instance is already running.".to_string();
            return;
        }
        let Some(inst) = self.store.instances.iter().find(|i| i.id == id).cloned() else {
            return;
        };
        let account = self.accounts.active().cloned();
        match launch_instance(&inst, &self.settings, account.as_ref()) {
            Ok(proc) => {
                if let Some(target) = self.store.instances.iter_mut().find(|i| i.id == id) {
                    target.last_launched = Some(Utc::now());
                    let _ = self.store.save();
                }
                self.status_message = format!("Launched '{}'", inst.name);
                self.console_instance_id = Some(id.clone());
                if self.settings.show_console_on_launch {
                    self.show_console = true;
                }
                self.running.insert(id, proc);
            }
            Err(err) => {
                self.status_message = err;
            }
        }
    }

    fn kill_selected(&mut self) {
        let Some(id) = self.selected_id.clone() else {
            return;
        };
        if let Some(proc) = self.running.get_mut(&id) {
            let _ = proc.kill();
            self.status_message = format!("Sent kill signal to '{}'", proc.instance_name);
        }
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("toolbar")
            .exact_height(42.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if ui.button("➕ Add Instance").clicked() {
                        self.show_new_instance = true;
                    }
                    ui.separator();
                    if ui.button("📁 Folders").clicked() {
                        let _ = std::fs::create_dir_all(&self.settings.instances_dir);
                        let _ = open::that(&self.settings.instances_dir);
                    }
                    if ui.button("⚙ Settings").clicked() {
                        self.show_settings = true;
                    }
                    if ui.button("🖥 Console").clicked() {
                        self.show_console = !self.show_console;
                    }
                    ui.separator();
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text("Filter instances...")
                            .desired_width(180.0),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let acc_label = self
                            .accounts
                            .active()
                            .map(|a| format!("👤 {}", a.username))
                            .unwrap_or_else(|| "👤 No Account".to_string());
                        if ui.button(acc_label).clicked() {
                            self.show_accounts = true;
                        }
                    });
                });
            });

        egui::TopBottomPanel::top("news_bar")
            .exact_height(24.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new("RustPrismLauncher")
                            .color(theme::ACCENT_RUST)
                            .strong(),
                    );
                    ui.label(
                        RichText::new("• Dark-mode Rust rewrite of Prism Launcher")
                            .color(theme::TEXT_SECONDARY)
                            .small(),
                    );
                });
            });
    }

    fn render_right_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("instance_actions")
            .exact_width(180.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_space(10.0);
                let selected = self
                    .selected_id
                    .as_ref()
                    .and_then(|id| self.store.instances.iter().find(|i| &i.id == id))
                    .cloned();

                if let Some(inst) = selected {
                    let is_running = self.running.contains_key(&inst.id);
                    ui.vertical_centered(|ui| {
                        let badge = if is_running { "🟢" } else { "🧊" };
                        ui.label(RichText::new(badge).size(42.0));
                        ui.label(RichText::new(&inst.name).strong().color(theme::TEXT_PRIMARY));
                        ui.label(
                            RichText::new(format!(
                                "{} • {}",
                                inst.mc_version,
                                inst.mod_loader.as_str()
                            ))
                            .color(theme::TEXT_SECONDARY)
                            .small(),
                        );
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);

                    let btn_size = Vec2::new(ui.available_width(), 28.0);
                    if is_running {
                        if ui
                            .add_sized(
                                btn_size,
                                egui::Button::new(
                                    RichText::new("⏹ Kill").color(theme::STATUS_ERROR),
                                ),
                            )
                            .clicked()
                        {
                            self.kill_selected();
                        }
                    } else if ui
                        .add_sized(btn_size, egui::Button::new("▶ Launch"))
                        .clicked()
                    {
                        self.launch_selected();
                    }

                    if ui.add_sized(btn_size, egui::Button::new("✏ Edit")).clicked() {
                        self.show_edit_instance = true;
                    }
                    if ui
                        .add_sized(btn_size, egui::Button::new("📂 Folder"))
                        .clicked()
                    {
                        let dir = inst.instance_dir(&self.settings.instances_dir);
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = open::that(dir);
                    }
                    if ui.add_sized(btn_size, egui::Button::new("📋 Copy")).clicked() {
                        if let Some(new_id) = self.store.duplicate(&inst.id) {
                            self.selected_id = Some(new_id);
                            self.status_message = format!("Duplicated '{}'", inst.name);
                        }
                    }
                    ui.add_space(8.0);
                    if ui
                        .add_sized(
                            btn_size,
                            egui::Button::new(
                                RichText::new("🗑 Delete").color(theme::STATUS_ERROR),
                            ),
                        )
                        .clicked()
                    {
                        let id = inst.id.clone();
                        self.store.remove(&id);
                        self.selected_id = self.store.instances.first().map(|i| i.id.clone());
                        self.status_message = format!("Deleted '{}'", inst.name);
                    }
                } else {
                    ui.vertical_centered(|ui| {
                        ui.add_space(32.0);
                        ui.label(
                            RichText::new("No instance selected").color(theme::TEXT_SECONDARY),
                        );
                    });
                }
            });
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new(&self.status_message).small());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(inst) = self
                            .selected_id
                            .as_ref()
                            .and_then(|id| self.store.instances.iter().find(|i| &i.id == id))
                        {
                            ui.label(
                                RichText::new(format!(
                                    "Total played: {}  |  Running: {}",
                                    inst.formatted_playtime(),
                                    self.running.len()
                                ))
                                .color(theme::TEXT_SECONDARY)
                                .small(),
                            );
                        }
                    });
                });
            });
    }

    fn render_instance_grid(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let grouped = self.store.grouped(&self.search);
            if grouped.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(80.0);
                    ui.label(
                        RichText::new("No instances yet.")
                            .size(18.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.add_space(8.0);
                    if ui.button("➕ Add your first instance").clicked() {
                        self.show_new_instance = true;
                    }
                });
                return;
            }

            ScrollArea::vertical().show(ui, |ui| {
                let mut clicked_id: Option<String> = None;
                let mut double_clicked = false;
                for (group, items) in grouped {
                    egui::CollapsingHeader::new(RichText::new(group).strong())
                        .default_open(true)
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for inst in items {
                                    let is_selected =
                                        self.selected_id.as_deref() == Some(inst.id.as_str());
                                    let is_running = self.running.contains_key(&inst.id);

                                    let fill = if is_selected {
                                        theme::BG_SELECTED
                                    } else {
                                        theme::BG_WIDGET
                                    };
                                    let stroke_color = if is_running {
                                        theme::STATUS_RUNNING
                                    } else if is_selected {
                                        theme::ACCENT
                                    } else {
                                        theme::BORDER
                                    };

                                    let frame = egui::Frame::new()
                                        .fill(fill)
                                        .stroke(egui::Stroke::new(1.0, stroke_color))
                                        .corner_radius(6.0)
                                        .inner_margin(10.0);

                                    let resp = frame
                                        .show(ui, |ui| {
                                            ui.set_min_size(Vec2::new(112.0, 96.0));
                                            ui.set_max_size(Vec2::new(112.0, 96.0));
                                            ui.vertical_centered(|ui| {
                                                let icon = if is_running { "🟢" } else { "🧊" };
                                                ui.label(RichText::new(icon).size(30.0));
                                                ui.label(
                                                    RichText::new(&inst.name)
                                                        .color(theme::TEXT_PRIMARY)
                                                        .small()
                                                        .strong(),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} {}",
                                                        inst.mc_version,
                                                        inst.mod_loader.as_str()
                                                    ))
                                                    .color(theme::TEXT_SECONDARY)
                                                    .small(),
                                                );
                                            });
                                        })
                                        .response
                                        .interact(egui::Sense::click());

                                    if resp.clicked() {
                                        clicked_id = Some(inst.id.clone());
                                    }
                                    if resp.double_clicked() {
                                        clicked_id = Some(inst.id.clone());
                                        double_clicked = true;
                                    }
                                }
                            });
                        });
                }
                if let Some(id) = clicked_id {
                    self.selected_id = Some(id);
                    if double_clicked {
                        self.launch_selected();
                    }
                }
            });
        });
    }

    fn render_dialogs(&mut self, ctx: &egui::Context) {
        if self.show_new_instance {
            let mut open = self.show_new_instance;
            egui::Window::new("New Instance")
                .open(&mut open)
                .resizable(false)
                .show(ctx, |ui| {
                    egui::Grid::new("new_inst_grid")
                        .num_columns(2)
                        .spacing([10.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("Name:");
                            ui.text_edit_singleline(&mut self.new_name);
                            ui.end_row();

                            ui.label("Group:");
                            ui.text_edit_singleline(&mut self.new_group);
                            ui.end_row();

                            ui.label("Minecraft Version:");
                            ui.text_edit_singleline(&mut self.new_mc_version);
                            ui.end_row();

                            ui.label("Mod Loader:");
                            egui::ComboBox::from_id_salt("loader_combo")
                                .selected_text(self.new_loader.as_str())
                                .show_ui(ui, |ui| {
                                    for loader in ModLoader::ALL {
                                        ui.selectable_value(
                                            &mut self.new_loader,
                                            loader,
                                            loader.as_str(),
                                        );
                                    }
                                });
                            ui.end_row();

                            if self.new_loader != ModLoader::Vanilla {
                                ui.label("Loader Version:");
                                ui.text_edit_singleline(&mut self.new_loader_version);
                                ui.end_row();
                            }
                        });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Create").clicked() {
                            let name = if self.new_name.trim().is_empty() {
                                "New Instance".to_string()
                            } else {
                                self.new_name.trim().to_string()
                            };
                            let inst = Instance::new(
                                name.clone(),
                                self.new_group.trim().to_string(),
                                self.new_mc_version.trim().to_string(),
                                self.new_loader,
                                self.new_loader_version.trim().to_string(),
                            );
                            let id = self.store.add(inst);
                            self.selected_id = Some(id);
                            self.status_message = format!("Created instance '{}'", name);
                            self.show_new_instance = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_new_instance = false;
                        }
                    });
                });
            if !open {
                self.show_new_instance = false;
            }
        }

        if self.show_edit_instance {
            let mut open = self.show_edit_instance;
            let mut changed = false;
            if let Some(id) = self.selected_id.clone() {
                if let Some(inst) = self.store.instances.iter_mut().find(|i| i.id == id) {
                    egui::Window::new(format!("Edit Instance - {}", inst.name))
                        .open(&mut open)
                        .default_size([620.0, 400.0])
                        .show(ctx, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_min_width(130.0);
                                    for (tab, label) in [
                                        (EditTab::Version, "Version"),
                                        (EditTab::Mods, "Mods"),
                                        (EditTab::ResourcePacks, "Resource Packs"),
                                        (EditTab::ShaderPacks, "Shader Packs"),
                                        (EditTab::Screenshots, "Screenshots"),
                                        (EditTab::Worlds, "Worlds"),
                                        (EditTab::Settings, "Settings"),
                                        (EditTab::Notes, "Notes"),
                                    ] {
                                        if ui
                                            .selectable_label(self.edit_tab == tab, label)
                                            .clicked()
                                        {
                                            self.edit_tab = tab;
                                        }
                                    }
                                });
                                ui.separator();
                                ui.vertical(|ui| match self.edit_tab {
                                    EditTab::Version => {
                                        ui.heading("Components & Versions");
                                        ui.label(format!("Minecraft: {}", inst.mc_version));
                                        ui.label(format!(
                                            "Mod Loader: {} {}",
                                            inst.mod_loader.as_str(),
                                            inst.loader_version
                                        ));
                                        ui.separator();
                                        ui.horizontal(|ui| {
                                            ui.label("Rename:");
                                            if ui.text_edit_singleline(&mut inst.name).changed() {
                                                changed = true;
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Group:");
                                            if ui.text_edit_singleline(&mut inst.group).changed() {
                                                changed = true;
                                            }
                                        });
                                    }
                                    EditTab::Mods => {
                                        ui.heading("Mods");
                                        if inst.mods.is_empty() {
                                            ui.label(
                                                RichText::new("No mods installed.")
                                                    .color(theme::TEXT_SECONDARY),
                                            );
                                        } else {
                                            for m in &mut inst.mods {
                                                if ui
                                                    .checkbox(
                                                        &mut m.enabled,
                                                        format!("{} ({})", m.name, m.version),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        }
                                    }
                                    EditTab::ResourcePacks => {
                                        ui.heading("Resource Packs");
                                        ui.label("Managed inside .minecraft/resourcepacks");
                                    }
                                    EditTab::ShaderPacks => {
                                        ui.heading("Shader Packs");
                                        ui.label("Managed inside .minecraft/shaderpacks");
                                    }
                                    EditTab::Screenshots => {
                                        ui.heading("Screenshots");
                                        ui.label("Managed inside .minecraft/screenshots");
                                    }
                                    EditTab::Worlds => {
                                        ui.heading("Worlds");
                                        ui.label("Managed inside .minecraft/saves");
                                    }
                                    EditTab::Settings => {
                                        ui.heading("Instance Overrides");
                                        if ui
                                            .checkbox(&mut inst.override_java, "Override Java path")
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if inst.override_java {
                                            if ui
                                                .text_edit_singleline(&mut inst.java_path)
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                        if ui
                                            .checkbox(&mut inst.override_memory, "Override memory")
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                        if inst.override_memory {
                                            ui.horizontal(|ui| {
                                                ui.label("Min (MB):");
                                                if ui
                                                    .add(
                                                        egui::DragValue::new(
                                                            &mut inst.min_memory_mb,
                                                        )
                                                        .range(256..=32768),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                ui.label("Max (MB):");
                                                if ui
                                                    .add(
                                                        egui::DragValue::new(
                                                            &mut inst.max_memory_mb,
                                                        )
                                                        .range(512..=65536),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                            });
                                        }
                                        ui.label("JVM Arguments:");
                                        if ui
                                            .text_edit_singleline(&mut inst.jvm_args)
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                    EditTab::Notes => {
                                        ui.heading("Notes");
                                        if ui
                                            .add(
                                                egui::TextEdit::multiline(&mut inst.notes)
                                                    .desired_rows(12)
                                                    .desired_width(f32::INFINITY),
                                            )
                                            .changed()
                                        {
                                            changed = true;
                                        }
                                    }
                                });
                            });
                        });
                }
            }
            if changed {
                let _ = self.store.save();
            }
            if !open {
                self.show_edit_instance = false;
            }
        }

        if self.show_settings {
            let mut open = self.show_settings;
            let mut changed = false;
            egui::Window::new("Settings")
                .open(&mut open)
                .default_size([560.0, 360.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_min_width(120.0);
                            for (tab, label) in [
                                (SettingsTab::Launcher, "Launcher"),
                                (SettingsTab::Minecraft, "Minecraft"),
                                (SettingsTab::Java, "Java"),
                                (SettingsTab::Proxy, "Proxy"),
                            ] {
                                if ui
                                    .selectable_label(self.settings_tab == tab, label)
                                    .clicked()
                                {
                                    self.settings_tab = tab;
                                }
                            }
                        });
                        ui.separator();
                        ui.vertical(|ui| match self.settings_tab {
                            SettingsTab::Launcher => {
                                ui.heading("Launcher");
                                ui.label("Theme: Dark (locked)");
                                if ui
                                    .checkbox(
                                        &mut self.settings.show_console_on_launch,
                                        "Show console window on launch",
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                if ui
                                    .checkbox(
                                        &mut self.settings.hide_launcher_on_launch,
                                        "Hide launcher while game is running",
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                            SettingsTab::Minecraft => {
                                ui.heading("Minecraft Window");
                                ui.horizontal(|ui| {
                                    ui.label("Width:");
                                    if ui
                                        .add(egui::DragValue::new(&mut self.settings.window_width))
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.label("Height:");
                                    if ui
                                        .add(egui::DragValue::new(&mut self.settings.window_height))
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                            }
                            SettingsTab::Java => {
                                ui.heading("Java & Memory");
                                ui.horizontal(|ui| {
                                    ui.label("Java path:");
                                    if ui
                                        .text_edit_singleline(&mut self.settings.java_path)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Min RAM (MB):");
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut self.settings.min_memory_mb)
                                                .range(256..=32768),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.label("Max RAM (MB):");
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut self.settings.max_memory_mb)
                                                .range(512..=65536),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                            }
                            SettingsTab::Proxy => {
                                ui.heading("Proxy");
                                egui::ComboBox::from_id_salt("proxy_combo")
                                    .selected_text(format!("{:?}", self.settings.proxy_type))
                                    .show_ui(ui, |ui| {
                                        for p in [ProxyType::None, ProxyType::Http, ProxyType::Socks5]
                                        {
                                            if ui
                                                .selectable_value(
                                                    &mut self.settings.proxy_type,
                                                    p,
                                                    format!("{:?}", p),
                                                )
                                                .changed()
                                            {
                                                changed = true;
                                            }
                                        }
                                    });
                                ui.horizontal(|ui| {
                                    ui.label("Host:");
                                    if ui
                                        .text_edit_singleline(&mut self.settings.proxy_host)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.label("Port:");
                                    if ui
                                        .add(egui::DragValue::new(&mut self.settings.proxy_port))
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                            }
                        });
                    });
                });
            if changed {
                let _ = self.settings.save();
            }
            if !open {
                self.show_settings = false;
            }
        }

        if self.show_accounts {
            let mut open = self.show_accounts;
            let mut activate_id: Option<String> = None;
            let mut remove_id: Option<String> = None;
            egui::Window::new("Accounts")
                .open(&mut open)
                .default_size([440.0, 280.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_account_name)
                                .hint_text("Offline username..."),
                        );
                        if ui.button("Add Offline").clicked() {
                            let name = std::mem::take(&mut self.new_account_name);
                            self.accounts.add_offline(name);
                        }
                    });
                    ui.separator();
                    ScrollArea::vertical().show(ui, |ui| {
                        for acc in &self.accounts.accounts {
                            ui.horizontal(|ui| {
                                let label = if acc.active {
                                    RichText::new(format!("● {} ({:?})", acc.username, acc.account_type))
                                        .color(theme::STATUS_RUNNING)
                                        .strong()
                                } else {
                                    RichText::new(format!("○ {} ({:?})", acc.username, acc.account_type))
                                };
                                ui.label(label);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.button("Remove").clicked() {
                                        remove_id = Some(acc.id.clone());
                                    }
                                    if !acc.active && ui.button("Set Default").clicked() {
                                        activate_id = Some(acc.id.clone());
                                    }
                                });
                            });
                        }
                    });
                });
            if let Some(id) = activate_id {
                self.accounts.set_active(&id);
            }
            if let Some(id) = remove_id {
                self.accounts.remove(&id);
            }
            if !open {
                self.show_accounts = false;
            }
        }

        if self.show_console {
            let mut open = self.show_console;
            egui::Window::new("Minecraft Console")
                .open(&mut open)
                .default_size([680.0, 320.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Filter:");
                        ui.text_edit_singleline(&mut self.console_filter);
                    });
                    ui.separator();
                    let lines = self
                        .console_instance_id
                        .as_ref()
                        .and_then(|id| self.running.get(id))
                        .map(|r| r.log_snapshot())
                        .unwrap_or_default();
                    let q = self.console_filter.to_lowercase();
                    ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                        for line in lines {
                            if q.is_empty() || line.to_lowercase().contains(&q) {
                                ui.label(RichText::new(line).monospace().small());
                            }
                        }
                    });
                });
            if !open {
                self.show_console = false;
            }
        }
    }
}

impl eframe::App for PrismApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_running();
        self.render_top_bar(ctx);
        self.render_right_sidebar(ctx);
        self.render_status_bar(ctx);
        self.render_instance_grid(ctx);
        self.render_dialogs(ctx);

        if !self.running.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}
