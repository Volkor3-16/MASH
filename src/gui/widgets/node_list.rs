use egui_data_table::{egui, viewer::RowCodec};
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

/// Columns
/// We need to define them as a module for sorting
mod columns {
    pub const NODEID: usize = 0;
    pub const LONGNAME: usize = 1;
    pub const SHORTNAME: usize = 2;
    pub const ROLE: usize = 3;
    pub const HWMODEL: usize = 4;
    pub const BATTERY: usize = 5;
    pub const LOCATION: usize = 6;
    pub const ALTITUDE: usize = 7;
    pub const LASTHEARD: usize = 8;

    // Count of above columns (just take the last column +1)
    pub const COLUMN_COUNT: usize = 9;

    pub const COLUMN_NAMES: [&str; COLUMN_COUNT] = [
        "Node ID",
        "Long Name",
        "Short Name",
        "Role",
        "HW Model",
        "Battery",
        "Location",
        "Altitude",
        "Last Heard",
    ];
}

use columns::*;

/// Data Scheme
struct Viewer {
    name_filter: String,
    row_protection: bool,
    hotkeys: Vec<(egui::KeyboardShortcut, egui_data_table::UiAction)>,
}

#[derive(Default, Debug, Clone)]
struct Row {
    node_id: String,
    long_name: Option<String>,
    short_name: Option<String>,
    role: Option<String>,
    hw_model: Option<String>,
    battery: Option<i64>,
    location: Option<String>,
    altitude: Option<String>,
    last_heard: Option<String>,
}

// Codec (whatever that means)

struct Codec;
// pub const NODEID: usize = 0;
// pub const LONGNAME: usize = 1;
// pub const SHORTNAME: usize = 2;
// pub const ROLE: usize = 3;
// pub const HWMODEL: usize = 4;
// pub const BATTERY: usize = 5;
// pub const LOCATION: usize = 6;
// pub const ALTITUDE: usize = 7;
// pub const LASTHEARD: usize = 8;
// impl RowCodec<Row> for Codec {
//     type DeserializeError = &'static str;
//     fn encode_column(&mut self, src_row: &Row, column: usize, dst: &mut String) {
//         match column {
//             NODEID      => dst.push_str(&src_row.node_id),
//             LONGNAME    => dst.push_str(&src_row.long_name.clone().unwrap_or(String::new())),
//             SHORTNAME   => dst.push_str(&src_row.short_name.clone().unwrap_or(String::new())),
//             ROLE        => dst.push_str(&src_row.role.clone().unwrap_or(String::new())),
//             HWMODEL     => dst.push_str(&src_row.hw_model.clone().unwrap_or(String::new())),
//             BATTERY     => dst.push_str(&src_row.battery.unwrap_or(0).to_string()),
//             LOCATION    => dst.push_str(&src_row.location.clone().unwrap_or(String::new())),
//             ALTITUDE    => dst.push_str(&src_row.altitude.clone().unwrap_or(String::new())),
//             LASTHEARD   => dst.push_str(&src_row.last_heard.clone().unwrap_or(String::new())),
//             _ => unreachable!(),
//         }
//     }
// }

/// UI Elements for the Node List
pub fn nodelist_ui(ui: &mut egui::Ui) {
    // Get all the nodes seen!
    match api::get_nodelist() {
        Ok(mut nodelist) => {
            // Render table!
            debug!("We've gotten a list of all nodes!");
            trace!("Vec<Node>: {:?}", nodelist);

            // Sort nodes by last_heard (descending order ((most recent)))
            nodelist.sort_by(|a, b| b.last_heard.unwrap_or(0).cmp(&a.last_heard.unwrap_or(0)));

            // Lets start building the table
            TableBuilder::new(ui)
                .column(Column::remainder()) // Node ID (or node num if n/a)
                .column(Column::remainder().clip(true)) // Node Long Name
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
                                ui.label(
                                    node.user_id.clone().unwrap_or_else(|| node.num.to_string()),
                                );
                            });
                            row.col(|ui| {
                                ui.label(node.user_lname.clone().unwrap_or_else(String::new));
                            });
                            row.col(|ui| {
                                ui.label(node.user_sname.clone().unwrap_or_else(String::new));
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
                                ui.label(node.battery_level.unwrap_or(-1).to_string());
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
                                    format!("{}m", alt)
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
            ui.label(format!("Error while loading node list: {}", e));
        }
    }
}
