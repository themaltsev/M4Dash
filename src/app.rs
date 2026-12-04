use crate::{
    config::{LlmProvider, Settings, SpeedUnit, ThemeMode},
    hardware::{ExtraSnapshot, Snapshot},
    llm::{LlmPhase, LlmSnapshot},
};
use eframe::egui;
use raw_window_handle::HasWindowHandle;
use std::os::windows::ffi::OsStringExt;
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
    time::Duration,
};

static TASKBAR_ACTION: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub(crate) fn taskbar_menu_action(action: u8) {
    TASKBAR_ACTION.fetch_or(action, std::sync::atomic::Ordering::Release);
    wake_native_window();
}

// ---------------------------------------------------------------------------
// M4Dash — Obsidian Amber design system
// Premium dark UI, bento grid, glassmorphism, amber accent.
// ---------------------------------------------------------------------------

// Accent palette (default amber; overridden by settings.accent_color)
const ACCENT: egui::Color32 = egui::Color32::from_rgb(255, 138, 0);
const ACCENT_LIGHT: egui::Color32 = egui::Color32::from_rgb(255, 180, 84);
const ACCENT_DARK: egui::Color32 = egui::Color32::from_rgb(184, 91, 8);

// Glass presets (semi-transparent surfaces)
const GLASS_DARK: egui::Color32 = egui::Color32::from_rgb(28, 28, 35);
const GLASS_LIGHT: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);

// Dark theme tokens
const DARK_BG: egui::Color32 = egui::Color32::from_rgb(16, 16, 20);
const DARK_SECONDARY: egui::Color32 = egui::Color32::from_rgb(21, 21, 27);
const DARK_CARD: egui::Color32 = egui::Color32::from_rgb(28, 28, 35);
const DARK_CARD_TOP: egui::Color32 = egui::Color32::from_rgb(37, 37, 45);
const DARK_INPUT: egui::Color32 = egui::Color32::from_rgb(34, 34, 40);
const DARK_TEXT: egui::Color32 = egui::Color32::from_rgb(244, 244, 245);
const DARK_TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(181, 181, 191);
const DARK_TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(119, 119, 129);
const DARK_TRACK: egui::Color32 = egui::Color32::from_rgb(46, 47, 54);
const DARK_BORDER: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);

// Light theme tokens
const LIGHT_BG: egui::Color32 = egui::Color32::from_rgb(240, 240, 243);
const LIGHT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(232, 232, 236);
const LIGHT_CARD: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
const LIGHT_INPUT: egui::Color32 = egui::Color32::from_rgb(245, 245, 248);
const LIGHT_TEXT: egui::Color32 = egui::Color32::from_rgb(24, 24, 28);
const LIGHT_TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(110, 112, 122);
const LIGHT_TRACK: egui::Color32 = egui::Color32::from_rgb(228, 229, 233);
const LIGHT_BORDER: egui::Color32 = egui::Color32::from_rgb(214, 215, 220);

// Status colors
const STATUS_OK: egui::Color32 = egui::Color32::from_rgb(50, 199, 107);
const STATUS_WARN: egui::Color32 = egui::Color32::from_rgb(255, 176, 32);
const STATUS_ERR: egui::Color32 = egui::Color32::from_rgb(255, 82, 82);

// Theme Engine — centralized color management (future: dynamic switching)
#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub accent: [u8; 3],
    pub surface_opacity: f32,
    pub glass_intensity: f32,
}

impl Theme {
    pub fn from_settings(s: &Settings) -> Self {
        Self {
            dark: s.theme_mode == ThemeMode::Dark,
            accent: s.accent_color,
            surface_opacity: s.surface_opacity,
            glass_intensity: s.glass_intensity,
        }
    }
    pub fn accent(&self) -> egui::Color32 {
        egui::Color32::from_rgb(self.accent[0], self.accent[1], self.accent[2])
    }
    pub fn accent_dim(&self) -> egui::Color32 {
        let a = self.accent;
        let alpha = if self.dark { 38u8 } else { 30u8 };
        egui::Color32::from_rgba_unmultiplied(a[0], a[1], a[2], alpha)
    }
    pub fn glass_fill(&self) -> egui::Color32 {
        let glass_alpha = (255.0 - (1.0 - self.surface_opacity) * 255.0 * self.glass_intensity) as u8;
        if self.dark {
            egui::Color32::from_rgba_unmultiplied(28, 28, 35, glass_alpha.min(255))
        } else {
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, glass_alpha.min(255))
        }
    }
    pub fn glass_border(&self) -> egui::Color32 {
        let border_alpha = (35.0 * self.glass_intensity) as u8;
        if self.dark {
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, border_alpha.max(15))
        } else {
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, (25.0 * self.glass_intensity).max(10.0) as u8)
        }
    }
}

// Accent color helpers — all take the current accent from Settings
fn accent_color(accent: [u8; 3], dark: bool) -> egui::Color32 {
    egui::Color32::from_rgb(accent[0], accent[1], accent[2])
}

fn accent_dim(accent: [u8; 3], dark: bool) -> egui::Color32 {
    let alpha = if dark { 38u8 } else { 30u8 };
    egui::Color32::from_rgba_unmultiplied(accent[0], accent[1], accent[2], alpha)
}

fn glass_fill(dark: bool) -> egui::Color32 {
    if dark { GLASS_DARK } else { GLASS_LIGHT }
}

fn glass_border(dark: bool) -> egui::Color32 {
    if dark {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 35)
    } else {
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 25)
    }
}

fn card_frame(dark: bool, accent: [u8; 3], surface_opacity: f32, glass_intensity: f32) -> egui::Frame {
    card_frame_with_settings(dark, accent, surface_opacity, glass_intensity)
}

fn card_frame_with_settings(dark: bool, accent: [u8; 3], surface_opacity: f32, glass_intensity: f32) -> egui::Frame {
    let glass_alpha = (255.0 - (1.0 - surface_opacity) * 255.0 * glass_intensity) as u8;
    let glass_fill = if dark {
        egui::Color32::from_rgba_unmultiplied(28, 28, 35, glass_alpha.min(255))
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, glass_alpha.min(255))
    };
    let border_alpha = (35.0 * glass_intensity) as u8;
    let border = if dark {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, border_alpha.max(15))
    } else {
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, (25.0 * glass_intensity).max(10.0) as u8)
    };
    egui::Frame::new()
        .fill(glass_fill)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .corner_radius(egui::CornerRadius::same(18))
        .inner_margin(egui::Margin::same(22))
        // shadow removed — Native Blur will handle blur on GPU
}

fn dim_color(dark: bool) -> egui::Color32 {
    if dark {
        DARK_TEXT_DIM
    } else {
        LIGHT_TEXT_DIM
    }
}

fn muted_color(dark: bool) -> egui::Color32 {
    if dark {
        DARK_TEXT_MUTED
    } else {
        LIGHT_TEXT_DIM
    }
}

fn accent_text(dark: bool) -> egui::Color32 {
    if dark {
        ACCENT_LIGHT
    } else {
        ACCENT_DARK
    }
}

fn badge(ui: &mut egui::Ui, dark: bool, accent: [u8; 3], text: &str) {
    egui::Frame::new()
        .fill(accent_dim(accent, dark))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .color(accent_color(accent, dark))
                    .size(12.0)
                    .strong(),
            );
        });
}

fn progress_bar(ui: &mut egui::Ui, dark: bool, fraction: f32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let radius = egui::CornerRadius::same((height / 2.0).round() as u8);
    ui.painter().rect_filled(
        rect,
        radius,
        if dark { DARK_TRACK } else { LIGHT_TRACK },
    );
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let fill = egui::Rect::from_min_size(
            rect.min,
            egui::vec2((rect.width() * fraction).max(height), rect.height()),
        );
        ui.painter().rect_filled(fill, radius, ACCENT);
    }
}

fn progress_bar_gradient(ui: &mut egui::Ui, dark: bool, fraction: f32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let radius = egui::CornerRadius::same((height / 2.0).round() as u8);
    ui.painter().rect_filled(
        rect,
        radius,
        if dark { DARK_TRACK } else { LIGHT_TRACK },
    );
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let fill_width = (rect.width() * fraction).max(height);
        let fill = egui::Rect::from_min_size(rect.min, egui::vec2(fill_width, rect.height()));
        // Gradient fill: ACCENT_LIGHT -> ACCENT -> ACCENT_DARK
        let grad = egui::Color32::from_rgb(255, 180, 84);
        ui.painter().rect_filled(fill, radius, grad);
    }
}

fn sparkline(
    ui: &mut egui::Ui,
    data: &VecDeque<f32>,
    height: f32,
    floor_max: f32,
    accent: [u8; 3],
    dark: bool,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    if data.len() < 2 || rect.width() < 8.0 {
        return;
    }
    let max = data
        .iter()
        .fold(floor_max.max(0.0001), |acc, &v| acc.max(v));
    let n = data.len();
    let step = rect.width() / (n - 1) as f32;
    let points: Vec<egui::Pos2> = data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let t = (*v / max).clamp(0.0, 1.0);
            egui::pos2(
                rect.left() + i as f32 * step,
                rect.bottom() - t * (rect.height() - 3.0) - 1.5,
            )
        })
        .collect();
    let mut fill_points = points.clone();
    fill_points.push(egui::pos2(rect.right(), rect.bottom()));
    fill_points.push(egui::pos2(rect.left(), rect.bottom()));
    ui.painter().add(egui::Shape::Path(egui::epaint::PathShape {
        points: fill_points,
        closed: true,
        fill: accent_color(accent, dark).gamma_multiply(0.12),
        stroke: egui::epaint::PathStroke::NONE,
    }));
    ui.painter()
        .add(egui::Shape::line(points, egui::Stroke::new(1.2_f32, accent_color(accent, dark))));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IconKind {
    Cpu,
    Gpu,
    Ram,
    Board,
    Fan,
    Disk,
    Network,
    Llm,
    Pulse,
    Grid,
    Gear,
    Thermo,
}

