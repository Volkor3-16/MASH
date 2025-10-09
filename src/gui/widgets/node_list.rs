use egui_extras::{Column, TableBuilder};
use log::info;

use crate::CONFIG;

/// UI Elements for the Node List
pub fn nodelist_ui(ui: &mut egui::Ui) {
    // Placeholder - will be replaced with actual cached data usage
    info!("Node list widget rendered");
    
    TableBuilder::new(ui)
        .column(Column::remainder())            // node id
        .column(Column::remainder().clip(true)) // node name
        .column(Column::remainder())            // snr
        .column(Column::remainder())            // dist
        .column(Column::remainder())            // hops
        .column(Column::remainder().clip(true)) // hw model
        .column(Column::remainder())            // role
        .column(Column::remainder())            // battery
        .column(Column::remainder().clip(true)) // last heard
        .striped(true)
        .header(15.0, |mut header| {
            header.col(|ui| {
                ui.heading("Node ID");
            });
            header.col(|ui| {
                ui.heading("Name");
            });
            header.col(|ui| {
                ui.heading("SNR");
            });
            header.col(|ui| {
                ui.heading("Hops Away");
            });
            header.col(|ui| {
                ui.heading("HW Model");
            });
            header.col(|ui| {
                ui.heading("Role");
            });
            header.col(|ui| {
                ui.heading("Battery");
            });
            header.col(|ui| {
                ui.heading("Last Heard");
            });
        })
        .body(|mut body| {
            // For now, just show a placeholder row
            body.row(15.0, |mut row| {
                row.col(|ui| {
                    ui.label("Loading...");
                });
                row.col(|ui| {
                    ui.label("Loading...");
                });
                row.col(|ui| {
                    ui.label("-");
                });
                row.col(|ui| {
                    ui.label("-");
                });
                row.col(|ui| {
                    ui.label("-");
                });
                row.col(|ui| {
                    ui.label("-");
                });
                row.col(|ui| {
                    ui.label("-");
                });
                row.col(|ui| {
                    ui.label("-");
                });
                row.col(|ui| {
                    ui.label("Loading...");
                });
            });
        });
}
