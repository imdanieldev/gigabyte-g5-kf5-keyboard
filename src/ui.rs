use crate::app::App as Controller;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, Margin, RichText, ScrollArea, Sense,
    Slider, Stroke, StrokeKind, TextStyle, Vec2,
};
use gigabyte_rgb_studio::keyboard::{KeyboardKind, Rgb};
use std::time::{Duration, Instant};

const BG: Color32 = Color32::from_rgb(7, 11, 20);
const PANEL: Color32 = Color32::from_rgb(15, 22, 37);
const PANEL_2: Color32 = Color32::from_rgb(24, 35, 54);
const BORDER: Color32 = Color32::from_rgb(43, 59, 82);
const TEXT: Color32 = Color32::from_rgb(235, 242, 255);
const MUTED: Color32 = Color32::from_rgb(145, 163, 190);
const ACCENT: Color32 = Color32::from_rgb(103, 232, 249);
const ACCENT_DARK: Color32 = Color32::from_rgb(14, 116, 144);
const SUCCESS: Color32 = Color32::from_rgb(52, 211, 153);
const ERROR: Color32 = Color32::from_rgb(251, 113, 133);

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("GIGABYTE RGB Studio")
            .with_inner_size(egui::vec2(1180.0, 780.0))
            .with_min_inner_size(egui::vec2(720.0, 540.0)),
        vsync: true,
        ..Default::default()
    };
    eframe::run_native(
        "GIGABYTE RGB Studio",
        options,
        Box::new(|cc| Ok(Box::new(StudioApp::new(cc)))),
    )
}

struct StudioApp {
    controller: Controller,
    color_draft: [u8; 3],
    last_color: Rgb,
    input_ready_at: Option<Instant>,
}