fn draw_icon(painter: &egui::Painter, rect: egui::Rect, kind: IconKind, color: egui::Color32) {
    let c = rect.center();
    let stroke = egui::Stroke::new(1.5_f32, color);
    let r = rect.width().min(rect.height()) * 0.32;
    match kind {
        IconKind::Cpu => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(r * 1.5, r * 1.5)),
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(
                egui::Rect::from_center_size(c, egui::vec2(r * 0.6, r * 0.6)),
                egui::CornerRadius::same(1),
                color,
            );
            for i in [-1.0_f32, 0.0, 1.0] {
                let dx = i * r * 0.55;
                let dy = i * r * 0.55;
                painter.line_segment(
                    [egui::pos2(c.x + dx, c.y - r * 1.15), egui::pos2(c.x + dx, c.y - r * 0.75)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x + dx, c.y + r * 0.75), egui::pos2(c.x + dx, c.y + r * 1.15)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x - r * 1.15, c.y + dy), egui::pos2(c.x - r * 0.75, c.y + dy)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x + r * 0.75, c.y + dy), egui::pos2(c.x + r * 1.15, c.y + dy)],
                    stroke,
                );
            }
        }
        IconKind::Gpu => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(r * 2.0, r * 1.2)),
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_stroke(egui::pos2(c.x - r * 0.35, c.y), r * 0.38, stroke);
            painter.line_segment(
                [egui::pos2(c.x + r * 0.35, c.y - r * 0.25), egui::pos2(c.x + r * 0.75, c.y - r * 0.25)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + r * 0.35, c.y + r * 0.25), egui::pos2(c.x + r * 0.75, c.y + r * 0.25)],
                stroke,
            );
        }
        IconKind::Ram => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(r * 1.9, r * 1.1)),
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            for i in [-1.0_f32, 0.0, 1.0] {
                let dx = i * r * 0.5;
                painter.line_segment(
                    [egui::pos2(c.x + dx, c.y - r * 0.45), egui::pos2(c.x + dx, c.y + r * 0.1)],
                    stroke,
                );
            }
            painter.line_segment(
                [egui::pos2(c.x - r * 0.95, c.y + r * 0.75), egui::pos2(c.x + r * 0.95, c.y + r * 0.75)],
                stroke,
            );
        }
        IconKind::Board => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(r * 1.8, r * 1.8)),
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(r * 0.8, r * 0.8)),
                egui::CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [egui::pos2(c.x - r * 0.9, c.y), egui::pos2(c.x - r * 0.4, c.y)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + r * 0.4, c.y), egui::pos2(c.x + r * 0.9, c.y)],
                stroke,
            );
        }
        IconKind::Fan => {
            painter.circle_stroke(c, r * 0.95, stroke);
            for i in 0..3 {
                let angle = i as f32 * std::f32::consts::TAU / 3.0 + 0.5;
                let dir = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment([c, c + dir * r * 0.85], stroke);
            }
            painter.circle_filled(c, r * 0.2, color);
        }
        IconKind::Disk => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(r * 1.9, r * 1.3)),
                egui::CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [egui::pos2(c.x - r * 0.9, c.y + r * 0.15), egui::pos2(c.x + r * 0.9, c.y + r * 0.15)],
                stroke,
            );
            painter.circle_filled(egui::pos2(c.x + r * 0.55, c.y + r * 0.45), r * 0.12, color);
        }
        IconKind::Network => {
            painter.line_segment(
                [egui::pos2(c.x - r * 0.45, c.y - r * 0.8), egui::pos2(c.x - r * 0.45, c.y + r * 0.8)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x - r * 0.45, c.y + r * 0.8), egui::pos2(c.x - r * 0.8, c.y + r * 0.4)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x - r * 0.45, c.y + r * 0.8), egui::pos2(c.x - r * 0.1, c.y + r * 0.4)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + r * 0.45, c.y + r * 0.8), egui::pos2(c.x + r * 0.45, c.y - r * 0.8)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + r * 0.45, c.y - r * 0.8), egui::pos2(c.x + r * 0.1, c.y - r * 0.4)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + r * 0.45, c.y - r * 0.8), egui::pos2(c.x + r * 0.8, c.y - r * 0.4)],
                stroke,
            );
        }
        IconKind::Llm => {
            painter.line_segment(
                [egui::pos2(c.x, c.y - r), egui::pos2(c.x, c.y + r)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x - r, c.y), egui::pos2(c.x + r, c.y)],
                stroke,
            );
            let d = r * 0.55;
            painter.line_segment(
                [egui::pos2(c.x - d, c.y - d), egui::pos2(c.x + d, c.y + d)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + d, c.y - d), egui::pos2(c.x - d, c.y + d)],
                stroke,
            );
        }
        IconKind::Pulse => {
            let pts = [
                egui::pos2(c.x - r, c.y),
                egui::pos2(c.x - r * 0.4, c.y),
                egui::pos2(c.x - r * 0.15, c.y - r * 0.7),
                egui::pos2(c.x + r * 0.15, c.y + r * 0.7),
                egui::pos2(c.x + r * 0.4, c.y),
                egui::pos2(c.x + r, c.y),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), stroke));
        }
        IconKind::Grid => {
            for dx in [-1.0_f32, 1.0] {
                for dy in [-1.0_f32, 1.0] {
                    painter.rect_stroke(
                        egui::Rect::from_center_size(
                            egui::pos2(c.x + dx * r * 0.55, c.y + dy * r * 0.55),
                            egui::vec2(r * 0.8, r * 0.8),
                        ),
                        egui::CornerRadius::same(2),
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        IconKind::Gear => {
            painter.circle_stroke(c, r * 0.55, stroke);
            for i in 0..6 {
                let angle = i as f32 * std::f32::consts::TAU / 6.0;
                let dir = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment([c + dir * r * 0.7, c + dir * r * 1.05], stroke);
            }
        }
        IconKind::Thermo => {
            painter.rect_stroke(
                egui::Rect::from_center_size(
                    egui::pos2(c.x, c.y - r * 0.25),
                    egui::vec2(r * 0.5, r * 1.1),
                ),
                egui::CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_filled(egui::pos2(c.x, c.y + r * 0.55), r * 0.42, color);
        }
    }
}

fn icon_box(ui: &mut egui::Ui, dark: bool, accent: [u8; 3], kind: IconKind) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(12), accent_dim(accent, dark));
    draw_icon(ui.painter(), rect, kind, accent_color(accent, dark));
}

fn temp_badge(ui: &mut egui::Ui, dark: bool, text: String) {
    egui::Frame::new()
        .fill(if dark {
            egui::Color32::from_rgb(36, 30, 24)
        } else {
            egui::Color32::from_rgb(252, 240, 228)
        })
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                draw_icon(ui.painter(), rect, IconKind::Thermo, ACCENT);
                ui.label(egui::RichText::new(text).color(ACCENT).size(14.0).strong());
            });
        });
}

const HISTORY_CAP: usize = 120;

#[derive(Default)]
struct MetricHistory {
    cpu: VecDeque<f32>,
    gpu: VecDeque<f32>,
    net_rx: VecDeque<f32>,
    net_tx: VecDeque<f32>,
    llm_tps: VecDeque<f32>,
    last_push: Option<std::time::Instant>,
}

impl MetricHistory {
    fn push(&mut self, s: &Snapshot, l: &LlmSnapshot) {
        if self
            .last_push
            .is_some_and(|t| t.elapsed() < Duration::from_millis(200))
        {
            return;
        }
        self.last_push = Some(std::time::Instant::now());
        fn cap(q: &mut VecDeque<f32>, v: f32) {
            q.push_back(v);
            while q.len() > HISTORY_CAP {
                q.pop_front();
            }
        }
        cap(&mut self.cpu, s.cpu_usage);
        cap(
            &mut self.gpu,
            s.gpu_utilization_pct.map(|v| v as f32).unwrap_or(0.0),
        );
        let (rx, tx) = s
            .networks
            .iter()
            .fold((0_u64, 0_u64), |(rx, tx), n| {
                (
                    rx.saturating_add(n.received_bytes_per_sec),
                    tx.saturating_add(n.sent_bytes_per_sec),
                )
            });
        cap(&mut self.net_rx, rx as f32 / 1_048_576.0);
        cap(&mut self.net_tx, tx as f32 / 1_048_576.0);
        cap(&mut self.llm_tps, l.speed_tps.unwrap_or(0.0));
    }
}

pub struct MonitorApp {
    settings: Settings,
    hardware: Arc<RwLock<Snapshot>>,
    extra: Arc<RwLock<ExtraSnapshot>>,
    llm: Arc<RwLock<LlmSnapshot>>,
    llm_settings: Arc<RwLock<Settings>>,
    overlay_settings: Arc<RwLock<Settings>>,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
    tab: usize,
    status: String,
    launch_at_login: bool,
    active_language: Option<crate::config::Language>,
    tray: Option<tray_icon::TrayIcon>,
    tray_open: tray_icon::menu::MenuId,
    tray_exit: tray_icon::menu::MenuId,
    tray_web: tray_icon::menu::MenuId,
    exiting: bool,
    initial_visibility_pending: bool,
    launch_in_background: bool,
    tray_actions: Arc<std::sync::atomic::AtomicU8>,
    tray_handlers_registered: bool,
    settings_save_deadline: Option<std::time::Instant>,
    system_theme_dark: bool,
    system_theme_checked_at: std::time::Instant,
    applied_titlebar_dark: Option<bool>,
    history: MetricHistory,
    renaming: Option<String>,
    show_gui_event: Option<windows::Win32::Foundation::HANDLE>,
}

impl MonitorApp {
    pub fn new(
        settings: Settings,
        hardware: Arc<RwLock<Snapshot>>,
        extra: Arc<RwLock<ExtraSnapshot>>,
        llm: Arc<RwLock<LlmSnapshot>>,
        llm_settings: Arc<RwLock<Settings>>,
        shutdown: Arc<std::sync::atomic::AtomicBool>,
        launch_in_background: bool,
    ) -> Self {
        crate::updater::start_check();
        let system_theme_dark = crate::config::system_prefers_dark_theme();
        let overlay_settings = Arc::new(RwLock::new(settings.clone()));
        start_taskbar_refresh(
            overlay_settings.clone(),
            hardware.clone(),
            extra.clone(),
            llm.clone(),
            shutdown.clone(),
        );
        let menu = tray_icon::menu::Menu::new();
        let open = tray_icon::menu::MenuItem::new(
            crate::i18n::tr(settings.language, "Открыть"),
            true,
            None,
        );
        let web_dashboard = tray_icon::menu::MenuItem::new(
            crate::i18n::tr(settings.language, "Открыть веб-дашборд"),
            true,
            None,
        );
        let exit =
            tray_icon::menu::MenuItem::new(crate::i18n::tr(settings.language, "Выход"), true, None);
        let tray_open = open.id().clone();
        let tray_exit = exit.id().clone();
        let tray_web = web_dashboard.id().clone();
        let _ = menu.append_items(&[&open, &web_dashboard, &exit]);
        let icon_data = icon_data();
        let tray = tray_icon::Icon::from_rgba(icon_data.rgba, icon_data.width, icon_data.height)
            .ok()
            .and_then(|icon| {
                tray_icon::TrayIconBuilder::new()
                    .with_tooltip("M4Dash")
                    .with_icon(icon)
                    .with_menu(Box::new(menu))
                    .build()
                    .ok()
            });
        let launch_at_login = crate::startup::is_enabled();
        // Refresh the existing Run entry so installations created by earlier
        // versions also pass the background-only startup argument and drop the
        // pre-rename value name.
        if launch_at_login {
            let _ = crate::startup::set_enabled(true);
        }
        // Second instances signal this event when the user asks for the GUI
        // (desktop shortcut) while we are already running in the background.
        let show_gui_event = {
            use windows::{core::PCWSTR, Win32::System::Threading::CreateEventW};
            let name: Vec<u16> = "Local\\M4DashShowGui\0".encode_utf16().collect();
            unsafe { CreateEventW(None, true, false, PCWSTR(name.as_ptr())) }.ok()
        };
        Self {
            settings,
            hardware,
            extra,
            llm,
            llm_settings,
            overlay_settings,
            shutdown,
            tab: 0,
            status: String::new(),
            launch_at_login,
            active_language: None,
            tray,
            tray_open,
            tray_exit,
            tray_web,
            exiting: false,
            initial_visibility_pending: true,
            launch_in_background,
            tray_actions: Arc::new(std::sync::atomic::AtomicU8::new(0)),
            tray_handlers_registered: false,
            settings_save_deadline: None,
            system_theme_dark,
            system_theme_checked_at: std::time::Instant::now(),
            applied_titlebar_dark: None,
            history: MetricHistory::default(),
            renaming: None,
            show_gui_event,
        }
    }
    fn save(&mut self) {
        self.status = match self.settings.save() {
            Ok(()) => crate::i18n::tr(
                self.settings.language,
                "Изменения автоматически сохранены рядом с приложением",
            )
            .into(),
            Err(e) => format!(
                "{}: {e}",
                crate::i18n::tr(self.settings.language, "Ошибка сохранения")
            ),
        };
    }
    fn update_autostart(&mut self, enabled: bool) {
        match crate::startup::set_enabled(enabled) {
            Ok(()) => {
                self.launch_at_login = enabled;
                self.status = if enabled {
                    crate::i18n::tr(self.settings.language, "Автозапуск включён")
                } else {
                    crate::i18n::tr(self.settings.language, "Автозапуск выключен")
                }
                .into();
            }
            Err(e) => {
                self.status = format!(
                    "{}: {e}",
                    crate::i18n::tr(self.settings.language, "Не удалось изменить автозапуск")
                )
            }
        }
    }
    fn name(&self, key: &str, fallback: &str) -> String {
        self.settings
            .custom_names
            .get(key)
            .filter(|s| !s.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| fallback.into())
    }
    fn name_editor(
        &mut self,
        ui: &mut egui::Ui,
        dark: bool,
        key: &str,
        fallback: &str,
        size: f32,
    ) {
        let language = self.settings.language;
        if self.renaming.as_deref() == Some(key) {
            let value = self.settings.custom_names.entry(key.into()).or_default();
            let response = ui.add(
                egui::TextEdit::singleline(value)
                    .hint_text(fallback)
                    .desired_width(160.0),
            );
            if response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.renaming = None;
            }
        } else {
            let text = self.name(key, fallback);
            let response = ui.add(
                egui::Label::new(egui::RichText::new(text).size(size).strong())
                    .sense(egui::Sense::click()),
            );
            if response.double_clicked() {
                self.renaming = Some(key.into());
            }
            response.on_hover_text(crate::i18n::tr(
                language,
                "Двойной клик — переименовать",
            ));
            let _ = dark;
        }
    }
}

impl Drop for MonitorApp {
    fn drop(&mut self) {
        if let Some(event) = self.show_gui_event.take() {
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(event);
            }
        }
        if let Err(error) = self.settings.save() {
            tracing::warn!("Could not save portable settings on exit: {error}");
        }
        self.shutdown
            .store(true, std::sync::atomic::Ordering::Release);
    }
}

pub fn icon_data() -> egui::IconData {
    egui::IconData {
        rgba: include_bytes!("../assets/icons/app-64.rgba").to_vec(),
        width: 64,
        height: 64,
    }
}

