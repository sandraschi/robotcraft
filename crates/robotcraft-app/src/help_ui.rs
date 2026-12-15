//! Help Center (CRAFT_MENU_BAR_STANDARD 2B, B.1-B.3), Command Palette,
//! Keyboard Shortcuts, `switch_on_hover`, and local-first `Ctrl+J` AI Chat Dock.

use crate::markdown;
use crate::{ActiveWorkspace, RobotCraftGui, BUILD_UTC, GIT_SHA, RELEASE_NOTES};
use eframe::egui::{self, Color32, RichText};
use robotcraft_core::{
    dispatch,
    skills::{bundled_skills, get_skill},
    Command, APP_VERSION, CONTROL_PORT,
};
use std::collections::BTreeMap;

pub const HELP_MD: &str = include_str!("../../../HELP.md");
const README_MD: &str = include_str!("../../../README.md");
const PRD_MD: &str = include_str!("../../../docs/PRD.md");
const TIERED_PLAN_MD: &str = include_str!("../../../docs/TIERED_PLAN.md");
const CLI_MCP_MD: &str = include_str!("../../../docs/04_cli_and_mcp.md");
const IDEAI_MD: &str = include_str!("../../../docs/05_ideai_intent_commitments.md");

/// The seven mandatory `## ` headings in `HELP.md` per CRAFT_MENU_BAR_STANDARD 2B.1.
pub const HELP_SECTIONS: [&str; 7] = [
    "Get Started",
    "Functions",
    "Usage (GUI, CLI & MCP)",
    "Tips & Tricks",
    "Common Pitfalls & Safety",
    "Planned Extensions",
    "Other Crafts",
];

/// Parse `HELP.md` into top-level `## ` sections. First heading wins if duplicated.
pub fn parse_help_md(src: &str) -> BTreeMap<String, String> {
    let mut sections: BTreeMap<String, String> = BTreeMap::new();
    let mut current: Option<String> = None;
    let mut buf = String::new();

    for line in src.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if let Some(prev) = current.take() {
                sections
                    .entry(prev)
                    .or_insert_with(|| buf.trim().to_string());
            }
            buf.clear();
            current = Some(rest.trim().to_string());
        } else if current.is_some() {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    if let Some(prev) = current {
        sections
            .entry(prev)
            .or_insert_with(|| buf.trim().to_string());
    }
    sections
}

/// Return any of the seven mandatory `HELP_SECTIONS` missing or empty in embedded `HELP.md`.
pub fn missing_help_sections() -> Vec<&'static str> {
    let parsed = parse_help_md(HELP_MD);
    HELP_SECTIONS
        .iter()
        .copied()
        .filter(|name| parsed.get(*name).is_none_or(|body| body.trim().is_empty()))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTab {
    GetStarted,
    Functions,
    Usage,
    TipsAndTricks,
    PitfallsAndSafety,
    PlannedExtensions,
    OtherCrafts,
    BundledSkills,
    ProjectDocs,
    Licenses,
    About,
}

impl HelpTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::GetStarted => "Get Started",
            Self::Functions => "Functions",
            Self::Usage => "Usage (GUI, CLI & MCP)",
            Self::TipsAndTricks => "Tips & Tricks",
            Self::PitfallsAndSafety => "Pitfalls & Safety",
            Self::PlannedExtensions => "Planned Extensions",
            Self::OtherCrafts => "Other Crafts",
            Self::BundledSkills => "Bundled Skills",
            Self::ProjectDocs => "Project Files & Docs",
            Self::Licenses => "Licenses & Notices",
            Self::About => "About RobotCraft",
        }
    }

    pub fn help_section_key(self) -> Option<&'static str> {
        match self {
            Self::GetStarted => Some("Get Started"),
            Self::Functions => Some("Functions"),
            Self::Usage => Some("Usage (GUI, CLI & MCP)"),
            Self::TipsAndTricks => Some("Tips & Tricks"),
            Self::PitfallsAndSafety => Some("Common Pitfalls & Safety"),
            Self::PlannedExtensions => Some("Planned Extensions"),
            Self::OtherCrafts => Some("Other Crafts"),
            _ => None,
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::GetStarted,
            Self::Functions,
            Self::Usage,
            Self::TipsAndTricks,
            Self::PitfallsAndSafety,
            Self::PlannedExtensions,
            Self::OtherCrafts,
            Self::BundledSkills,
            Self::ProjectDocs,
            Self::Licenses,
            Self::About,
        ]
    }
}

