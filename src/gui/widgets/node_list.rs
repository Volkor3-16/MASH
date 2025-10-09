use chrono::DateTime;
use chrono_humanize::HumanTime;
use egui_extras::{Column, TableBuilder};
use log::{debug, info, trace};
use meshtastic::protobufs::{config::device_config::Role, HardwareModel};

use crate::{api, CONFIG};

// This module is the Node List, where we show all nodes seen by YAMS. It's fairly simple, but I have some ideas.
// TODO:
// - [ ] Implement Sorting (other than the default of 'last heard')
// - [ ] Implement Moving around columns?
// - [ ] Implement showing/hiding columns?
// - [ ] Implement clicking on a node to open it's corresponding nodeinfo/map/messages/other widget.
// - [ ] Implement noise level column (to show how active a node is, maybe a little graph??)

/// UI Elements for the Node List
pub fn nodelist_ui(ui: &mut egui::Ui) {
    // Get all the nodes seen!
    match api::get_nodelist() {
        Ok(nodelist) => {
            // Render table!
            debug!("We've gotten a list of all nodes!");
            trace!("Vec<Node>: {:?}", nodelist);

            // Lets start building the table
            TableBuilder::new(ui)
                .column(Column::remainder())            // Node ID (or node num if n/a)
                .column(Column::remainder().clip(true)) // Node Long Name
                .column(Column::remainder().clip(true)) // Node Short Name
                .column(Column::remainder())            // Role
                .column(Column::remainder().clip(true)) // HW Model
                .column(Column::remainder())            // Battery
                .column(Column::remainder())            // Location
                .column(Column::remainder())            // Altitude
                .column(Column::remainder().clip(true)) // Last heard
                .striped(true)
                .header(15.0, |mut header| {
                    header.col(|ui| {
                        ui.heading("Node ID");
                    });
                    header.col(|ui| {
                        ui.heading("Long Name");
                    });
                    header.col(|ui| {
                        ui.heading("Short Name");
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
                                // Grab Node ID, falling back to Node Num if unavailable
                                ui.label(node.user_id.clone().unwrap_or_else(|| node.num.to_string()));
                            });
                            row.col(|ui| {
                                ui.label(node.user_lname.clone().unwrap_or_else(String::new));
                            });
                            row.col(|ui| {
                                ui.label(node.user_sname.clone().unwrap_or_else(String::new));
                            });
                            row.col(|ui| {
                                // We need to use meshtastic's Role enum to convert the role number to a String
                                let role_str = match Role::try_from(node.role.unwrap_or(9999999) as i32) {
                                    Ok(role_enum) => role_enum.as_str_name().to_string(),
                                    Err(_) => String::new(),
                                };

                                ui.label(role_str);
                            });
                            row.col(|ui| {
                                // We need to use meshtastic's HardwareModel enum to convert the number to a string
                                let hwmodel_str = match HardwareModel::try_from(node.hw_model.unwrap_or(999999) as i32) {
                                    Ok(hwmodel_enum) => hwmodel_enum.as_str_name(),
                                    Err(_) => "",
                                };
                                ui.label(hwmodel_str);
                            });
                            row.col(|ui| {
                                ui.label(node.battery_level.unwrap_or(-1).to_string());
                            });
                            row.col(|ui| {
                                let location = if node.latitude.is_some() && node.longitude.is_some() {
                                    format!("{}, {}", node.latitude.unwrap(), node.longitude.unwrap())
                                } else {
                                    String::new()
                                };
                                ui.label(location);
                            });
                            row.col(|ui| {
                                let altitude = if let Some(alt) = node.altitude {
                                    format!("{}m", alt)
                                } else {
                                    String::new()
                                };
                                ui.label(altitude);
                            });
                            row.col(|ui| {
                                // We need to humanise the 'last_heard' so it's not awful to look at. (I'm looking at you meshview and others)
                                let now = chrono::Local::now().to_utc();
                                let humanised = if node.last_heard.unwrap_or(0) == 0 {
                                    // If last_heard is 0 (or unwrap failed)
                                    String::from("Unknown")
                                } else {
                                    let last_heard = DateTime::from_timestamp(node.last_heard.unwrap(), 0).unwrap();
                                    let duration = last_heard - now;
                                    HumanTime::from(duration).to_string()
                                };

                                ui.label(humanised);
                            });
                        });
                    }
                });
        },
        Err(e) => {
            // Render error!
            ui.label(format!("Error while loading node list: {}", e));
        }
    }
}