impl eframe::App for MonitorApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Fully transparent for Acrylic/Mica backdrop.
        // egui expects sRGB gamma-space 0-1 floats.
        [0.0, 0.0, 0.0, 0.0]
    }
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        use std::sync::atomic::Ordering;
        let language = self.settings.language;
        let previous_settings = self.settings.clone();
        if let Ok(mut overlay_settings) = self.overlay_settings.write() {
            *overlay_settings = self.settings.clone();
        }
        if let Ok(mut llm_settings) = self.llm_settings.write() {
            *llm_settings = self.settings.clone();
        }
        if !self.tray_handlers_registered {
            self.tray_handlers_registered = true;
            let actions = self.tray_actions.clone();
            let open_id = self.tray_open.clone();
            let exit_id = self.tray_exit.clone();
            let web_id = self.tray_web.clone();
            let wake = ctx.clone();
            tray_icon::menu::MenuEvent::set_event_handler(Some(
                move |event: tray_icon::menu::MenuEvent| {
                    let flag = if event.id == open_id {
                        1
                    } else if event.id == exit_id {
                        2
                    } else if event.id == web_id {
                        3
                    } else {
                        0
                    };
                    if flag != 0 {
                        actions.fetch_or(flag, Ordering::Release);
                        // A hidden winit window may not receive redraws. Make it
                        // visible through Win32 first so egui can process the action.
                        wake_native_window();
                        wake.request_repaint();
                    }
                },
            ));
            let actions = self.tray_actions.clone();
            let wake = ctx.clone();
            tray_icon::TrayIconEvent::set_event_handler(Some(move |event| {
                if matches!(
                    event,
                    tray_icon::TrayIconEvent::DoubleClick {
                        button: tray_icon::MouseButton::Left,
                        ..
                    }
                ) {
                    actions.fetch_or(1, Ordering::Release);
                    wake_native_window();
                    wake.request_repaint();
                }
            }));
        }
        if self.initial_visibility_pending {
            self.initial_visibility_pending = false;
            // Background start (Windows logon) must never flash the GUI; the
            // tray icon is the way back. Manual launches pass no flag and show
            // the window normally.
            if self.launch_in_background {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
        }
        // A second instance launched from the desktop shortcut asks us to show
        // the GUI through this event; egui then performs the visibility change
        // itself, which keeps winit state consistent.
        if let Some(event) = self.show_gui_event {
            use windows::Win32::System::Threading::{ResetEvent, WaitForSingleObject};
            const WAIT_OBJECT_0: u32 = 0x00000000;
            use windows::Win32::Foundation::WAIT_EVENT;
            let signaled = unsafe { WaitForSingleObject(event, 0) } == WAIT_EVENT(WAIT_OBJECT_0);
            if signaled {
                unsafe {
                    let _ = ResetEvent(event);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        let actions =
            self.tray_actions.swap(0, Ordering::AcqRel) | TASKBAR_ACTION.swap(0, Ordering::AcqRel);
        if crate::updater::update_ready() {
            self.exiting = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if actions & 2 != 0 {
            self.exiting = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if actions & 3 != 0 {
            // Open web dashboard (flag 3) or show GUI (flag 1)
            if actions & 3 != 0 {
                crate::platform::windows::tray::open_web_dashboard();
            }
            if actions & 1 != 0 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
        if ctx.input(|input| input.viewport().close_requested())
            && !self.exiting
            && self.tray.is_some()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        ctx.request_repaint_after(Duration::from_millis(self.settings.refresh_ms.max(200)));
        if self.system_theme_checked_at.elapsed() >= Duration::from_secs(1) {
            if self.settings.theme_mode == ThemeMode::System {
                self.system_theme_dark = crate::config::system_prefers_dark_theme();
            }
            self.system_theme_checked_at = std::time::Instant::now();
        }
        if self.active_language != Some(language) {
            apply_windows_ui_style(ctx, language);
            self.active_language = Some(language);
        }
        let s = self.hardware.read().map(|v| v.clone()).unwrap_or_default();
        let x = self.extra.read().map(|v| v.clone()).unwrap_or_default();
        let l = self.llm.read().map(|v| v.clone()).unwrap_or_default();
        self.history.push(&s, &l);
        let items = grouped_items(&self.settings, taskbar_items(&self.settings, &s, &x, &l));
        let order = ordered_keys(&mut self.settings.taskbar_order, &items);
        let visible: Vec<(String, u16)> = order
            .iter()
            .filter_map(|k| {
                items
                    .iter()
                    .find(|(id, _, _)| id == k)
                    .filter(|(_, a, b)| !a.is_empty() || !b.is_empty())
                    .map(|(id, a, b)| {
                        let width = id
                            .strip_prefix("group:")
                            .and_then(|x| x.parse::<usize>().ok())
                            .and_then(|index| self.settings.layout_groups.get(index))
                            .map(|group| group.width_chars)
                            .unwrap_or(28);
                        (format!("{a}\n{b}"), width)
                    })
            })
            .collect();
        if self.settings.show_taskbar {
            crate::taskbar::show_text_overlay(
                ctx,
                visible,
                self.settings.font_size,
                self.settings.text_color,
                &self.settings.font_family,
                self.settings.column_spacing_px,
                self.settings
                    .custom_fonts
                    .get(&self.settings.font_family)
                    .map(|file| portable_font_dir().join(file))
                    .as_deref(),
            );
        } else {
            crate::taskbar::hide_text_overlay();
        }

        let dark = self.settings.theme_mode.is_dark(self.system_theme_dark);
        // Semi-transparent panels for Acrylic backdrop
        let panel_frame = egui::Frame::new().fill(if dark { DARK_BG.gamma_multiply(0.85) } else { LIGHT_BG.gamma_multiply(0.85) });
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(if dark { DARK_BG.gamma_multiply(0.85) } else { LIGHT_BG.gamma_multiply(0.85) })
                    .inner_margin(egui::Margin::symmetric(24, 12)),
            )
            .show(ctx, |ui| {
                // Top row: logo + title + version
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, egui::CornerRadius::same(10), ACCENT);
                    draw_icon(
                        ui.painter(),
                        rect.shrink(7.0),
                        IconKind::Pulse,
                        egui::Color32::from_rgb(20, 16, 12),
                    );
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("M4Dash").size(24.0).strong());
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("Windows 11 x64")
                            .size(13.0)
                            .color(muted_color(dark)),
                    );
                });
                ui.add_space(10.0);
                // Navigation tabs
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let tabs = [
                        (IconKind::Pulse, "Датчики"),
                        (IconKind::Grid, "Расположение"),
                        (IconKind::Llm, "LLM"),
                        (IconKind::Gear, "Общие"),
                    ];
                    for (i, (icon, title)) in tabs.iter().enumerate() {
                        let active = self.tab == i;
                        let text = crate::i18n::tr(language, title);
                        let galley = ui.painter().layout_no_wrap(
                            text.to_owned(),
                            egui::FontId::proportional(14.0),
                            if active {
                                egui::Color32::from_rgb(24, 18, 12)
                            } else {
                                dim_color(dark)
                            },
                        );
                        let width = galley.size().x + 52.0;
                        let (rect, response) = ui.allocate_exact_size(
                            egui::vec2(width, 36.0),
                            egui::Sense::click(),
                        );
                        if response.clicked() {
                            self.tab = i;
                        }
                        let fill = if active {
                            ACCENT
                        } else if response.hovered() {
                            accent_dim(self.settings.accent_color, dark)
                        } else {
                            egui::Color32::TRANSPARENT
                        };
                        ui.painter().rect_filled(rect, egui::CornerRadius::same(11), fill);
                        let icon_rect = egui::Rect::from_center_size(
                            egui::pos2(rect.left() + 20.0, rect.center().y),
                            egui::vec2(16.0, 16.0),
                        );
                        draw_icon(
                            ui.painter(),
                            icon_rect,
                            *icon,
                            if active {
                                egui::Color32::from_rgb(24, 18, 12)
                            } else {
                                dim_color(dark)
                            },
                        );
                        ui.painter().galley(
                            egui::pos2(rect.left() + 36.0, rect.center().y - galley.size().y / 2.0),
                            galley,
                            if active {
                                egui::Color32::from_rgb(24, 18, 12)
                            } else {
                                dim_color(dark)
                            },
                        );
                    }
                });
            });
        egui::CentralPanel::default().frame(panel_frame).show(ctx, |ui| {
            // No decorative background — Acrylic/Mica backdrop handles the visual effect.
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(6.0);
                match self.tab {
                    0 => self.sensor_page(ui, &s, &x, &l, dark),
                    1 => self.layout_page(ui, &s, &x, dark),
                    2 => self.llm_page(ui, &l, dark),
                    _ => self.general_page(ui, dark),
                }
                if !self.status.is_empty() {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(&self.status).color(dim_color(dark)));
                }
                ui.add_space(10.0);
            });
        });
        if self.settings != previous_settings {
            self.settings_save_deadline =
                Some(std::time::Instant::now() + Duration::from_millis(350));
        }
        if self
            .settings_save_deadline
            .is_some_and(|deadline| std::time::Instant::now() >= deadline)
        {
            self.settings_save_deadline = None;
            self.save();
        }
        if self.applied_titlebar_dark != Some(dark) && set_windows_titlebar_theme(dark) {
            self.applied_titlebar_dark = Some(dark);
        }
        // Apply DWM backdrop (Acrylic/Mica/Glass) on Windows.
        #[cfg(windows)]
        {
            use windows::Win32::Foundation::HWND;
            if let Ok(handle) = frame.window_handle() {
                // Safety: handle is valid while frame lives.
                let raw = unsafe { handle.as_raw() };
                if let raw_window_handle::RawWindowHandle::Win32(win32) = raw {
                    let hwnd_ptr = win32.hwnd.get() as *mut core::ffi::c_void;
                    let backdrop_hwnd = HWND(hwnd_ptr);
                    let _ = apply_backdrop(backdrop_hwnd, self.settings.backdrop_type);
                }
            }
        }
        let visuals = m4_visuals(dark, self.settings.accent_color);
        if ctx.style().visuals != visuals {
            ctx.set_visuals(visuals);
        }
    }
}

fn m4_visuals(dark: bool, accent: [u8; 3]) -> egui::Visuals {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let (background, control, border, foreground, dim) = if dark {
        (DARK_BG, DARK_CARD, DARK_BORDER.gamma_multiply(0.1), DARK_TEXT, DARK_TEXT_DIM)
    } else {
        (LIGHT_BG, LIGHT_CARD, LIGHT_BORDER, LIGHT_TEXT, LIGHT_TEXT_DIM)
    };
    // For Acrylic: semi-transparent fills so backdrop shows through.
    // Text/icons remain opaque via override_text_color.
    visuals.window_fill = background.gamma_multiply(0.85);
    visuals.panel_fill = background.gamma_multiply(0.85);
    visuals.window_stroke = egui::Stroke::new(1.0_f32, border);
    visuals.override_text_color = Some(foreground);
    visuals.extreme_bg_color = control;
    visuals.code_bg_color = control;
    visuals.faint_bg_color = if dark {
        egui::Color32::from_rgb(22, 23, 28)
    } else {
        egui::Color32::from_rgb(247, 247, 249)
    };
    visuals.hyperlink_color = accent_color(accent, dark);
    visuals.selection.bg_fill = accent_color(accent, dark);
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, foreground);
    visuals.widgets.noninteractive.bg_fill = background;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, border);
    visuals.widgets.noninteractive.fg_stroke.color = foreground;
    visuals.widgets.inactive.bg_fill = control;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, border);
    visuals.widgets.inactive.fg_stroke.color = foreground;
    visuals.widgets.hovered.bg_fill = accent_dim(accent, dark);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, accent_color(accent, dark));
    visuals.widgets.hovered.fg_stroke.color = foreground;
    visuals.widgets.active.bg_fill = accent_dim(accent, dark);
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent_color(accent, dark));
    visuals.widgets.active.fg_stroke.color = foreground;
    visuals.widgets.open.bg_fill = control;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, accent_color(accent, dark));
    visuals.widgets.open.fg_stroke.color = foreground;
    let _ = dim;
    visuals
}

fn set_windows_titlebar_theme(dark: bool) -> bool {
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::COLORREF,
            Graphics::Dwm::{
                DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
            },
            UI::WindowsAndMessaging::FindWindowW,
        },
    };

    let title: Vec<u16> = "M4Dash\0".encode_utf16().collect();
    let Ok(hwnd) = (unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())) }) else {
        return false;
    };
    let (caption_rgb, text_rgb) = if dark {
        ([16, 16, 20], [244, 244, 245])
    } else {
        ([240, 240, 243], [24, 24, 28])
    };
    let to_colorref =
        |rgb: [u8; 3]| COLORREF(rgb[0] as u32 | ((rgb[1] as u32) << 8) | ((rgb[2] as u32) << 16));
    let caption = to_colorref(caption_rgb);
    let text = to_colorref(text_rgb);
    let dark_mode = i32::from(dark);
    unsafe {
        // Keep the native title bar aligned with the app's explicit theme,
        // even when the Windows-wide appearance is set to the opposite mode.
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_mode as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            (&caption as *const COLORREF).cast(),
            std::mem::size_of::<COLORREF>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            (&text as *const COLORREF).cast(),
            std::mem::size_of::<COLORREF>() as u32,
        );
    }
    true
}