/// SOTA `switch_on_hover` implementation for egui top menu bars.
pub fn switch_on_hover(ctx: &egui::Context, titles: &[egui::Response]) {
    let is_open =
        |t: &egui::Response| egui::Popup::is_id_open(ctx, egui::Popup::default_response_id(t));
    if !titles.iter().any(is_open) {
        return;
    }
    if let Some(title) = titles
        .iter()
        .find(|t| t.hovered() && !t.clicked() && !is_open(t))
    {
        egui::Popup::open_id(ctx, egui::Popup::default_response_id(title));
    }
}

pub fn handle_global_shortcuts(app: &mut RobotCraftGui, ctx: &egui::Context) {
    let mut open_palette = false;
    let mut open_shortcuts = false;
    let mut toggle_chat = false;

    ctx.input(|i| {
        let cmd = i.modifiers.command || i.modifiers.ctrl;
        if cmd
            && ((i.modifiers.shift && i.key_pressed(egui::Key::P)) || i.key_pressed(egui::Key::K))
        {
            open_palette = true;
        }
        if i.key_pressed(egui::Key::F1) || (cmd && i.key_pressed(egui::Key::Slash)) {
            open_shortcuts = true;
        }
        if cmd && i.key_pressed(egui::Key::J) {
            toggle_chat = true;
        }
    });

    if open_palette {
        app.show_command_palette = !app.show_command_palette;
        if app.show_command_palette {
            app.command_palette_query.clear();
        }
    }
    if open_shortcuts {
        app.show_shortcuts_dialog = !app.show_shortcuts_dialog;
    }
    if toggle_chat {
        app.show_ai_chat_dock = !app.show_ai_chat_dock;
    }
}

pub fn render_help_center(app: &mut RobotCraftGui, ctx: &egui::Context) {
    if !app.show_help_center {
        return;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.show_help_center = false;
        return;
    }

    let screen = ctx.content_rect();
    let default_w = (screen.width() * 0.75).max(760.0).min(screen.width());
    let default_h = (screen.height() * 0.80).max(520.0).min(screen.height());

    let mut open = app.show_help_center;
    egui::Window::new("RobotCraft - Help Center")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .min_size([760.0_f32.min(screen.width()), 520.0_f32.min(screen.height())])
        .default_size([default_w, default_h])
        .frame(egui::Frame::window(&ctx.global_style()).inner_margin(egui::Margin::same(16)))
        .show(ctx, |ui| {
            let sections = parse_help_md(HELP_MD);
            let body_height = (ui.available_height() - 40.0).max(260.0);

            ui.horizontal_top(|ui| {
                // Left side tab rail (210 px, one tab per line, full labels per B.2.4)
                ui.allocate_ui_with_layout(
                    egui::vec2(210.0, body_height),
                    egui::Layout::top_down_justified(egui::Align::LEFT),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("help_tabs_rail")
                            .show(ui, |ui| {
                                for tab in HelpTab::all() {
                                    if matches!(tab, HelpTab::BundledSkills | HelpTab::Licenses) {
                                        ui.add_space(4.0);
                                        ui.separator();
                                        ui.add_space(4.0);
                                    }
                                    if ui
                                        .selectable_label(app.help_tab == *tab, tab.label())
                                        .clicked()
                                    {
                                        app.help_tab = *tab;
                                    }
                                }
                            });
                    },
                );

                ui.separator();

                // Right content pane
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), body_height),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        if let Some(section_key) = app.help_tab.help_section_key() {
                            let content = sections.get(section_key).map(String::as_str);
                            ui.horizontal(|ui| {
                                ui.heading(app.help_tab.label());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(text) = content {
                                            if ui.button("Copy").clicked() {
                                                ctx.copy_text(text.to_string());
                                            }
                                        }
                                    },
                                );
                            });
                            ui.separator();
                            egui::ScrollArea::vertical()
                                .id_salt(("help_section_scroll", section_key))
                                .show(ui, |ui| match content {
                                    Some(md) if !md.trim().is_empty() => {
                                        markdown::render_markdown(ui, md);
                                    }
                                    _ => {
                                        ui.colored_label(
                                            Color32::from_rgb(240, 175, 55),
                                            format!(
                                                "This app's HELP.md has no {section_key} section yet."
                                            ),
                                        );
                                    }
                                });
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("help_special_scroll")
                                .show(ui, |ui| match app.help_tab {
                                    HelpTab::BundledSkills => render_skills(app, ctx, ui),
                                    HelpTab::ProjectDocs => render_project_docs(app, ctx, ui),
                                    HelpTab::Licenses => render_licenses(ui),
                                    HelpTab::About => render_about(ui),
                                    _ => {}
                                });
                        }
                    },
                );
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Close (Esc)").clicked() {
                    app.show_help_center = false;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("Shortcuts: Ctrl+K Palette | F1 Keys | Ctrl+J AI Dock | Esc Close");
                });
            });
        });

    if !open {
        app.show_help_center = false;
    }
}

