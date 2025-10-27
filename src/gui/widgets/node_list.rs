use egui::{CornerRadius, FontId, RichText, Stroke};
use egui_data_table::egui;
use egui_extras::{Column, TableBuilder};
use log::{debug, trace};
use meshtastic::protobufs::{config::device_config::Role, HardwareModel};

use crate::{api, gui::widgets::humanise_timestamp};

// This module is the Node List, where we show all nodes seen by YAMS. It's fairly simple, but I have some ideas.
// TODO:
// - [ ] Implement Sorting (other than the default of 'last heard')
//      - Two options look good for this.
//      - https://github.com/kang-sw/egui-data-table/
//      - https://github.com/rerun-io/egui_table
// - [ ] Implement Moving around columns?
// - [ ] Implement showing/hiding columns?
// - [ ] Implement clicking on a node to open it's corresponding nodeinfo/map/messages/other widget.
// - [ ] Implement noise level column (to show how active a node is, maybe a little graph??)

/// UI Elements for the Node List
pub fn nodelist_ui(ui: &mut egui::Ui) {
    // Get all the nodes seen!
    match api::get_nodelist() {
        Ok(mut nodelist) => {
            // Render table!
            debug!("We've gotten a list of all nodes!");
            trace!("Vec<Node>: {nodelist:?}");

            // Sort nodes by last_heard (descending order ((most recent)))
            nodelist.sort_by(|a, b| b.last_heard.unwrap_or(0).cmp(&a.last_heard.unwrap_or(0)));

            // Lets start building the table
            TableBuilder::new(ui)
                .column(Column::exact(86.0)) // Node ID (or node num if n/a)
                .column(Column::auto()) // Node Long Name
                .column(Column::remainder().clip(true)) // Node Short Name
                .column(Column::remainder()) // Role
                .column(Column::remainder().clip(true)) // HW Model
                .column(Column::remainder()) // Battery
                .column(Column::remainder()) // Location
                .column(Column::remainder()) // Altitude
                .column(Column::remainder().clip(true)) // Last heard
                .striped(true)
                .header(15.0, |mut header| {
                    header.col(|ui| {
                        ui.heading("Node ID");
                    });
                    header.col(|ui| {
                        ui.heading("Short Name");
                    });
                    header.col(|ui| {
                        ui.heading("Long Name");
                    });
                    header.col(|ui| {
                        ui.heading("Role");
                    });
                    header.col(|ui| {
                        ui.heading("HW Model");
                    });
                    header.col(|ui| {
                        ui.heading("Battery");
                    });
                    header.col(|ui| {
                        ui.heading("Location");
                    });
                    header.col(|ui| {
                        ui.heading("Altitude");
                    });
                    header.col(|ui| {
                        ui.heading("Last Heard");
                    });
                })
                .body(|mut body| {
                    // Iterate through all nodes returned, making a row for each!
                    for node in nodelist.iter() {
                        body.row(15.0, |mut row| {
                            row.col(|ui| {
                                // Node ID should be coloured, and clickable to open a nodeinfo widget based on said node.
                                egui::Frame::new()
                                    .fill(node.colors().background)
                                    .stroke(Stroke::new(1.0, node.colors().background))
                                    .corner_radius(CornerRadius::same(2))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(
                                            node.user_id.clone().unwrap()
                                        )
                                        .color(node.colors().foreground)
                                        .font(FontId::new(14.0, egui::FontFamily::Monospace)),
                                    );
                                    });
                            });
                            row.col(|ui| {
                                ui.label(node.user_sname.clone().unwrap_or_else(String::new));
                            });
                            row.col(|ui| {
                                ui.label(node.user_lname.clone().unwrap_or_else(String::new));
                            });
                            row.col(|ui| {
                                // We need to use meshtastic's Role enum to convert the role number to a String
                                let role_str =
                                    match Role::try_from(node.role.unwrap_or(9999999) as i32) {
                                        Ok(role_enum) => role_enum.as_str_name().to_string(),
                                        Err(_) => String::new(),
                                    };

                                ui.label(role_str);
                            });
                            row.col(|ui| {
                                // We need to use meshtastic's HardwareModel enum to convert the number to a string
                                let hwmodel_str = match HardwareModel::try_from(
                                    node.hw_model.unwrap_or(999999) as i32,
                                ) {
                                    Ok(hwmodel_enum) => hwmodel_enum.as_str_name(),
                                    Err(_) => "",
                                };
                                ui.label(hwmodel_str);
                            });
                            row.col(|ui| {
                                // Battery Icon + % + Voltage (on hover)
                                ui.horizontal(|ui| {
                                    // Icon + Hovered voltage
                                    ui.label(
                                        RichText::new(node.get_battery_icon())
                                        .color(node.get_colored_battery_icon()),
                                    ).on_hover_text(format!("{:.2}V", node.voltage.unwrap_or(0.0)));
                                    // Battery %
                                    ui.label(node.battery_level.unwrap_or(-1).to_string());
                                });
                                
                            });
                            row.col(|ui| {
                                let location =
                                    if node.latitude.is_some() && node.longitude.is_some() {
                                        format!(
                                            "{}, {}",
                                            node.latitude.unwrap(),
                                            node.longitude.unwrap()
                                        )
                                    } else {
                                        String::new()
                                    };
                                ui.label(location);
                            });
                            row.col(|ui| {
                                let altitude = if let Some(alt) = node.altitude {
                                    format!("{alt}m")
                                } else {
                                    String::new()
                                };
                                ui.label(altitude);
                            });
                            row.col(|ui| {
                                // We need to humanise the 'last_heard' so it's not awful to look at. (I'm looking at you meshview and others)
                                let humanised_time =
                                    humanise_timestamp(node.last_heard.unwrap_or(0));
                                ui.label(humanised_time);
                            });
                        });
                    }
                });
        }
        Err(e) => {
            // Render error!
            ui.label(format!("Error while loading node list: {e}"));
        }
    }
}