/// Apply DWM backdrop type to the M4Dash window.
/// Returns true if the backdrop was applied successfully.
fn apply_backdrop(hwnd: windows::Win32::Foundation::HWND, backdrop: crate::config::BackdropType) -> bool {
    use windows::{
        core::PCWSTR,
        Win32::Graphics::Dwm::{
            DwmExtendFrameIntoClientArea, DwmGetWindowAttribute, DwmSetWindowAttribute,
            DWMWA_EXTENDED_FRAME_BOUNDS, DWMWA_SYSTEMBACKDROP_TYPE,
            DWMSBT_AUTO, DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW, DWMSBT_TRANSIENTWINDOW,
        },
        Win32::UI::WindowsAndMessaging::FindWindowW,
        Win32::UI::Controls::MARGINS,
    };

    // If we already have an HWND, use it; otherwise find by title.
    let target_hwnd = if hwnd.0.is_null() {
        let title: Vec<u16> = "M4Dash\0".encode_utf16().collect();
        match unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())) } {
            Ok(h) => h,
            Err(_) => return false,
        }
    } else {
        hwnd
    };

    let backdrop_type = match backdrop {
        crate::config::BackdropType::Auto => DWMSBT_AUTO.0,
        crate::config::BackdropType::None => DWMSBT_NONE.0,
        crate::config::BackdropType::Glass => DWMSBT_MAINWINDOW.0,
        crate::config::BackdropType::Acrylic => DWMSBT_TRANSIENTWINDOW.0,
        crate::config::BackdropType::Mica => DWMSBT_TABBEDWINDOW.0,
        crate::config::BackdropType::Solid => DWMSBT_NONE.0,
    };

    unsafe {
        // Apply backdrop type
        let result = DwmSetWindowAttribute(
            target_hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&backdrop_type as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
        if result.is_err() {
            return false;
        }

        // Verify the value was applied
        let mut current_backdrop: i32 = 0;
        let verify = DwmGetWindowAttribute(
            target_hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&mut current_backdrop as *mut i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
        if verify.is_err() || current_backdrop != backdrop_type {
            // Backdrop not supported (e.g. Windows 10 without updates)
            // Fall back to semi-transparent window fill handled by egui.
            return false;
        }

        // Extend frame into client area for titlebar blending
        let margins = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
        let _ = DwmExtendFrameIntoClientArea(target_hwnd, &margins);

        true
    }
}

fn wake_native_window() {
    use windows::{
        core::PCWSTR,
        Win32::UI::WindowsAndMessaging::{
            FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
        },
    };
    let title: Vec<u16> = "M4Dash\0".encode_utf16().collect();
    if let Ok(hwnd) = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())) } {
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

fn apply_windows_ui_style(ctx: &egui::Context, language: crate::config::Language) {
    // The selected font and point size belong to the taskbar overlay. Keep the
    // settings window independent and use the familiar Windows UI typeface.
    let file = "segoeui.ttf";
    let path = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"))
        .join("Fonts")
        .join(file);
    let mut fonts = egui::FontDefinitions::default();
    match std::fs::read(&path) {
        Ok(bytes) => {
            let key = "m4-windows-ui-font";
            fonts.font_data.insert(
                key.to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, key.to_owned());
        }
        Err(error) => tracing::warn!("Could not load font {}: {error}", path.display()),
    }
    add_language_font_fallback(&mut fonts, language);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    for (text_style, size) in [
        (egui::TextStyle::Body, 15.0),
        (egui::TextStyle::Button, 15.0),
        (egui::TextStyle::Small, 12.5),
        (egui::TextStyle::Heading, 20.0),
        (egui::TextStyle::Monospace, 15.0),
        (egui::TextStyle::Name("Heading".into()), 24.0),
    ] {
        style
            .text_styles
            .insert(text_style, egui::FontId::proportional(size));
    }
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    ctx.set_style(style);
}

fn add_language_font_fallback(
    fonts: &mut egui::FontDefinitions,
    language: crate::config::Language,
) {
    let (filename, key) = match language {
        crate::config::Language::Chinese => ("msyh.ttc", "m4-language-fallback-chinese"),
        crate::config::Language::Persian => ("arial.ttf", "m4-language-fallback-persian"),
        _ => return,
    };
    let path = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"))
        .join("Fonts")
        .join(filename);
    let Ok(bytes) = std::fs::read(&path) else {
        tracing::warn!("Could not load language fallback font {}", path.display());
        return;
    };
    fonts.font_data.insert(
        key.into(),
        std::sync::Arc::new(egui::FontData::from_owned(bytes)),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        let fonts_for_family = fonts.families.entry(family).or_default();
        if !fonts_for_family.iter().any(|entry| entry == key) {
            fonts_for_family.insert(1.min(fonts_for_family.len()), key.into());
        }
    }
}

fn portable_font_dir() -> PathBuf {
    crate::config::Settings::data_dir()
        .ok()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("fonts")
}

fn install_custom_font(source: &Path) -> anyhow::Result<(String, String)> {
    let extension = source
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    anyhow::ensure!(
        extension == "ttf" || extension == "otf",
        "поддерживаются TTF и OTF"
    );
    let bytes = std::fs::read(source)?;
    let face = ttf_parser::Face::parse(&bytes, 0).map_err(|error| {
        anyhow::anyhow!("файл шрифта повреждён или не поддерживается: {error:?}")
    })?;
    let family = face
        .names()
        .into_iter()
        .filter(|name| {
            name.name_id == ttf_parser::name_id::TYPOGRAPHIC_FAMILY
                || name.name_id == ttf_parser::name_id::FAMILY
        })
        .find_map(|name| name.to_string())
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| anyhow::anyhow!("в файле не найдено имя семейства шрифта"))?;

    let directory = portable_font_dir();
    std::fs::create_dir_all(&directory)?;
    let stem = source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("custom-font");
    let mut filename = format!("{stem}.{extension}");
    let mut suffix = 2;
    while directory.join(&filename).exists() {
        filename = format!("{stem}-{suffix}.{extension}");
        suffix += 1;
    }
    std::fs::copy(source, directory.join(&filename))?;
    Ok((family, filename))
}

fn choose_font_file(language: crate::config::Language) -> anyhow::Result<Option<PathBuf>> {
    use windows::{
        core::{PCWSTR, PWSTR},
        Win32::{
            Foundation::HWND,
            UI::Controls::Dialogs::{
                GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
                OFN_PATHMUSTEXIST, OPENFILENAMEW,
            },
        },
    };

    let filter: Vec<u16> = "Font files (*.ttf;*.otf)\0*.ttf;*.otf\0All files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = format!("{}\0", crate::i18n::tr(language, "Добавить шрифт в M4Dash"))
        .encode_utf16()
        .collect();
    let mut buffer = vec![0u16; 32_768];
    let mut dialog = OPENFILENAMEW::default();
    dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    dialog.hwndOwner = HWND::default();
    dialog.lpstrFilter = PCWSTR(filter.as_ptr());
    dialog.lpstrFile = PWSTR(buffer.as_mut_ptr());
    dialog.nMaxFile = buffer.len() as u32;
    dialog.lpstrTitle = PCWSTR(title.as_ptr());
    dialog.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    if !unsafe { GetOpenFileNameW(&mut dialog) }.as_bool() {
        return Ok(None);
    }
    let end = buffer
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(buffer.len());
    Ok(Some(PathBuf::from(std::ffi::OsString::from_wide(
        &buffer[..end],
    ))))
}