fn render_skills(app: &mut RobotCraftGui, ctx: &egui::Context, ui: &mut egui::Ui) {
    let skills = bundled_skills();
    ui.horizontal(|ui| {
        ui.heading("Bundled Skills");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(skill) = skills.get(app.selected_skill_idx) {
                if ui.button("Copy").clicked() {
                    ctx.copy_text(skill.content.to_string());
                }
            }
        });
    });
    ui.label("Embedded in robotcraft-core and exposed over MCP via resources/list, resources/read, and robotcraft_skill_read.");
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        for (idx, skill) in skills.iter().enumerate() {
            if ui
                .selectable_label(app.selected_skill_idx == idx, skill.id)
                .clicked()
            {
                app.selected_skill_idx = idx;
            }
        }
    });
    ui.separator();
    if let Some(skill) = skills.get(app.selected_skill_idx) {
        ui.strong(skill.title);
        ui.label(RichText::new(format!("URI: {}", skill.uri)).monospace());
        ui.add_space(6.0);
        markdown::render_markdown(ui, skill.content);
    }
}

fn render_project_docs(app: &mut RobotCraftGui, ctx: &egui::Context, ui: &mut egui::Ui) {
    let docs: [(&str, &str); 7] = [
        ("HELP.md", HELP_MD),
        ("README.md", README_MD),
        ("IDEAI Guide", IDEAI_MD),
        ("CLI & MCP", CLI_MCP_MD),
        ("PRD.md", PRD_MD),
        ("TIERED_PLAN.md", TIERED_PLAN_MD),
        ("CHANGELOG", RELEASE_NOTES),
    ];
    ui.horizontal(|ui| {
        ui.heading("Project Files & Docs");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some((_, content)) = docs.get(app.selected_doc_idx) {
                if ui.button("Copy").clicked() {
                    ctx.copy_text((*content).to_string());
                }
            }
        });
    });
    ui.horizontal_wrapped(|ui| {
        for (idx, (name, _)) in docs.iter().enumerate() {
            if ui
                .selectable_label(app.selected_doc_idx == idx, *name)
                .clicked()
            {
                app.selected_doc_idx = idx;
            }
        }
    });
    ui.separator();
    if let Some((_, content)) = docs.get(app.selected_doc_idx) {
        markdown::render_markdown(ui, content);
    }
}