impl StudioApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_style(&cc.egui_ctx);
        let controller = Controller::new();
        let color = controller.selected_color();
        Self {
            controller,
            color_draft: color.to_array(),
            last_color: color,
            input_ready_at: None,
        }
    }

    fn input_ready(&self) -> bool {
        self.input_ready_at.map_or(false, |started| {
            started.elapsed() >= Duration::from_millis(400)
        })
    }

    fn sync_color(&mut self) {
        let color = self.controller.selected_color();
        self.color_draft = color.to_array();
        self.last_color = color;
    }

    fn set_color(&mut self, color: Rgb) {
        self.color_draft = color.to_array();
        self.controller.set_color(color);
        self.last_color = self.controller.selected_color();
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let connected = self.controller.device.is_some();
        let raw_type = self.controller.state.raw_type;
        Frame::NONE
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(16.0)
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("G").strong().size(25.0).color(ACCENT));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("GIGABYTE  /  RGB STUDIO").strong().size(18.0));
                        ui.label(
                            RichText::new("Keyboard lighting, beautifully in sync.")
                                .color(MUTED)
                                .size(12.0),
                        );
                    });
                    ui.add_space(14.0);
                    status_pill(ui, connected);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Direct ACPI  ·  type {raw_type}"))
                                .color(MUTED)
                                .size(11.0),
                        );
                    });
                });
            });
        ui.add_space(12.0);
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        let running = self.controller.is_running();
        let input_ready = self.input_ready();
        let connected = self.controller.device.is_some() && input_ready;
        let apply_label = if running {
            "Restart effect"
        } else if self.controller.effect.is_software() {
            "Start effect"
        } else {
            "Apply color"
        };
        let message = self.controller.message.clone();
        let error = self.controller.error.clone();

        Frame::NONE
            .fill(BG)
            .inner_margin(Margin::symmetric(18, 10))
            .show(ui, |ui| {
                if let Some(error) = error {
                    ui.label(RichText::new(error).color(ERROR).size(12.0));
                    ui.add_space(5.0);
                }
                ui.horizontal(|ui| {
                    if running {
                        if ui
                            .add_enabled(input_ready, egui::Button::new("Stop effect"))
                            .clicked()
                        {
                            self.controller.stop();
                            self.sync_color();
                        }
                    }
                    let primary = egui::Button::new(RichText::new(apply_label).strong().color(BG))
                        .fill(ACCENT)
                        .min_size(egui::vec2(150.0, 38.0));
                    if ui.add_enabled(connected, primary).clicked() {
                        self.controller.apply();
                    }
                    if ui
                        .add_enabled(input_ready, egui::Button::new("Read again"))
                        .clicked()
                    {
                        self.controller.refresh();
                        self.sync_color();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !message.is_empty() {
                            ui.label(RichText::new(message).color(MUTED).size(11.0));
                        }
                    });
                });
            });
    }

    fn wide_layout(&mut self, ui: &mut egui::Ui) {
        let column_width = ((ui.available_width() - 28.0) / 3.0).max(220.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(column_width);
                self.effects_card(ui);
            });
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.set_width(column_width);
                self.color_card(ui);
                self.brightness_card(ui);
            });
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.set_width(column_width);
                self.preview_card(ui);
                self.motion_card(ui);
            });
        });
    }

    fn narrow_layout(&mut self, ui: &mut egui::Ui) {
        self.preview_card(ui);
        self.color_card(ui);
        self.effects_card(ui);
        self.brightness_card(ui);
        self.motion_card(ui);
    }

    fn preview_card(&mut self, ui: &mut egui::Ui) {
        card(ui, "Live preview", |ui| {
            let colors = self.controller.preview_colors();
            let single_zone = self.controller.is_single_zone();
            let effect = self.controller.effect.label();
            ui.horizontal(|ui| {
                ui.label(RichText::new(effect).strong().color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(if self.controller.is_running() {
                            "LIVE"
                        } else {
                            "PREVIEW"
                        })
                        .color(if self.controller.is_running() {
                            SUCCESS
                        } else {
                            MUTED
                        })
                        .size(11.0),
                    );
                });
            });
            ui.add_space(8.0);
            draw_keyboard(ui, colors, single_zone);
        });
    }

    fn color_card(&mut self, ui: &mut egui::Ui) {
        card(ui, "Color", |ui| {
            if self.controller.state.kind != KeyboardKind::Rgb {
                ui.label(
                    RichText::new(if self.controller.state.kind == KeyboardKind::White {
                        "This keyboard uses white backlight. Use Brightness below."
                    } else {
                        "Color controls are available for supported RGB keyboards."
                    })
                    .color(MUTED),
                );
                return;
            }

            if !self.controller.is_single_zone() {
                let zones = self.controller.available_zones();
                if zones.len() > 1 {
                    ui.horizontal_wrapped(|ui| {
                        for zone in zones {
                            let selected = self.controller.selected_zone == zone;
                            if ui.selectable_label(selected, zone.label()).clicked() {
                                self.controller.select_zone(zone);
                                self.sync_color();
                            }
                        }
                    });
                    ui.add_space(10.0);
                }
            }

            let draft = Rgb::new(
                self.color_draft[0],
                self.color_draft[1],
                self.color_draft[2],
            );
            let preview = rgb_color(draft);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), Sense::hover());
            ui.painter().rect_filled(rect, 14.0, preview);
            ui.painter()
                .rect_stroke(rect, 14.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                draft_hex(draft),
                FontId::proportional(20.0),
                readable_text(preview),
            );
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Color picker").color(MUTED).size(12.0));
                let mut draft = self.color_draft;
                let response = ui.color_edit_button_srgb(&mut draft);
                if response.changed() {
                    self.color_draft = draft;
                    self.controller.set_color(rgb_from_array(draft));
                    self.last_color = self.controller.selected_color();
                }
                ui.label(
                    RichText::new(draft_hex(rgb_from_array(self.color_draft)))
                        .color(ACCENT)
                        .size(12.0),
                );
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Quick colors").color(MUTED).size(12.0));
            ui.horizontal_wrapped(|ui| {
                for color in presets() {
                    let button = egui::Button::new("")
                        .fill(rgb_color(color))
                        .min_size(egui::vec2(30.0, 30.0));
                    if ui.add(button).clicked() {
                        self.set_color(color);
                    }
                }
            });
        });
    }

    fn effects_card(&mut self, ui: &mut egui::Ui) {
        card(ui, "Effects", |ui| {
            if self.controller.state.kind != KeyboardKind::Rgb {
                ui.label(
                    RichText::new(if self.controller.state.kind == KeyboardKind::White {
                        "White backlight: use the brightness control."
                    } else {
                        "Per-key RGB is detected, but this release supports zoned RGB only."
                    })
                    .color(MUTED),
                );
                return;
            }

            let effects = self.controller.available_effects();
            let columns = if ui.available_width() < 280.0 { 1 } else { 2 };
            for chunk in effects.chunks(columns) {
                ui.horizontal(|ui| {
                    for &effect in chunk {
                        let selected = self.controller.effect == effect;
                        let response = ui.add_sized(
                            egui::vec2(132.0, 34.0),
                            egui::SelectableLabel::new(selected, effect.label()),
                        );
                        if response.clicked() {
                            self.controller.select_effect(effect);
                        }
                    }
                });
            }
            ui.add_space(10.0);
            ui.label(
                RichText::new(self.controller.effect.description())
                    .color(MUTED)
                    .size(12.0),
            );
        });
    }

    fn brightness_card(&mut self, ui: &mut egui::Ui) {
        card(ui, "Power & brightness", |ui| {
            let (enabled, mut level, maximum) = match self.controller.state.kind {
                KeyboardKind::Rgb => (
                    self.controller.state.rgb.enabled,
                    self.controller.state.rgb.display_brightness().max(1),
                    4,
                ),
                KeyboardKind::White => (
                    self.controller.state.white.enabled,
                    self.controller.state.white.display_brightness().max(1),
                    5,
                ),
                _ => {
                    ui.label(
                        RichText::new(
                            "This keyboard type is not supported by the current backend.",
                        )
                        .color(MUTED),
                    );
                    return;
                }
            };

            ui.horizontal(|ui| {
                if ui
                    .button(if enabled { "Turn off" } else { "Turn on" })
                    .clicked()
                {
                    self.controller.toggle_power();
                }
                ui.label(
                    RichText::new(if enabled {
                        "Backlight is on"
                    } else {
                        "Backlight is off"
                    })
                    .color(if enabled { SUCCESS } else { MUTED })
                    .size(12.0),
                );
            });
            ui.add_space(8.0);
            let response = ui.add(Slider::new(&mut level, 1..=maximum).text("Brightness"));
            if response.changed() {
                self.controller.set_brightness(level);
            }
        });
    }

    fn motion_card(&mut self, ui: &mut egui::Ui) {
        card(ui, "Motion", |ui| {
            if self.controller.state.kind != KeyboardKind::Rgb {
                return;
            }
            let mut speed = self.controller.speed_percent;
            ui.label(RichText::new("Animation speed").color(MUTED).size(12.0));
            let response = ui.add(
                Slider::new(&mut speed, 25..=200)
                    .show_value(false)
                    .suffix(" %"),
            );
            if response.changed() {
                self.controller.set_speed_percent(speed);
            }
            ui.label(
                RichText::new(format!("{:.2}x speed", speed as f32 / 100.0))
                    .color(ACCENT)
                    .size(12.0),
            );
            ui.add_space(10.0);

            let mut auto_off = self.controller.auto_off_enabled;
            if ui
                .checkbox(&mut auto_off, "Auto-off after a while")
                .changed()
            {
                self.controller.set_auto_off_enabled(auto_off);
            }
            let mut seconds = self.controller.auto_off_seconds;
            let response = ui.add_enabled(
                auto_off,
                Slider::new(&mut seconds, 5..=300).step_by(5.0).suffix(" s"),
            );
            if response.changed() {
                self.controller.set_auto_off_seconds(seconds);
            }
            ui.label(
                RichText::new("Smooth host-rendered motion · adjustable speed")
                    .color(MUTED)
                    .size(11.0),
            );
        });
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.input_ready_at.is_none() {
            self.input_ready_at = Some(Instant::now());
        }
        let current = self.controller.selected_color();
        if current != self.last_color {
            self.color_draft = current.to_array();
            self.last_color = current;
        }

        let changed = self.controller.tick();
        if self.controller.is_running() {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if changed {
            ctx.request_repaint();
        }

        egui::TopBottomPanel::top("header").show(ctx, |ui| self.header(ui));
        egui::TopBottomPanel::bottom("actions").show(ctx, |ui| self.actions(ui));
        egui::CentralPanel::default().show(ctx, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(8.0);
                    ui.add_enabled_ui(self.input_ready(), |ui| {
                        if ctx.screen_rect().width() >= 900.0 {
                            self.wide_layout(ui);
                        } else {
                            self.narrow_layout(ui);
                        }
                    });
                    ui.add_space(12.0);
                });
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.controller.close();
    }
}