impl MonitorApp {
    fn page_title(&self, ui: &mut egui::Ui, dark: bool, title: &str, badge_text: Option<&str>) {
        let language = self.settings.language;
        // SAFETY: tr() returns &'static str; the lifetime is valid for the entire program.
        let title_str: &'static str = unsafe { std::mem::transmute(title) };
        let title_str = crate::i18n::tr(language, title_str);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(title_str).size(22.0).strong());
            if let Some(text) = badge_text {
                // SAFETY: tr() returns &'static str; the lifetime is valid for the entire program.
                let badge_str: &'static str = unsafe { std::mem::transmute(text) };
                let badge_str = crate::i18n::tr(language, badge_str);
                badge(ui, dark, self.settings.accent_color, badge_str);
            }
        });
    }

    fn sensor_page(
        &mut self,
        ui: &mut egui::Ui,
        s: &Snapshot,
        x: &ExtraSnapshot,
        l: &LlmSnapshot,
        dark: bool,
    ) {
        let language = self.settings.language;
        self.page_title(
            ui,
            dark,
            "Датчики и обнаруженное оборудование",
            Some("Автообнаружение"),
        );
        ui.label(
            egui::RichText::new(crate::i18n::tr(
                language,
                "Оборудование определяется автоматически; выберите блоки и устройства для панели задач.",
            ))
            .color(muted_color(dark))
            .size(13.0),
        );
        ui.add_space(14.0);

        let spacing = 16.0;
        // Row 1: CPU (50%) + GPU (50%)
        let half = (ui.available_width() - spacing) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            self.cpu_card(ui, s, x, dark, half);
            self.gpu_card(ui, s, dark, half);
        });
        ui.add_space(spacing);
        // Row 2: RAM (~28%) + Motherboard (~42%) + Fans (~30%)
        let third = (ui.available_width() - spacing * 2.0) / 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            self.ram_card(ui, s, x, dark, third);
            self.motherboard_card(ui, x, dark, third);
            self.fans_card(ui, x, dark, third);
        });
        ui.add_space(spacing);
        // Row 3: Disks (50%) + Network (50%)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            self.disks_card(ui, s, dark, half);
            self.network_card(ui, s, dark, half);
        });
        ui.add_space(spacing);
        self.llm_card(ui, l, dark);
    }

    fn card_shell(
        &mut self,
        ui: &mut egui::Ui,
        dark: bool,
        width: f32,
        accent: [u8; 3],
        surface_opacity: f32,
        glass_intensity: f32,
        add: impl FnOnce(&mut MonitorApp, &mut egui::Ui),
    ) {
        let max_h = ui.available_height().min(520.0);
        ui.allocate_ui_with_layout(
            egui::vec2(width, max_h),
            egui::Layout::default().with_cross_align(egui::Align::Center),
            |ui| {
                card_frame(dark, accent, surface_opacity, glass_intensity).show(ui, |ui| {
                    ui.set_min_width((width - 32.0).max(80.0));
                    add(self, ui);
                });
            },
        );
    }

    fn card_header(
        &mut self,
        ui: &mut egui::Ui,
        dark: bool,
        icon: IconKind,
        checked: &mut bool,
        key: &str,
        fallback: &str,
        temp: Option<String>,
    ) {
        ui.horizontal(|ui| {
            ui.checkbox(checked, "");
            icon_box(ui, dark, self.settings.accent_color, icon);
            ui.vertical(|ui| {
                self.name_editor(ui, dark, key, fallback, 16.0);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(temp) = temp {
                    temp_badge(ui, dark, temp);
                }
            });
        });
    }

    fn cpu_card(&mut self, ui: &mut egui::Ui, s: &Snapshot, x: &ExtraSnapshot, dark: bool, width: f32) {
        let language = self.settings.language;
        let mut show = self.settings.show_cpu;
        let temp = x
            .cpu_temperature_c
            .map(|v| format!("{v:.0}°C"));
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, width, accent, surface_opacity, glass_intensity, |app, ui| {
            app.card_header(ui, dark, IconKind::Cpu, &mut show, "cpu", "CPU", temp);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {} {}",
                            s.cpu_name,
                            s.cpu_threads,
                            crate::i18n::tr(language, "потоков")
                        ))
                        .color(muted_color(dark))
                        .size(13.0),
                    );
                    ui.label(
                        egui::RichText::new(format!("{:.0} МГц", s.cpu_frequency_mhz))
                            .color(muted_color(dark))
                            .size(13.0),
                    );
                    if let Some(error) = &x.provider_error {
                        ui.colored_label(
                            STATUS_ERR,
                            format!(
                                "{}: {error}",
                                crate::i18n::tr(language, "Провайдер датчиков")
                            ),
                        );
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(crate::i18n::tr(language, "Загрузка"))
                                .color(muted_color(dark))
                                .size(12.0),
                        );
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", s.cpu_usage))
                                .size(28.0)
                                .strong(),
                        );
                    });
                });
            });
            ui.add_space(8.0);
            progress_bar_gradient(ui, dark, s.cpu_usage / 100.0, 8.0);
            ui.add_space(8.0);
            let history = app_history_clone(app, HistoryKind::Cpu);
            sparkline(ui, &history, 36.0, 100.0, accent, dark);
        });
        self.settings.show_cpu = show;
    }

    fn gpu_card(&mut self, ui: &mut egui::Ui, s: &Snapshot, dark: bool, width: f32) {
        let language = self.settings.language;
        let mut show = self.settings.show_gpu;
        let temp = s.gpu_temp_c.map(|v| format!("{v}°C"));
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, width, accent, surface_opacity, glass_intensity, |app, ui| {
            app.card_header(ui, dark, IconKind::Gpu, &mut show, "gpu", "NVIDIA GPU", temp);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(
                            language,
                            "Загрузка {} · VRAM {}/{} МиБ",
                        ))
                        .color(muted_color(dark))
                        .size(13.0),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(crate::i18n::tr(language, "Загрузка"))
                                .color(muted_color(dark))
                                .size(12.0),
                        );
                        let load = s.gpu_utilization_pct.map(|v| v as f32).unwrap_or(0.0);
                        ui.label(
                            egui::RichText::new(format!("{load:.0}%"))
                                .size(28.0)
                                .strong(),
                        );
                    });
                });
            });
            ui.add_space(8.0);
            let load = s.gpu_utilization_pct.map(|v| v as f32).unwrap_or(0.0);
            progress_bar_gradient(ui, dark, load / 100.0, 8.0);
            ui.add_space(8.0);
            let history = app_history_clone(app, HistoryKind::Gpu);
            sparkline(ui, &history, 36.0, 100.0, accent, dark);
        });
        self.settings.show_gpu = show;
    }

    fn ram_card(&mut self, ui: &mut egui::Ui, s: &Snapshot, x: &ExtraSnapshot, dark: bool, width: f32) {
        let language = self.settings.language;
        let mut show = self.settings.show_ram;
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, width, accent, surface_opacity, glass_intensity, |app, ui| {
            app.card_header(ui, dark, IconKind::Ram, &mut show, "ram", "RAM", None);
            ui.add_space(10.0);
            let used = s.ram_used_bytes as f64 / 1073741824.0;
            let total = s.ram_total_bytes as f64 / 1073741824.0;
            let subtitle = format!(
                "{}{} · {:.1} {}",
                x.memory_type.as_deref().unwrap_or("RAM"),
                x.memory_speed_mhz
                    .map(|mhz| format!(" {} МГц", mhz))
                    .unwrap_or_default(),
                total,
                crate::i18n::tr(language, "ГиБ")
            );
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(subtitle).color(muted_color(dark)).size(13.0));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(ram_usage_percent(s))
                                .size(28.0)
                                .strong(),
                        );
                    });
                });
            });
            ui.add_space(8.0);
            let fraction = if s.ram_total_bytes == 0 {
                0.0
            } else {
                s.ram_used_bytes as f32 / s.ram_total_bytes as f32
            };
            progress_bar_gradient(ui, dark, fraction, 8.0);
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(format!("{used:.1} / {total:.1} {}", crate::i18n::tr(language, "ГиБ")))
                    .color(muted_color(dark))
                    .size(12.0),
            );
        });
        self.settings.show_ram = show;
    }

    fn motherboard_card(&mut self, ui: &mut egui::Ui, x: &ExtraSnapshot, dark: bool, width: f32) {
        let language = self.settings.language;
        let mut show = self.settings.show_motherboard;
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, width, accent, surface_opacity, glass_intensity, |app, ui| {
            app.card_header(ui, dark, IconKind::Board, &mut show, "motherboard", "MBR", None);
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(
                    x.motherboard_name
                        .as_deref()
                        .unwrap_or(crate::i18n::tr(language, "Материнская плата не обнаружена")),
                )
                .color(muted_color(dark))
                .size(13.0),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for sensor in x
                    .motherboard_sensors
                    .iter()
                    .filter(|q| q.kind == "Temperature")
                {
                    let key = board_sensor_key(sensor);
                    let mut selected = app
                        .settings
                        .motherboard_sensor_visibility
                        .get(&key)
                        .copied()
                        .unwrap_or(false);
                    let label = format!("{} {:.0}°", sensor.name, sensor.value);
                    let response = chip(ui, dark, accent, &label, selected);
                    if response.clicked() {
                        selected = !selected;
                    }
                    app.settings
                        .motherboard_sensor_visibility
                        .insert(key, selected);
                }
            });
        });
        self.settings.show_motherboard = show;
    }

    fn fans_card(&mut self, ui: &mut egui::Ui, x: &ExtraSnapshot, dark: bool, width: f32) {
        let language = self.settings.language;
        let fans: Vec<_> = x
            .motherboard_sensors
            .iter()
            .filter(|q| q.kind == "Fan")
            .cloned()
            .collect();
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, width, accent, surface_opacity, glass_intensity, |app, ui| {
            ui.horizontal(|ui| {
                icon_box(ui, dark, accent, IconKind::Fan);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(crate::i18n::tr(language, "Вентиляторы")).size(16.0).strong());
                });
            });
            ui.add_space(10.0);
            if fans.is_empty() {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Вентиляторы не обнаружены"))
                        .color(muted_color(dark))
                        .size(13.0),
                );
            }
            for sensor in fans {
                let key = board_sensor_key(&sensor);
                let mut selected = app
                    .settings
                    .motherboard_sensor_visibility
                    .get(&key)
                    .copied()
                    .unwrap_or(false);
                let is_active = sensor.value > 0.0;
                ui.horizontal(|ui| {
                    ui.checkbox(&mut selected, "");
                    ui.label(
                        egui::RichText::new(&sensor.name)
                            .size(13.5)
                            .color(if is_active { DARK_TEXT } else { muted_color(dark) }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{:.0} об/мин", sensor.value))
                                .color(if is_active { DARK_TEXT } else { muted_color(dark) })
                                .size(13.0),
                        );
                    });
                });
                app.settings
                    .motherboard_sensor_visibility
                    .insert(key, selected);
            }
        });
    }

    fn disks_card(&mut self, ui: &mut egui::Ui, s: &Snapshot, dark: bool, width: f32) {
        let language = self.settings.language;
        let mut show = self.settings.show_disks;
        let disks = s.disks.clone();
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, width, accent, surface_opacity, glass_intensity, |app, ui| {
            app.card_header(ui, dark, IconKind::Disk, &mut show, "disks-title", "Диски", None);
            ui.label(
                egui::RichText::new(crate::i18n::tr_format(
                    language,
                    "{} устройств",
                    &[disks.len().to_string()],
                ))
                .color(muted_color(dark))
                .size(13.0),
            );
            ui.add_space(8.0);
            for d in &disks {
                let id = format!("disk:{}", d.id);
                let mut visible = app.settings.disk_visibility.get(&d.id).copied().unwrap_or(true);
                let mut selected_unit = app
                    .settings
                    .disk_speed_units
                    .get(&d.id)
                    .copied()
                    .unwrap_or_default();
                egui::Frame::new()
                    .fill(if dark {
                        DARK_INPUT
                    } else {
                        LIGHT_INPUT
                    })
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut visible, "");
                            ui.vertical(|ui| {
                                app.name_editor(ui, dark, &id, &d.name, 14.0);
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} · {:.1} {}",
                                        d.kind,
                                        d.total_bytes as f64 / 1073741824.0,
                                        crate::i18n::tr(language, "ГиБ")
                                    ))
                                    .color(muted_color(dark))
                                    .size(12.0),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                speed_unit_selector(ui, &format!("disk-speed-unit-{}", d.id), &mut selected_unit);
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} {:.2} {}",
                                            crate::i18n::tr(language, "Запись"),
                                            selected_unit.value(d.written_bytes_per_sec),
                                            selected_unit.label()
                                        ))
                                        .color(muted_color(dark))
                                        .size(12.0),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} {:.2} {}",
                                            crate::i18n::tr(language, "Чтение"),
                                            selected_unit.value(d.read_bytes_per_sec),
                                            selected_unit.label()
                                        ))
                                        .size(12.0),
                                    );
                                });
                            });
                        });
                    });
                ui.add_space(8.0);
                app.settings.disk_visibility.insert(d.id.clone(), visible);
                app.settings
                    .disk_speed_units
                    .insert(d.id.clone(), selected_unit);
            }
        });
        self.settings.show_disks = show;
    }

    fn network_card(&mut self, ui: &mut egui::Ui, s: &Snapshot, dark: bool, width: f32) {
        let language = self.settings.language;
        let mut show = self.settings.show_network;
        let networks = s.networks.clone();
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, width, accent, surface_opacity, glass_intensity, |app, ui| {
            app.card_header(ui, dark, IconKind::Network, &mut show, "network-title", "Сеть", None);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr_format(
                        language,
                        "{} подключений",
                        &[networks.len().to_string()],
                    ))
                    .color(muted_color(dark))
                    .size(13.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    speed_unit_selector(
                        ui,
                        "aggregate-network-speed-unit",
                        &mut app.settings.network_speed_unit,
                    );
                });
            });
            ui.add_space(8.0);
            for n in &networks {
                let mut visible = app
                    .settings
                    .network_visibility
                    .get(&n.name)
                    .copied()
                    .unwrap_or(true);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut visible, "");
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&n.name).size(13.5).strong());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "↑ {:.2} {}",
                                app.settings.network_speed_unit.value(n.sent_bytes_per_sec),
                                app.settings.network_speed_unit.label()
                            ))
                            .color(muted_color(dark))
                            .size(12.0),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "↓ {:.2} {}",
                                app.settings.network_speed_unit.value(n.received_bytes_per_sec),
                                app.settings.network_speed_unit.label()
                            ))
                            .size(12.0),
                        );
                    });
                });
                app.settings
                    .network_visibility
                    .insert(n.name.clone(), visible);
            }
            ui.add_space(6.0);
            let rx = app_history_clone(app, HistoryKind::NetRx);
            let tx = app_history_clone(app, HistoryKind::NetTx);
            sparkline(ui, &rx, 24.0, 0.5, accent, dark);
            sparkline(ui, &tx, 24.0, 0.5, accent, dark);
        });
        self.settings.show_network = show;
    }

    fn llm_card(&mut self, ui: &mut egui::Ui, l: &LlmSnapshot, dark: bool) {
        let language = self.settings.language;
        let mut show = self.settings.show_llm;
        let accent = self.settings.accent_color;
        let surface_opacity = self.settings.surface_opacity;
        let glass_intensity = self.settings.glass_intensity;
        self.card_shell(ui, dark, ui.available_width(), accent, surface_opacity, glass_intensity, |app, ui| {
            app.card_header(ui, dark, IconKind::Llm, &mut show, "llm", "LLM", None);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(
                            l.model
                                .as_deref()
                                .unwrap_or(crate::i18n::tr(language, "Модель не обнаружена")),
                        )
                        .color(muted_color(dark))
                        .size(13.0),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    phase_badge(ui, dark, accent, l.phase, language);
                    if let Some(v) = l.speed_tps {
                        ui.label(
                            egui::RichText::new(format!("{v:.1} {}", crate::i18n::tr(language, "токен/с")))
                                .size(15.0)
                                .strong(),
                        );
                    }
                });
            });
        });
        self.settings.show_llm = show;
    }

    fn layout_page(&mut self, ui: &mut egui::Ui, s: &Snapshot, x: &ExtraSnapshot, dark: bool) {
        let language = self.settings.language;
        self.page_title(ui, dark, "Порядок показателей в панели задач", None);
        ui.label(
            egui::RichText::new(crate::i18n::tr(
                language,
                "Здесь показаны только включённые блоки и устройства. Порядок сохраняется рядом с EXE.",
            ))
            .color(dim_color(dark))
            .size(13.0),
        );
        ui.add_space(14.0);
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(crate::i18n::tr(language, "Пользовательские группы")).size(16.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(
                            language,
                            "В каждой группе выберите верхнюю и нижнюю строку из включённых датчиков.",
                        ))
                        .color(muted_color(dark))
                        .size(12.0),
                    );
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Отступ между колонками"))
                        .color(muted_color(dark))
                        .size(13.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(
                        egui::Slider::new(&mut self.settings.column_spacing_px, 0..=100)
                            .text("")
                            .suffix(" px"),
                    );
                });
            });
            ui.separator();
            let mut choices: Vec<(String, String)> = Vec::new();
            for (enabled, key, label) in [
                (
                    self.settings.show_network,
                    "network:rx",
                    crate::i18n::tr(language, "Сеть ↓"),
                ),
                (
                    self.settings.show_network,
                    "network:tx",
                    crate::i18n::tr(language, "Сеть ↑"),
                ),
                (self.settings.show_cpu, "cpu", "CPU"),
                (self.settings.show_ram, "ram", "RAM"),
                (self.settings.show_gpu, "gpu", "GPU"),
                (self.settings.show_llm, "llm", "LLM"),
                (self.settings.show_motherboard, "motherboard", "MBR"),
            ] {
                if enabled {
                    choices.push((key.into(), label.into()));
                }
            }
            if self.settings.show_disks {
                for disk in &s.disks {
                    if self
                        .settings
                        .disk_visibility
                        .get(&disk.id)
                        .copied()
                        .unwrap_or(true)
                    {
                        let id = format!("disk:{}", disk.id);
                        choices.push((id.clone(), self.name(&id, &disk.name)));
                    }
                }
            }
            if self.settings.show_motherboard {
                for sensor in &x.motherboard_sensors {
                    let key = board_sensor_key(sensor);
                    if self
                        .settings
                        .motherboard_sensor_visibility
                        .get(&key)
                        .copied()
                        .unwrap_or(false)
                    {
                        let default_name = format!("{} {}", sensor.kind, sensor.name);
                        choices.push((key.clone(), self.name(&key, &default_name)));
                    }
                }
            }
            let mut delete = None;
            for (index, group) in self.settings.layout_groups.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr_format(
                            language,
                            "Группа {}",
                            &[format!("{}", index + 1)],
                        ))
                        .size(14.0)
                        .strong(),
                    );
                    if ui.button(crate::i18n::tr(language, "Удалить")).clicked() {
                        delete = Some(index);
                    }
                });
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Верхняя строка"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                group_row_checkboxes(ui, &mut group.first, &choices, language);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Нижняя строка"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                group_row_checkboxes(ui, &mut group.second, &choices, language);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(language, "Ширина"))
                            .color(muted_color(dark))
                            .size(12.0),
                    );
                    ui.add(
                        egui::Slider::new(&mut group.width_chars, 8..=80)
                            .text("")
                            .suffix(" симв."),
                    );
                });
                ui.separator();
            }
            if let Some(index) = delete {
                self.settings.layout_groups.remove(index);
                self.settings.taskbar_order.clear();
            }
            if ui
                .button(crate::i18n::tr(language, "+ Добавить группу"))
                .clicked()
            {
                self.settings
                    .layout_groups
                    .push(crate::config::LayoutGroup {
                        id: format!("group-{}", self.settings.layout_groups.len() + 1),
                        name: format!("Group {}", self.settings.layout_groups.len() + 1),
                        first: String::new(),
                        second: String::new(),
                        width_chars: 28,
                    });
            }
        });
        ui.add_space(14.0);
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(language, "Порядок групп")).size(16.0).strong());
            ui.add_space(8.0);
            let mut items: Vec<(String, String, String)> = Vec::new();
            for (index, _) in self.settings.layout_groups.iter().enumerate() {
                items.push((
                    format!("group:{index}"),
                    crate::i18n::tr_format(language, "Группа {}", &[format!("{}", index + 1)]),
                    String::new(),
                ));
            }
            if items.is_empty() {
                ui.weak(crate::i18n::tr(
                    language,
                    "Нет включённых блоков для панели задач.",
                ));
                return;
            }
            let keys = ordered_keys(&mut self.settings.taskbar_order, &items);
            for i in 0..keys.len() {
                let key = &keys[i];
                let label = items
                    .iter()
                    .find(|x| &x.0 == key)
                    .map(|x| x.1.as_str())
                    .unwrap_or(key);
                ui.horizontal(|ui| {
                    ui.label(label);
                    if ui.small_button("↑").clicked() && i > 0 {
                        self.settings.taskbar_order.swap(i, i - 1);
                    }
                    if ui.small_button("↓").clicked() && i + 1 < keys.len() {
                        self.settings.taskbar_order.swap(i, i + 1);
                    }
                });
            }
        });
    }

    fn llm_page(&mut self, ui: &mut egui::Ui, l: &LlmSnapshot, dark: bool) {
        let language = self.settings.language;
        self.page_title(ui, dark, "LLM", None);
        ui.add_space(14.0);
        // Live status card: model, phase (Prefill/Decode/…), speed, tokens.
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.horizontal(|ui| {
                icon_box(ui, dark, self.settings.accent_color, IconKind::Llm);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(
                            l.model
                                .as_deref()
                                .unwrap_or(crate::i18n::tr(language, "Модель не обнаружена")),
                        )
                        .size(18.0)
                        .strong(),
                    );
                    ui.label(
                        egui::RichText::new(match self.settings.llm_provider {
                            LlmProvider::Automatic => crate::i18n::tr(language, "Автоопределение"),
                            LlmProvider::LmStudio => "LM Studio",
                            LlmProvider::RustingStrata => "RustingStrata",
                        })
                        .color(muted_color(dark))
                        .size(13.0),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    phase_badge(ui, dark, self.settings.accent_color, l.phase, language);
                    if l.server_available {
                        ui.label(
                            egui::RichText::new("●").color(egui::Color32::from_rgb(80, 200, 80)).size(10.0),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("○").color(muted_color(dark)).size(10.0),
                        );
                    }
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(language, "Скорость"))
                            .color(muted_color(dark))
                            .size(13.0),
                    );
                    let speed = l
                        .speed_tps
                        .map(|v| format!("{v:.1}"))
                        .unwrap_or_else(|| "—".into());
                    ui.label(
                        egui::RichText::new(format!("{} {}", speed, crate::i18n::tr(language, "токен/с")))
                            .size(30.0)
                            .strong(),
                    );
                });
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(language, "Токены"))
                            .color(muted_color(dark))
                            .size(13.0),
                    );
                    let prompt = l
                        .tokens_prompt
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into());
                    let decoded = l
                        .tokens_decoded
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into());
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {} · {} {}",
                            crate::i18n::tr(language, "промпт"),
                            prompt,
                            crate::i18n::tr(language, "генерация"),
                            decoded
                        ))
                        .size(14.0),
                    );
                });
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(crate::i18n::tr(language, "Последняя генерация"))
                            .color(muted_color(dark))
                            .size(13.0),
                    );
                    let final_speed = l
                        .final_speed_tps
                        .map(|v| format!("{v:.1} {}", crate::i18n::tr(language, "токен/с")))
                        .unwrap_or_else(|| "—".into());
                    ui.label(egui::RichText::new(final_speed).size(14.0));
                });
            });
            ui.add_space(10.0);
            // Prefill / Decode TPS row
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Prefill"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                let pf = l.prefill_tps.map(|v| format!("{v:.1} t/s")).unwrap_or_else(|| "—".into());
                ui.label(egui::RichText::new(pf).size(12.0));
                ui.label(egui::RichText::new(" (last req)").size(9.0).color(muted_color(dark)));
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Decode"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                let dg = l.decode_tps.map(|v| format!("{v:.1} t/s")).unwrap_or_else(|| "—".into());
                ui.label(egui::RichText::new(dg).size(12.0));
                ui.label(egui::RichText::new(" (last req)").size(9.0).color(muted_color(dark)));
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Кэш"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                let ct = l.cached_tokens.map(|v| format!("{v}k")).unwrap_or_else(|| "—".into());
                ui.label(egui::RichText::new(ct).size(12.0));
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Контекст"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                let ctx = l.ctx_used.map(|v| format!("{v} / {}", l.ctx_total.unwrap_or(0))).unwrap_or_else(|| "—".into());
                ui.label(egui::RichText::new(ctx).size(12.0));
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "VRAM"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                let vram = l.vram_used.map(|v| format!("{:.1} / {:.0} ГБ", v as f64 / 1_073_741_824.0, l.vram_total.map(|t| t as f64 / 1_073_741_824.0).unwrap_or(0.0))).unwrap_or_else(|| "—".into());
                ui.label(egui::RichText::new(vram).size(12.0));
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Uptime"))
                        .color(muted_color(dark))
                        .size(12.0),
                );
                let up = l.uptime_s.map(|s| {
                    let h = s / 3600;
                    let m = (s % 3600) / 60;
                    format!("{h}ч {m}м")
                }).unwrap_or_else(|| "—".into());
                ui.label(egui::RichText::new(up).size(12.0));
                ui.add_space(16.0);
                if let Some(dev) = &l.device {
                    ui.label(
                        egui::RichText::new(dev.clone()).color(muted_color(dark)).size(12.0),
                    );
                }
            });
            if l.phase == LlmPhase::Pp {
                if let Some(pct) = l.progress_pct {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(format!("Prefill {:.0}%", pct))
                            .color(muted_color(dark))
                            .size(13.0),
                    );
                    progress_bar_gradient(ui, dark, pct / 100.0, 8.0);
                }
            }
            ui.add_space(10.0);
            let history = self.history.llm_tps.clone();
            sparkline(ui, &history, 42.0, 1.0, self.settings.accent_color, dark);
        });
        ui.add_space(14.0);
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(language, "Настройки LLM")).size(16.0).strong());
            ui.add_space(10.0);
            egui::ComboBox::from_label(crate::i18n::tr(language, "Провайдер LLM"))
                .selected_text(crate::i18n::tr(
                    language,
                    match self.settings.llm_provider {
                        LlmProvider::Automatic => "Автоопределение",
                        LlmProvider::LmStudio => "LM Studio",
                        LlmProvider::RustingStrata => "RustingStrata",
                    },
                ))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.settings.llm_provider,
                        LlmProvider::Automatic,
                        crate::i18n::tr(language, "Автоопределение"),
                    );
                    ui.selectable_value(
                        &mut self.settings.llm_provider,
                        LlmProvider::LmStudio,
                        "LM Studio",
                    );
                    ui.selectable_value(
                        &mut self.settings.llm_provider,
                        LlmProvider::RustingStrata,
                        "RustingStrata",
                    );
                });
            if self.settings.llm_provider != LlmProvider::RustingStrata {
                ui.label(crate::i18n::tr(language, "Адрес API LM Studio"));
                ui.text_edit_singleline(&mut self.settings.llm_api);
                ui.label(crate::i18n::tr(
                    language,
                    "Путь к lms.exe (пусто — автообнаружение)",
                ));
                ui.text_edit_singleline(&mut self.settings.lms_path);
            }
            if self.settings.llm_provider != LlmProvider::LmStudio {
                ui.label(crate::i18n::tr(language, "Адрес API RustingStrata"));
                ui.text_edit_singleline(&mut self.settings.strata_api);
                ui.weak(crate::i18n::tr(
                    language,
                    "В RustingStrata модель берётся из API, а скорость измеряется по счётчику генерации.",
                ));
            }
            if self.settings.llm_provider == LlmProvider::Automatic {
                ui.weak(crate::i18n::tr(
                    language,
                    "Авто: сначала RustingStrata, затем LM Studio.",
                ));
            }
        });
    }

    fn general_page(&mut self, ui: &mut egui::Ui, dark: bool) {
        let language = self.settings.language;
        self.page_title(ui, dark, "Общие настройки", None);
        ui.add_space(14.0);
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(language, "Основные настройки")).size(16.0).strong());
            ui.add_space(10.0);
            egui::ComboBox::from_label(crate::i18n::tr(language, "Язык"))
                .selected_text(language.label())
                .show_ui(ui, |ui| {
                    for option in crate::config::Language::ALL {
                        ui.selectable_value(&mut self.settings.language, option, option.label());
                    }
                });
            egui::ComboBox::from_label(crate::i18n::tr(language, "Тема приложения"))
                .selected_text(crate::i18n::tr(
                    language,
                    match self.settings.theme_mode {
                        ThemeMode::System => "Как в системе",
                        ThemeMode::Light => "Светлая",
                        ThemeMode::Dark => "Тёмная",
                    },
                ))
                .show_ui(ui, |ui| {
                    for (mode, label) in [
                        (ThemeMode::System, "Как в системе"),
                        (ThemeMode::Light, "Светлая"),
                        (ThemeMode::Dark, "Тёмная"),
                    ] {
                        ui.selectable_value(
                            &mut self.settings.theme_mode,
                            mode,
                            crate::i18n::tr(language, label),
                        );
                    }
                });
            // Backdrop type (Windows only)
            #[cfg(windows)]
            {
                egui::ComboBox::from_label(crate::i18n::tr(language, "Фон окна (Acrylic/Mica)"))
                    .selected_text(match self.settings.backdrop_type {
                        crate::config::BackdropType::Auto => "Авто",
                        crate::config::BackdropType::None => "Без фона",
                        crate::config::BackdropType::Glass => "Glass",
                        crate::config::BackdropType::Acrylic => "Acrylic",
                        crate::config::BackdropType::Mica => "Mica",
                        crate::config::BackdropType::Solid => "Сплошной",
                    })
                    .show_ui(ui, |ui| {
                        for (t, label) in [
                            (crate::config::BackdropType::Auto, "Авто"),
                            (crate::config::BackdropType::None, "Без фона"),
                            (crate::config::BackdropType::Glass, "Glass"),
                            (crate::config::BackdropType::Acrylic, "Acrylic"),
                            (crate::config::BackdropType::Mica, "Mica"),
                            (crate::config::BackdropType::Solid, "Сплошной"),
                        ] {
                            ui.selectable_value(
                                &mut self.settings.backdrop_type,
                                t,
                                crate::i18n::tr(language, label),
                            );
                        }
                    });
            }
            egui::ComboBox::from_label(crate::i18n::tr(language, "Интервал обновления"))
                .selected_text(format!("{} мс", self.settings.refresh_ms))
                .show_ui(ui, |ui| {
                    for ms in [500, 1000, 2000] {
                        ui.selectable_value(&mut self.settings.refresh_ms, ms, format!("{ms} мс"));
                    }
                });
            ui.checkbox(
                &mut self.settings.show_taskbar,
                crate::i18n::tr(language, "Показывать текстовый мониторинг в панели задач"),
            );
            let mut a = self.launch_at_login;
            if ui
                .checkbox(
                    &mut a,
                    crate::i18n::tr(language, "Запускать вместе с Windows (в фоне)"),
                )
                .changed()
            {
                self.update_autostart(a);
            }
            ui.add_space(8.0);
            ui.weak(crate::i18n::tr(
                language,
                "Настройки сохраняются рядом с EXE и переживают обновление Portable.",
            ));
        });
        ui.add_space(14.0);
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(language, "Оформление")).size(16.0).strong());
            ui.label(
                egui::RichText::new(crate::i18n::tr(
                    language,
                    "Шрифт и размер относятся только к панели задач",
                ))
                .color(muted_color(dark))
                .size(13.0),
            );
            egui::ComboBox::from_label(crate::i18n::tr(language, "Шрифт"))
                .selected_text(&self.settings.font_family)
                .show_ui(ui, |ui| {
                    for family in ["Segoe UI", "Arial", "Tahoma", "Consolas", "Cascadia Mono"] {
                        ui.selectable_value(&mut self.settings.font_family, family.to_owned(), family);
                    }
                    for family in self.settings.custom_fonts.keys() {
                        ui.selectable_value(&mut self.settings.font_family, family.clone(), family);
                    }
                });
            if ui
                .button(crate::i18n::tr(language, "Добавить шрифт…"))
                .clicked()
            {
                match choose_font_file(language) {
                    Ok(Some(path)) => match install_custom_font(&path) {
                        Ok((family, filename)) => {
                            self.settings.custom_fonts.insert(family.clone(), filename);
                            self.settings.font_family = family.clone();
                            self.status = crate::i18n::tr_format(
                                language,
                                "Шрифт {} добавлен в Portable и выбран",
                                &[family],
                            );
                        }
                        Err(error) => {
                            self.status = format!(
                                "{}: {error}",
                                crate::i18n::tr(language, "Не удалось добавить шрифт")
                            )
                        }
                    },
                    Ok(None) => {}
                    Err(error) => {
                        self.status = format!(
                            "{}: {error}",
                            crate::i18n::tr(language, "Не удалось открыть выбор шрифта")
                        )
                    }
                }
            }
            ui.add(
                egui::Slider::new(&mut self.settings.font_size, 9.0..=24.0)
                    .text(crate::i18n::tr(language, "Размер текста")),
            );
            ui.color_edit_button_srgb(&mut self.settings.text_color);
        });
        ui.add_space(14.0);
        // Accent color card
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(language, "Акцентный цвет")).size(16.0).strong());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Цвет"))
                        .color(muted_color(dark))
                        .size(13.0),
                );
                ui.add_space(8.0);
                // Preset chips
                let presets: [(&str, [u8; 3]); 8] = [
                    ("Янтарь", [255, 138, 0]),
                    ("Синий", [59, 130, 246]),
                    ("Зелёный", [34, 197, 94]),
                    ("Фиолетовый", [168, 85, 247]),
                    ("Красный", [239, 68, 68]),
                    ("Циан", [6, 182, 212]),
                    ("Розовый", [236, 72, 153]),
                    ("Оранжевый", [249, 115, 22]),
                ];
                for (_label, color) in presets {
                    let selected = self.settings.accent_color == color;
                    let resp = ui.add(
                        egui::Button::new("")
                            .fill(egui::Color32::from_rgb(color[0], color[1], color[2]))
                            .min_size(egui::vec2(28.0, 28.0))
                            .frame(false)
                            .corner_radius(6),
                    );
                    if selected {
                        ui.painter().rect_stroke(
                            resp.rect, egui::CornerRadius::same(6),
                            egui::Stroke::new(2.0, if dark { DARK_TEXT } else { DARK_TEXT }),
                            egui::StrokeKind::Outside,
                        );
                    }
                    if resp.clicked() {
                        self.settings.accent_color = color;
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Свой цвет"))
                        .color(muted_color(dark))
                        .size(13.0),
                );
                ui.add_space(8.0);
                ui.color_edit_button_srgb(&mut self.settings.accent_color);
            });
            ui.add_space(10.0);
            // Glass intensity slider
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Интенсивность glass"))
                        .color(muted_color(dark))
                        .size(13.0),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::Slider::new(&mut self.settings.glass_intensity, 0.0..=1.0)
                        .text("")
                        .suffix("%")
                        .show_value(false),
                );
                ui.label(
                    egui::RichText::new(format!("{:.0}%", self.settings.glass_intensity * 100.0))
                        .color(muted_color(dark))
                        .size(12.0),
                );
            });
            ui.add_space(6.0);
            // Surface opacity slider
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Прозрачность карточек"))
                        .color(muted_color(dark))
                        .size(13.0),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::Slider::new(&mut self.settings.surface_opacity, 0.5..=1.0)
                        .text("")
                        .suffix("%")
                        .show_value(false),
                );
                ui.label(
                    egui::RichText::new(format!("{:.0}%", self.settings.surface_opacity * 100.0))
                        .color(muted_color(dark))
                        .size(12.0),
                );
            });
            ui.add_space(10.0);
            // Preview
            ui.label(
                egui::RichText::new(crate::i18n::tr(language, "Предпросмотр"))
                    .color(muted_color(dark))
                    .size(13.0),
            );
            ui.add_space(6.0);
            // Mini preview card
            let preview_color = egui::Color32::from_rgb(
                self.settings.accent_color[0],
                self.settings.accent_color[1],
                self.settings.accent_color[2],
            );
            egui::Frame::new()
                .fill(glass_fill(dark))
                .stroke(egui::Stroke::new(1.0, glass_border(dark)))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("●").color(preview_color).size(16.0),
                        );
                        ui.label(
                            egui::RichText::new("Активная вкладка")
                                .color(preview_color)
                                .size(13.0),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("●")
                                    .color(preview_color)
                                    .size(10.0),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Прогресс")
                                .color(muted_color(dark))
                                .size(12.0),
                        );
                        ui.add_space(8.0);
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 8.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            rect, egui::CornerRadius::same(4),
                            if dark { DARK_TRACK } else { LIGHT_TRACK },
                        );
                        let fill = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * 0.65, 8.0));
                        ui.painter().rect_filled(fill, egui::CornerRadius::same(4), preview_color);
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Чип")
                                .color(muted_color(dark))
                                .size(12.0),
                        );
                        ui.add_space(8.0);
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(60.0, 24.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(rect, egui::CornerRadius::same(6), accent_dim(self.settings.accent_color, dark));
                        ui.painter().rect_stroke(
                            rect, egui::CornerRadius::same(6),
                            egui::Stroke::new(1.0, preview_color),
                            egui::StrokeKind::Inside,
                        );
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Selected",
                            egui::FontId::proportional(11.0),
                            preview_color,
                        );
                    });
                });
        });
        ui.add_space(14.0);
        card_frame(dark, self.settings.accent_color, self.settings.surface_opacity, self.settings.glass_intensity).show(ui, |ui| {
            ui.label(egui::RichText::new(crate::i18n::tr(language, "Обновления")).size(16.0).strong());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr(language, "Текущая версия"))
                        .color(muted_color(dark))
                        .size(13.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(env!("CARGO_PKG_VERSION"))
                            .size(20.0)
                            .strong(),
                    );
                });
            });
            ui.add_space(10.0);
            let update_status = crate::updater::status();
            let update_is_busy = matches!(
                &update_status,
                crate::updater::UpdateStatus::Checking | crate::updater::UpdateStatus::Downloading(_)
            );
            if ui
                .add_enabled(
                    !update_is_busy,
                    egui::Button::new(crate::i18n::tr(language, "Проверить обновления")),
                )
                .clicked()
            {
                crate::updater::check_now();
            }
            let status_text = match update_status {
                crate::updater::UpdateStatus::Idle => {
                    crate::i18n::tr(language, "Нажмите кнопку для проверки GitHub").to_owned()
                }
                crate::updater::UpdateStatus::Checking => {
                    crate::i18n::tr(language, "Проверка обновлений…").to_owned()
                }
                crate::updater::UpdateStatus::Available(version) => {
                    return_update_status(language, "Доступна версия {}", &version)
                }
                crate::updater::UpdateStatus::UpToDate => {
                    crate::i18n::tr(language, "Установлена последняя версия").to_owned()
                }
                crate::updater::UpdateStatus::Downloading(version) => {
                    return_update_status(language, "Скачивается версия {}…", &version)
                }
                crate::updater::UpdateStatus::Error => {
                    crate::i18n::tr(language, "Не удалось проверить обновления").to_owned()
                }
            };
            ui.label(status_text);
        });
    }
}