fn render_licenses(ui: &mut egui::Ui) {
    ui.heading("Licenses & Legal Notices");
    ui.add_space(6.0);
    ui.label("RobotCraft is dual-licensed under MIT OR Apache-2.0.");
    ui.label("Safety lint compliance: workspace crates enforce #![deny(clippy::unwrap_used)], #![deny(clippy::expect_used)], #![deny(clippy::panic)], #![deny(clippy::unimplemented)], and #![deny(clippy::todo)].");
    ui.add_space(10.0);
    egui::Grid::new("licenses_grid")
        .num_columns(3)
        .striped(true)
        .spacing([16.0, 8.0])
        .show(ui, |ui| {
            ui.strong("Crate");
            ui.strong("License");
            ui.strong("Role");
            ui.end_row();
            for (name, lic, role) in [
                (
                    "eframe / egui",
                    "MIT OR Apache-2.0",
                    "Immediate-mode native GUI",
                ),
                ("pulldown-cmark", "MIT", "CommonMark parser for Help Center"),
                ("tokio", "MIT", "Async runtime for Command::dispatch"),
                (
                    "serde / serde_json",
                    "MIT OR Apache-2.0",
                    "Serialization & MCP JSON-RPC",
                ),
                (
                    "ureq",
                    "MIT OR Apache-2.0",
                    "Synchronous HTTP client for fleet peers",
                ),
                (
                    "urdf-rs / k",
                    "Apache-2.0",
                    "URDF parser & kinematic chains",
                ),
                (
                    "mesh-loader",
                    "Apache-2.0",
                    "STL / COLLADA / OBJ mesh loading",
                ),
                ("clap", "MIT OR Apache-2.0", "CLI argument parser"),
                (
                    "databasecraft-store / rusqlite",
                    "MIT",
                    "SQLite store for audit & IDEAI commitments",
                ),
                (
                    "chrono / directories",
                    "MIT OR Apache-2.0",
                    "Timestamps & platform data paths",
                ),
            ] {
                ui.monospace(name);
                ui.label(lic);
                ui.label(role);
                ui.end_row();
            }
        });
}

fn render_about(ui: &mut egui::Ui) {
    ui.heading("About RobotCraft Studio");
    ui.add_space(8.0);
    egui::Grid::new("about_grid")
        .num_columns(2)
        .striped(true)
        .spacing([16.0, 8.0])
        .show(ui, |ui| {
            ui.strong("Version");
            ui.monospace(APP_VERSION);
            ui.end_row();
            ui.strong("Profile");
            ui.monospace(crate::build_profile());
            ui.end_row();
            ui.strong("Built (UTC)");
            ui.monospace(BUILD_UTC);
            ui.end_row();
            ui.strong("Commit");
            ui.monospace(GIT_SHA);
            ui.end_row();
            ui.strong("Binary");
            ui.monospace(crate::binary_path());
            ui.end_row();
            ui.strong("Control Port Label");
            ui.monospace(CONTROL_PORT.to_string());
            ui.end_row();
            ui.strong("License");
            ui.label("MIT OR Apache-2.0");
            ui.end_row();
            ui.strong("Release");
            ui.hyperlink(format!(
                "https://github.com/sandraschi/robotcraft/releases/tag/v{APP_VERSION}"
            ));
            ui.end_row();
        });
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(6.0);
    ui.strong("Release Notes");
    markdown::render_markdown(ui, RELEASE_NOTES);
}