fn card(ui: &mut egui::Ui, title: &str, contents: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(16.0)
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.label(RichText::new(title).strong().color(MUTED).size(12.0));
            ui.add_space(10.0);
            contents(ui);
        });
    ui.add_space(12.0);
}

fn status_pill(ui: &mut egui::Ui, connected: bool) {
    Frame::NONE
        .fill(if connected {
            Color32::from_rgb(6, 78, 59)
        } else {
            Color32::from_rgb(76, 29, 43)
        })
        .corner_radius(20.0)
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.label(
                RichText::new(if connected {
                    "DEVICE CONNECTED"
                } else {
                    "DEVICE OFFLINE"
                })
                .strong()
                .color(if connected { SUCCESS } else { ERROR })
                .size(10.0),
            );
        });
}

fn draw_keyboard(ui: &mut egui::Ui, colors: [Rgb; 3], single_zone: bool) {
    let width = ui.available_width().max(160.0);
    let height = (width * 0.30).clamp(150.0, 210.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 18.0, Color32::from_rgb(5, 9, 16));
    painter.rect_stroke(rect, 18.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);

    let inner = rect.shrink(14.0);
    let gap = 5.0;
    let key_width = (inner.width() - gap * 14.0) / 15.0;
    let key_height = (inner.height() - gap * 4.0) / 5.0;
    let rows = [14, 14, 13, 12, 10];
    for (row, count) in rows.into_iter().enumerate() {
        let y = inner.top() + row as f32 * (key_height + gap);
        let row_width = count as f32 * key_width + (count - 1) as f32 * gap;
        let start_x = inner.center().x - row_width / 2.0;
        for column in 0..count {
            let x = start_x + column as f32 * (key_width + gap);
            let key = egui::Rect::from_min_size(egui::pos2(x, y), Vec2::new(key_width, key_height));
            let color = if single_zone {
                rgb_color(colors[0])
            } else {
                let fraction = (key.center().x - inner.left()) / inner.width();
                rgb_color(if fraction < 0.34 {
                    colors[0]
                } else if fraction < 0.67 {
                    colors[1]
                } else {
                    colors[2]
                })
            };
            painter.rect_filled(key, 4.0, color);
            painter.rect_stroke(key, 4.0, Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
        }
    }
}

fn apply_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.faint_bg_color = PANEL_2;
    style.visuals.extreme_bg_color = BG;
    style.visuals.code_bg_color = PANEL_2;
    style.visuals.widgets.noninteractive.bg_fill = PANEL_2;
    style.visuals.widgets.noninteractive.weak_bg_fill = PANEL;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.inactive.bg_fill = PANEL_2;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(31, 51, 72);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    style.visuals.widgets.active.bg_fill = ACCENT_DARK;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    style.visuals.selection.bg_fill = ACCENT_DARK;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    style.visuals.slider_trailing_fill = true;
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.slider_width = 220.0;
    for (name, size) in [
        (TextStyle::Heading, 23.0),
        (TextStyle::Body, 14.0),
        (TextStyle::Button, 13.0),
        (TextStyle::Small, 11.0),
    ] {
        style.text_styles.insert(name, FontId::proportional(size));
    }
    ctx.set_style(style);
}

fn rgb_color(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}

fn rgb_from_array(color: [u8; 3]) -> Rgb {
    Rgb::new(color[0], color[1], color[2])
}

fn draft_hex(color: Rgb) -> String {
    color.hex()
}

fn readable_text(background: Color32) -> Color32 {
    let luminance =
        background[0] as u32 * 299 + background[1] as u32 * 587 + background[2] as u32 * 114;
    if luminance > 150_000 {
        BG
    } else {
        TEXT
    }
}

fn presets() -> [Rgb; 12] {
    [
        Rgb::WHITE,
        Rgb::new(255, 250, 254),
        Rgb::new(255, 82, 82),
        Rgb::new(255, 159, 28),
        Rgb::new(250, 204, 21),
        Rgb::new(74, 222, 128),
        Rgb::new(34, 211, 238),
        Rgb::new(96, 165, 250),
        Rgb::new(167, 139, 250),
        Rgb::new(244, 114, 182),
        Rgb::new(0, 180, 255),
        Rgb::BLACK,
    ]
}