#[derive(Clone, Copy)]
enum HistoryKind {
    Cpu,
    Gpu,
    NetRx,
    NetTx,
}

fn app_history_clone(app: &MonitorApp, kind: HistoryKind) -> VecDeque<f32> {
    match kind {
        HistoryKind::Cpu => app.history.cpu.clone(),
        HistoryKind::Gpu => app.history.gpu.clone(),
        HistoryKind::NetRx => app.history.net_rx.clone(),
        HistoryKind::NetTx => app.history.net_tx.clone(),
    }
}

fn chip(ui: &mut egui::Ui, dark: bool, accent: [u8; 3], label: &str, selected: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(12.0),
        if selected { accent_color(accent, dark) } else { dim_color(dark) },
    );
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(galley.size().x + 20.0, 28.0),
        egui::Sense::click(),
    );
    let fill = if selected {
        accent_dim(accent, dark)
    } else if dark {
        egui::Color32::from_rgb(22, 23, 28)
    } else {
        egui::Color32::from_rgb(247, 247, 249)
    };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(8), fill);
    if selected {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same(8),
            egui::Stroke::new(1.0_f32, accent_color(accent, dark)),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter().galley(
        egui::pos2(rect.center().x - galley.size().x / 2.0, rect.center().y - galley.size().y / 2.0),
        galley,
        if selected { accent_color(accent, dark) } else { dim_color(dark) },
    );
    response
}