pub fn render_command_palette(app: &mut RobotCraftGui, ctx: &egui::Context) {
    if !app.show_command_palette {
        return;
    }

    #[derive(Clone, Copy)]
    enum PaletteAction {
        Workspace(ActiveWorkspace),
        Help(HelpTab),
        ProbePeers,
        SyncTelemetry,
        EmergencyStop,
        ToggleTheme,
        ToggleAiChat,
        OpenShortcuts,
    }

    let entries: &[(&str, &str, PaletteAction)] = &[
        (
            "Workspace: 3D Viewport",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::ThreeJsViewer),
        ),
        (
            "Workspace: AI Motion Workflows",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::AiWorkflows),
        ),
        (
            "Workspace: CAD Plans & BOM",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::CadPlans),
        ),
        (
            "Workspace: Live Telemetry",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::Dashboard),
        ),
        (
            "Workspace: Teleop Joystick",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::TeleopControl),
        ),
        (
            "Workspace: Kinematics Studio",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::KinematicsStudio),
        ),
        (
            "Workspace: Fleet Status",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::FleetStatus),
        ),
        (
            "Workspace: Yahboom Deck",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::YahboomDeck),
        ),
        (
            "Workspace: VLA Studio",
            "View",
            PaletteAction::Workspace(ActiveWorkspace::VlaStudio),
        ),
        (
            "Action: Probe Fleet Peers",
            "Peers",
            PaletteAction::ProbePeers,
        ),
        (
            "Action: Sync Robot Telemetry",
            "Telemetry",
            PaletteAction::SyncTelemetry,
        ),
        (
            "Action: Emergency Stop (stop_all)",
            "Safety",
            PaletteAction::EmergencyStop,
        ),
        (
            "Action: Toggle Dark / Light Theme",
            "View",
            PaletteAction::ToggleTheme,
        ),
        (
            "Action: Toggle AI Chat Dock (Ctrl+J)",
            "AI",
            PaletteAction::ToggleAiChat,
        ),
        (
            "Help: Getting Started",
            "Help",
            PaletteAction::Help(HelpTab::GetStarted),
        ),
        (
            "Help: Functions & Architecture",
            "Help",
            PaletteAction::Help(HelpTab::Functions),
        ),
        (
            "Help: Usage (GUI, CLI & MCP)",
            "Help",
            PaletteAction::Help(HelpTab::Usage),
        ),
        (
            "Help: Tips & Tricks",
            "Help",
            PaletteAction::Help(HelpTab::TipsAndTricks),
        ),
        (
            "Help: Common Pitfalls & Safety",
            "Help",
            PaletteAction::Help(HelpTab::PitfallsAndSafety),
        ),
        (
            "Help: Planned Extensions",
            "Help",
            PaletteAction::Help(HelpTab::PlannedExtensions),
        ),
        (
            "Help: Bundled Skills",
            "Help",
            PaletteAction::Help(HelpTab::BundledSkills),
        ),
        (
            "Help: Project Files & Docs",
            "Help",
            PaletteAction::Help(HelpTab::ProjectDocs),
        ),
        (
            "Help: Licenses & Notices",
            "Help",
            PaletteAction::Help(HelpTab::Licenses),
        ),
        (
            "Help: About RobotCraft",
            "Help",
            PaletteAction::Help(HelpTab::About),
        ),
        (
            "Help: Keyboard Shortcuts (F1)",
            "Help",
            PaletteAction::OpenShortcuts,
        ),
    ];

    let query = app.command_palette_query.trim().to_ascii_lowercase();
    let filtered: Vec<_> = entries
        .iter()
        .filter(|(label, cat, _)| {
            query.is_empty()
                || label.to_ascii_lowercase().contains(&query)
                || cat.to_ascii_lowercase().contains(&query)
        })
        .copied()
        .collect();

    let mut chosen: Option<PaletteAction> = None;
    let mut open = app.show_command_palette;
    egui::Window::new("Command Palette (Ctrl+Shift+P / Ctrl+K)")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(480.0)
        .show(ctx, |ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut app.command_palette_query)
                    .hint_text("Type a command, workspace, or help topic...")
                    .desired_width(f32::INFINITY),
            );
            resp.request_focus();
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some((_, _, act)) = filtered.first() {
                    chosen = Some(*act);
                }
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.show_command_palette = false;
            }
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| {
                    for (label, cat, act) in &filtered {
                        if ui
                            .selectable_label(false, format!("[{cat}] {label}"))
                            .clicked()
                        {
                            chosen = Some(*act);
                        }
                    }
                    if filtered.is_empty() {
                        ui.label("No matching commands.");
                    }
                });
        });

    if !open {
        app.show_command_palette = false;
    }

    if let Some(act) = chosen {
        app.show_command_palette = false;
        match act {
            PaletteAction::Workspace(ws) => app.active_workspace = ws,
            PaletteAction::Help(tab) => {
                app.help_tab = tab;
                app.show_help_center = true;
            }
            PaletteAction::ProbePeers => app.fetch_peers(),
            PaletteAction::SyncTelemetry => app.fetch_telemetry(),
            PaletteAction::EmergencyStop => app.trigger_estop(),
            PaletteAction::ToggleTheme => app.is_dark_theme = !app.is_dark_theme,
            PaletteAction::ToggleAiChat => app.show_ai_chat_dock = !app.show_ai_chat_dock,
            PaletteAction::OpenShortcuts => app.show_shortcuts_dialog = true,
        }
    }
}

