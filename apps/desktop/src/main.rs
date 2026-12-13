#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

struct ShieldApp { protection_enabled: bool }

impl Default for ShieldApp {
    fn default() -> Self { Self { protection_enabled: true } }
}

impl eframe::App for ShieldApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let visuals = egui::Visuals::dark();
        ctx.set_visuals(visuals);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("NOVA SHIELD").size(28.0).strong().color(egui::Color32::from_rgb(72, 164, 255)));
                ui.label(egui::RichText::new("DEFENDER").small().weak());
            });
            ui.add_space(20.0);
            egui::Frame::group(ui.style()).rounding(egui::Rounding::same(18.0))
                .fill(egui::Color32::from_rgba_unmultiplied(18, 35, 58, 220))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("⬡").size(76.0).color(egui::Color32::from_rgb(55, 160, 255)));
                        ui.heading(if self.protection_enabled { "Protection is on" } else { "Protection paused" });
                        ui.label("Service connection: not configured yet");
                        ui.add_space(8.0);
                        ui.checkbox(&mut self.protection_enabled, "Protection status preview");
                        ui.add_space(12.0);
                    });
                });
            ui.add_space(16.0);
            ui.heading("Security center");
            ui.horizontal_wrapped(|ui| {
                for label in ["Deep Scanner", "Firewall Center", "Network Protection", "App Security", "Security History", "Emergency Lockdown"] {
                    egui::Frame::group(ui.style()).show(ui, |ui| { ui.set_min_size(egui::vec2(170.0, 74.0)); ui.label(egui::RichText::new(label).strong()); ui.label("Coming in a verified milestone"); });
                }
            });
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.label(egui::RichText::new("NOVA SHIELD · Local-first · No telemetry").small().weak());
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1050.0, 720.0]).with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native("NOVA SHIELD", options, Box::new(|_cc| Ok(Box::new(ShieldApp::default()))))
}