fn phase_badge(ui: &mut egui::Ui, dark: bool, accent: [u8; 3], phase: LlmPhase, language: crate::config::Language) {
    let (text, color) = match phase {
        LlmPhase::Pp => ("Prefill", accent_color(accent, dark)),
        LlmPhase::Tg => ("Decode", accent_color(accent, dark)),
        LlmPhase::Loading => (crate::i18n::tr(language, "Загрузка"), accent_color(accent, dark)),
        LlmPhase::Preparing => (crate::i18n::tr(language, "Подготовка"), accent_color(accent, dark)),
        LlmPhase::Unloading => (crate::i18n::tr(language, "Выгрузка"), accent_color(accent, dark)),
        LlmPhase::Idle => (crate::i18n::tr(language, "Ожидание"), dim_color(dark)),
        LlmPhase::Offline => (crate::i18n::tr(language, "LLM offline"), egui::Color32::LIGHT_RED),
        LlmPhase::NoModel => (
            crate::i18n::tr(language, "Нет загруженной модели"),
            dim_color(dark),
        ),
        LlmPhase::Unknown => (crate::i18n::tr(language, "Статус неизвестен"), dim_color(dark)),
    };
    egui::Frame::new()
        .fill(if dark {
            egui::Color32::from_rgb(36, 30, 24)
        } else {
            egui::Color32::from_rgb(252, 240, 228)
        })
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.0, color);
                ui.label(egui::RichText::new(text).color(color).size(13.0).strong());
            });
        });
}

fn return_update_status(
    language: crate::config::Language,
    source: &'static str,
    version: &str,
) -> String {
    crate::i18n::tr_format(language, source, &[version.to_owned()])
}