pub fn render_shortcuts_dialog(app: &mut RobotCraftGui, ctx: &egui::Context) {
    if !app.show_shortcuts_dialog {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.show_shortcuts_dialog = false;
        return;
    }
    let mut open = app.show_shortcuts_dialog;
    egui::Window::new("Keyboard Shortcuts")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .min_size([560.0, 440.0])
        .default_size([580.0, 460.0])
        .frame(egui::Frame::window(&ctx.global_style()).inner_margin(egui::Margin::same(16)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Filter:");
                ui.add(
                    egui::TextEdit::singleline(&mut app.shortcuts_filter)
                        .hint_text("Type a key or action...")
                        .desired_width(f32::INFINITY),
                );
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            let needle = app.shortcuts_filter.trim().to_lowercase();
            let groups: &[(&str, &[(&str, &str)])] = &[
                (
                    "Global Navigation",
                    &[
                        ("Ctrl+Shift+P / Ctrl+K", "Open Command Palette"),
                        ("F1 / Ctrl+/", "Open Keyboard Shortcuts"),
                        ("Ctrl+J", "Toggle AI Chat Dock"),
                        ("Ctrl+Wheel / Ctrl+0", "Zoom UI / Reset Zoom"),
                        ("Escape", "Close active Help, Shortcuts, or Palette dialog"),
                    ],
                ),
                (
                    "3D Viewport & Dojo",
                    &[
                        ("Left-Drag", "Orbit 3D Viewport"),
                        ("Scroll", "Zoom 3D Viewport"),
                        ("Click (Dojo)", "Set Patrol Goal Waypoint"),
                    ],
                ),
            ];

            egui::ScrollArea::vertical().show(ui, |ui| {
                for (group, rows) in groups {
                    let matched: Vec<&(&str, &str)> = rows
                        .iter()
                        .filter(|(k, d)| {
                            needle.is_empty()
                                || k.to_lowercase().contains(&needle)
                                || d.to_lowercase().contains(&needle)
                                || group.to_lowercase().contains(&needle)
                        })
                        .collect();
                    if matched.is_empty() {
                        continue;
                    }
                    ui.strong(*group);
                    ui.add_space(4.0);
                    egui::Grid::new(("shortcuts_group", *group))
                        .num_columns(2)
                        .striped(true)
                        .spacing([20.0, 8.0])
                        .show(ui, |ui| {
                            for (key, desc) in matched {
                                ui.monospace(*key);
                                ui.label(*desc);
                                ui.end_row();
                            }
                        });
                    ui.add_space(10.0);
                }
            });

            ui.separator();
            if ui.button("Close (Esc)").clicked() {
                app.show_shortcuts_dialog = false;
            }
        });
    if !open {
        app.show_shortcuts_dialog = false;
    }
}

