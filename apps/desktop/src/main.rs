#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

struct ShieldApp;

impl eframe::App for ShieldApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(8, 14, 25);
        visuals.window_fill = egui::Color32::from_rgb(13, 23, 39);
        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("NOVA SHIELD").size(30.0).strong().color(egui::Color32::from_rgb(75, 174, 255)));
                ui.label(egui::RichText::new("WINDOWS SECURITY").small().weak());
            });
            ui.add_space(24.0);
            egui::Frame::group(ui.style())
                .rounding(egui::Rounding::same(18.0))
                .fill(egui::Color32::from_rgb(17, 34, 55))
                .show(ui, |ui| {
                    ui.set_min_height(150.0);
                    ui.vertical_centered(|ui| {
                        ui.add_space(16.0);
                        ui.label(egui::RichText::new("⬡").size(64.0).color(egui::Color32::from_rgb(65, 165, 255)));
                        ui.heading("Protection is not active");
                        ui.label("The security service is not connected. This build must not be used as antivirus protection.");
                        ui.add_space(8.0);
                    });
                });
            ui.add_space(20.0);
            ui.heading("Security center");
            ui.label("Available components are shown only when their service-backed implementation is installed and verified.");
            ui.add_space(12.0);
            egui::Grid::new("security_components").num_columns(2).spacing([12.0, 12.0]).show(ui, |ui| {
                for (name, status) in [
                    ("Deep scanner", "Core prototype · manual only"),
                    ("Real-time protection", "Not implemented"),
                    ("Firewall center", "Not implemented"),
                    ("Network protection", "Not implemented"),
                    ("Application security", "Not implemented"),
                    ("Quarantine & history", "Core prototype · limited"),
                    ("Emergency lockdown", "Not implemented"),
                    ("Signed updates", "Release pipeline requires certificate"),
                ] {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_min_size(egui::vec2(250.0, 58.0));
                        ui.label(egui::RichText::new(name).strong());
                        ui.label(egui::RichText::new(status).small().weak());
                    });
                    if name == "Firewall center" || name == "Emergency lockdown" { ui.end_row(); }
                }
            });
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.label(egui::RichText::new("Local-first · No telemetry · Protection status is never simulated").small().weak());
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1050.0, 720.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native("NOVA SHIELD", options, Box::new(|_cc| Ok(Box::new(ShieldApp))))
}