fn start_taskbar_refresh(
    settings: Arc<RwLock<Settings>>,
    hardware: Arc<RwLock<Snapshot>>,
    extra: Arc<RwLock<ExtraSnapshot>>,
    llm: Arc<RwLock<LlmSnapshot>>,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
) {
    std::thread::Builder::new()
        .name("m4-taskbar-metrics".into())
        .spawn(move || {
            use std::sync::atomic::Ordering;
            while !shutdown.load(Ordering::Acquire) {
                let mut current_settings = settings
                    .read()
                    .map(|value| value.clone())
                    .unwrap_or_default();
                if current_settings.show_taskbar {
                    let snapshot = hardware
                        .read()
                        .map(|value| value.clone())
                        .unwrap_or_default();
                    let extra_snapshot =
                        extra.read().map(|value| value.clone()).unwrap_or_default();
                    let llm_snapshot = llm.read().map(|value| value.clone()).unwrap_or_default();
                    let columns = grouped_items(
                        &current_settings,
                        taskbar_items(&current_settings, &snapshot, &extra_snapshot, &llm_snapshot),
                    );
                    let order = ordered_keys(&mut current_settings.taskbar_order, &columns);
                    let visible = order
                        .iter()
                        .filter_map(|key| {
                            columns
                                .iter()
                                .find(|(id, _, _)| id == key)
                                .filter(|(_, first, second)| {
                                    !first.is_empty() || !second.is_empty()
                                })
                                .map(|(id, first, second)| {
                                    let width = id
                                        .strip_prefix("group:")
                                        .and_then(|index| index.parse::<usize>().ok())
                                        .and_then(|index| current_settings.layout_groups.get(index))
                                        .map(|group| group.width_chars)
                                        .unwrap_or(28);
                                    (format!("{first}\n{second}"), width)
                                })
                        })
                        .collect();
                    let font_path = current_settings
                        .custom_fonts
                        .get(&current_settings.font_family)
                        .map(|file| portable_font_dir().join(file));
                    crate::taskbar::refresh_text_overlay(
                        visible,
                        current_settings.font_size,
                        current_settings.text_color,
                        &current_settings.font_family,
                        current_settings.column_spacing_px,
                        font_path.as_deref(),
                    );
                } else {
                    crate::taskbar::hide_text_overlay();
                }
                std::thread::sleep(Duration::from_millis(current_settings.refresh_ms.max(500)));
            }
        })
        .expect("spawn taskbar metrics refresher");
}

fn taskbar_items(
    settings: &Settings,
    s: &Snapshot,
    x: &ExtraSnapshot,
    l: &LlmSnapshot,
) -> Vec<(String, String, String)> {
    let mut v = Vec::new();
    let name = |k: &str, d: &str| {
        settings
            .custom_names
            .get(k)
            .filter(|s| !s.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| d.into())
    };
    if settings.show_cpu || settings.show_ram {
        let cpu_line = if settings.show_cpu {
            format!(
                "{} {} GHz: {:.0}% {}",
                name("cpu", "CPU"),
                if s.cpu_frequency_mhz > 0 {
                    format!("{:.1}", s.cpu_frequency_mhz as f64 / 1000.0)
                } else {
                    "N/A".into()
                },
                s.cpu_usage,
                x.cpu_temperature_c
                    .map(|temperature| format!("{temperature:.0}°C"))
                    .unwrap_or_else(|| "N/A".into()),
            )
        } else {
            String::new()
        };
        let ram_line = if settings.show_ram {
            let ram_type = x.memory_type.as_deref().unwrap_or("RAM");
            let frequency = x
                .memory_speed_mhz
                .map(|mhz| format!("{:.1} GHz", mhz as f64 / 1000.0))
                .unwrap_or_else(|| "N/A GHz".into());
            format!(
                "{} {}: {:.0}/{:.0} GB {}",
                name("ram", ram_type),
                frequency,
                s.ram_used_bytes as f64 / 1073741824.0,
                s.ram_total_bytes as f64 / 1073741824.0,
                ram_usage_percent(s)
            )
        } else {
            String::new()
        };
        v.push(("cpu_ram".into(), cpu_line, ram_line));
    }
    if settings.show_motherboard {
        if x.motherboard_name.is_some() {
            let vals = x
                .motherboard_sensors
                .iter()
                .filter(|q| q.kind == "Temperature")
                .take(2)
                .map(|q| format!("{} {:.0}°", q.name, q.value))
                .collect::<Vec<_>>()
                .join(" · ");
            v.push(("motherboard".into(), name("motherboard", "MBR"), vals));
        }
        for sensor in &x.motherboard_sensors {
            let key = board_sensor_key(sensor);
            if settings
                .motherboard_sensor_visibility
                .get(&key)
                .copied()
                .unwrap_or(false)
            {
                let default_name = format!("{} {}", sensor.kind, sensor.name);
                let unit = board_sensor_unit(&sensor.kind);
                v.push((
                    key.clone(),
                    name(&key, &default_name),
                    format!("{:.0}{unit}", sensor.value),
                ));
            }
        }
    }
    let gpu_line = if settings.show_gpu {
        let memory = match (s.vram_used_mib, s.vram_total_mib) {
            (Some(used), Some(total)) if total > 0 => {
                let percent = (used as f64 / total as f64 * 100.0).clamp(0.0, 100.0);
                format!(
                    "VRAM {:.1}/{:.1} GB ({percent:.0}% памяти)",
                    used as f64 / 1024.0,
                    total as f64 / 1024.0
                )
            }
            (used, total) if used.is_some() || total.is_some() => format!(
                "VRAM {}/{} GB",
                used.map(|value| format!("{:.1}", value as f64 / 1024.0)).unwrap_or_else(|| "N/A".into()),
                total.map(|value| format!("{:.1}", value as f64 / 1024.0)).unwrap_or_else(|| "N/A".into())
            ),
            _ => String::new(),
        };
        format!(
            "{}: {}% {} {}",
            name("gpu", "GPU"),
            opt(s.gpu_utilization_pct),
            s.gpu_temp_c
                .map(|temperature| format!("{temperature}°C"))
                .unwrap_or_else(|| "N/A".into()),
            memory
        )
    } else {
        String::new()
    };
    let llm_line = if settings.show_llm {
        let phase = match l.phase {
            LlmPhase::Pp => " Prep",
            LlmPhase::Tg => " Gen",
            LlmPhase::Loading => " Load",
            LlmPhase::Preparing => " Prep",
            LlmPhase::Unloading => " Unload",
            _ => "",
        };
        let speed = match l.phase {
            LlmPhase::Pp => l.prefill_tps.map(|v| format!("{v:.1} t/s")),
            LlmPhase::Tg => l.decode_tps.map(|v| format!("{v:.1} t/s")),
            _ => l.speed_tps.map(|v| format!("{v:.1} t/s")),
        }.unwrap_or_else(|| "—".into());
        // Note: prefill/decode TPS from last request (not live). Live speed_tps shown when no phase.
        let speed_note = match l.phase {
            LlmPhase::Pp | LlmPhase::Tg => " (last req)",
            _ => "",
        };
        format!(
            "{}: {}{}{}{}{}",
            name("llm", "LLM"),
            compact_model_name(l.model.as_deref().unwrap_or("NO MODEL")),
            phase,
            if phase.is_empty() { "" } else { " " },
            if phase.is_empty() { "" } else { &speed },
            if phase.is_empty() { "" } else { speed_note },
        )
    } else {
        String::new()
    };
    if settings.show_gpu || settings.show_llm {
        v.push(("gpu_llm".into(), gpu_line, llm_line));
    }
    if settings.show_disks {
        for d in &s.disks {
            if settings.disk_visibility.get(&d.id).copied().unwrap_or(true) {
                let id = format!("disk:{}", d.id);
                let unit = settings
                    .disk_speed_units
                    .get(&d.id)
                    .copied()
                    .unwrap_or_default();
                v.push((
                    id.clone(),
                    name(&id, &d.name),
                    format!(
                        "R/W {:.1}/{:.1} {}",
                        unit.value(d.read_bytes_per_sec),
                        unit.value(d.written_bytes_per_sec),
                        unit.label()
                    ),
                ));
            }
        }
    }
    if settings.show_network {
        let (sent, received) = s
            .networks
            .iter()
            .filter(|n| {
                settings
                    .network_visibility
                    .get(&n.name)
                    .copied()
                    .unwrap_or(true)
            })
            .fold((0_u64, 0_u64), |(tx, rx), n| {
                (
                    tx.saturating_add(n.sent_bytes_per_sec),
                    rx.saturating_add(n.received_bytes_per_sec),
                )
            });
        v.push((
            "network".into(),
            format!(
                "↓ {:.2} {}",
                settings.network_speed_unit.value(received),
                settings.network_speed_unit.label()
            ),
            format!(
                "↑ {:.2} {}",
                settings.network_speed_unit.value(sent),
                settings.network_speed_unit.label()
            ),
        ));
    }
    v
}

fn compact_count(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1}k", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

fn compact_model_name(model: &str) -> String {
    let mut chars = model.chars();
    let mut prefix = chars.by_ref().take(15).collect::<String>();
    if chars.next().is_some() {
        while matches!(prefix.chars().last(), Some('-' | '_' | '.' | ' ')) {
            prefix.pop();
        }
        prefix.push('…');
    }
    prefix
}

fn ram_usage_percent(s: &Snapshot) -> String {
    if s.ram_total_bytes == 0 {
        return "N/A".into();
    }
    let percent = (s.ram_used_bytes as f64 / s.ram_total_bytes as f64 * 100.0).clamp(0.0, 100.0);
    format!("{percent:.0}%")
}

fn group_row_checkboxes(
    ui: &mut egui::Ui,
    selected: &mut String,
    choices: &[(String, String)],
    language: crate::config::Language,
) {
    ui.horizontal_wrapped(|ui| {
        let mut none = selected.is_empty();
        if ui
            .checkbox(&mut none, crate::i18n::tr(language, "Не выбрано"))
            .clicked()
        {
            selected.clear();
        }
        for (key, label) in choices {
            let mut checked = *selected == *key;
            if ui.checkbox(&mut checked, label).changed() {
                if checked {
                    selected.clone_from(key);
                } else if *selected == *key {
                    selected.clear();
                }
            }
        }
    });
}

fn board_sensor_key(sensor: &crate::hardware::BoardSensor) -> String {
    format!("board-sensor:{}:{}", sensor.kind, sensor.name)
}

fn board_sensor_unit(kind: &str) -> &'static str {
    match kind {
        "Temperature" => "°C",
        "Fan" => " RPM",
        "Voltage" => " V",
        "Clock" => " MHz",
        "Load" | "Control" | "Level" | "Humidity" => "%",
        "Power" => " W",
        "Flow" => " L/h",
        "Energy" => " mWh",
        "Noise" => " dBA",
        "Conductivity" => " µS/cm",
        "Data" => " B",
        "Throughput" => " B/s",
        "TimeSpan" => " s",
        "Timing" => " ns",
        "Frequency" => " Hz",
        "Factor" => "×",
        _ => "",
    }
}

fn grouped_items(
    settings: &Settings,
    columns: Vec<(String, String, String)>,
) -> Vec<(String, String, String)> {
    let mut available = std::collections::BTreeMap::<String, String>::new();
    for (key, first, second) in &columns {
        match key.as_str() {
            "network" => {
                available.insert("network:rx".into(), first.clone());
                available.insert("network:tx".into(), second.clone());
            }
            "cpu_ram" => {
                available.insert("cpu".into(), first.clone());
                available.insert("ram".into(), second.clone());
            }
            "gpu_llm" => {
                available.insert("gpu".into(), first.clone());
                available.insert("llm".into(), second.clone());
            }
            _ => {
                available.insert(
                    key.clone(),
                    [first.as_str(), second.as_str()]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
    }
    let mut columns = Vec::new();
    for (index, group) in settings.layout_groups.iter().enumerate() {
        let first = available.get(&group.first).cloned().unwrap_or_default();
        let second = available.get(&group.second).cloned().unwrap_or_default();
        columns.push((format!("group:{index}"), first, second));
    }
    columns
}

fn speed_unit_selector(ui: &mut egui::Ui, id: &str, unit: &mut SpeedUnit) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(unit.label())
        .width(78.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(unit, SpeedUnit::MegaBytesPerSecond, "MB/s");
            ui.selectable_value(unit, SpeedUnit::MegaBitsPerSecond, "Mbit/s");
        });
}

fn ordered_keys(order: &mut Vec<String>, items: &[(String, String, String)]) -> Vec<String> {
    let valid: Vec<String> = items.iter().map(|i| i.0.clone()).collect();
    order.retain(|k| valid.contains(k));
    for k in &valid {
        if !order.contains(k) {
            order.push(k.clone());
        }
    }
    order.clone()
}
fn opt<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map(|x| x.to_string()).unwrap_or_else(|| "N/A".into())
}