pub fn render_ai_chat_dock(app: &mut RobotCraftGui, ui: &mut egui::Ui) {
    if !app.show_ai_chat_dock {
        return;
    }
    let cyan = Color32::from_rgb(6, 182, 212);
    egui::Panel::right("ai_chat_dock")
        .min_size(300.0)
        .default_size(340.0)
        .show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.strong(egui::RichText::new("AI Chat Dock (Local-First)").color(cyan));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("X").clicked() {
                        app.show_ai_chat_dock = false;
                    }
                });
            });
            ui.label(
                "Runs locally via Command::dispatch & bundled skills. Press Ctrl+J to toggle.",
            );
            ui.separator();

            let mut quick_prompt: Option<&str> = None;
            ui.horizontal_wrapped(|ui| {
                for (label, prompt) in [
                    ("Status", "status"),
                    ("Probe Peers", "peers"),
                    ("Robots", "robots"),
                    ("Safety", "safety"),
                    ("URDF & FK", "urdf"),
                    ("Skills", "skills"),
                ] {
                    if ui.small_button(label).clicked() {
                        quick_prompt = Some(prompt);
                    }
                }
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .max_height(460.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for (role, msg) in &app.ai_chat_history {
                        let color = if role == "You" {
                            cyan
                        } else {
                            ui.visuals().text_color()
                        };
                        ui.strong(egui::RichText::new(role).color(color));
                        ui.label(msg);
                        ui.add_space(6.0);
                    }
                });

            ui.separator();
            let mut submit = false;
            ui.horizontal(|ui| {
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut app.ai_chat_input)
                        .hint_text("Ask about status, peers, URDF, safety, skills...")
                        .desired_width(ui.available_width() - 56.0),
                );
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }
                if ui.button("Send").clicked() {
                    submit = true;
                }
            });

            if let Some(prompt) = quick_prompt {
                submit_ai_chat(app, prompt.to_string());
            } else if submit && !app.ai_chat_input.trim().is_empty() {
                let text = std::mem::take(&mut app.ai_chat_input);
                submit_ai_chat(app, text);
            }
        });
}

fn submit_ai_chat(app: &mut RobotCraftGui, prompt: String) {
    let q = prompt.trim().to_ascii_lowercase();
    app.ai_chat_history.push(("You".to_string(), prompt));

    let reply = if q.contains("status") {
        let res = app.runtime.block_on(dispatch(Command::Status, &app.store));
        serde_json::to_string_pretty(&res).unwrap_or_else(|_| res.to_string())
    } else if q.contains("peer") || q.contains("probe") {
        let res = app
            .runtime
            .block_on(dispatch(Command::ProbePeers, &app.store));
        app.peer_snapshot = Some(res.clone());
        serde_json::to_string_pretty(&res).unwrap_or_else(|_| res.to_string())
    } else if q.contains("robot") || q.contains("list") {
        let res = app
            .runtime
            .block_on(dispatch(Command::ListRobots, &app.store));
        serde_json::to_string_pretty(&res).unwrap_or_else(|_| res.to_string())
    } else if q.contains("safety") || q.contains("confirm") || q.contains("estop") {
        get_skill("robotcraft-safety")
            .map(|s| s.content.to_string())
            .unwrap_or_else(|| "Safety skill unavailable.".to_string())
    } else if q.contains("urdf")
        || q.contains("fk")
        || q.contains("kinematic")
        || q.contains("reach")
    {
        get_skill("robotcraft-urdf-kinematics")
            .map(|s| s.content.to_string())
            .unwrap_or_else(|| "URDF skill unavailable.".to_string())
    } else if q.contains("skill") {
        let list: Vec<String> = bundled_skills()
            .iter()
            .map(|s| format!("• {} ({}) - {}", s.id, s.uri, s.summary))
            .collect();
        format!(
            "Bundled skills (open Help -> Bundled Skills... or call MCP `robotcraft_skill_read`):\n{}",
            list.join("\n")
        )
    } else {
        "Local-first assistant ready. Try: `status`, `peers`, `robots`, `urdf`, `safety`, or `skills`. For full docs open Help -> Project Files & Docs...".to_string()
    };

    app.ai_chat_history.push(("RobotCraft".to_string(), reply));
}
