use egui::{CornerRadius, FontId, RichText, Stroke};
use log::{debug, info};

use crate::{
    api::{get_nodeinfo, get_nodelist},
    gui::widgets::{humanise_timestamp, should_display_field},
    structs::{Node, Telemetry},
};

// This handles viewing information about a specific node.
// Shows:
// - All the normal info from a node
// - Location History on a map?
// - Recent Messages?
// - Neighbours?
// - Battery Graph
// - Environmental Graph
// - First Seen / Last Heard

/// Thanks to audron:
/// i'd create a struct for each widget, storing it's internal state, then have methods on that for rendering the UI
#[derive(Clone, Default)]
pub struct NodeInfoWidget {
    selected_node: Option<i64>,
}

impl NodeInfoWidget {
    // Default settings
    pub fn new() -> Self {
        Self::default()
    }

    // Render UI
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        debug!("Initial Selected Node: {:?}", self.selected_node);
        // We need to let users select what node they're going to view.
        // 'selected_node_name' is the string that displays what node is selected.
        // 'selected_node' is the nodenum/node id that we got selected.
        // 'nodes' is the list of nodes objects from the

        // Get all nodes from the API (We need to know what nodes we can pick!)
        let nodes: Vec<Node> = get_nodelist().unwrap();

        // Check if self.selected_node is set, grab the name and use that - otherwise, no node is set.
        let mut selected_node_name = String::new(); // Empty for now!

        if let Some(selected_id) = self.selected_node {
            // Grab the name of the corresponding num
            if let Some(node) = nodes.iter().find(|n| n.num == selected_id) {
                selected_node_name = format!(
                    "Selected Node: {}",
                    node.user_sname
                        .clone()
                        .unwrap_or_else(|| node.num.to_string())
                );
            }
        } else {
            selected_node_name = "No Node Selected".to_string();
        }

        debug!("Selected Node: {}", selected_node_name);

        // Check if a node has been selected by the user
        if let Some(selected_id) = self.selected_node {
            info!("Node has been selected!");
            // Iterate through all node objects, and set 'node' to be the one that matches.
            if let Some(node) = nodes.iter().find(|n| n.num == selected_id) {
                // Set the displayed name to be shortname of the node.
                // Falls back to node num if shortname isn't available. (since num is the only guaranteed item.)
                selected_node_name = format!(
                    "Selected Node: {}",
                    node.user_sname
                        .clone()
                        .unwrap_or_else(|| node.num.to_string())
                );
            }
        }

        // UI Element for Node Selection
        egui::ComboBox::from_label("Select Node")
            .selected_text(selected_node_name)
            .show_ui(ui, |ui| {
                // Generate the list of items for the dropdown. (shortname > node num)
                for node in nodes.clone() {
                    ui.selectable_value(
                        &mut self.selected_node,
                        Some(node.num),
                        node.user_sname.unwrap_or_else(|| node.num.to_string()),
                    );
                }
            });

        // If we've got a node selected, we should show the data for it.
        if let Some(selected_id) = self.selected_node {
            // Grab the full node info from the API
            let nodeinfo = get_nodeinfo(selected_id).unwrap();
            info!(
                "Displaying node {} data: {:?}",
                nodeinfo
                    .node
                    .user_lname
                    .clone()
                    .unwrap_or_else(|| nodeinfo.node.num.to_string()),
                nodeinfo
            );
            // Display shortname and longname with colours!
            ui.horizontal(|ui| {
                egui::Frame::new()
                    .fill(nodeinfo.node.colors().background)
                    .stroke(Stroke::new(8.0, nodeinfo.node.colors().background))
                    .corner_radius(CornerRadius::same(2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(
                                nodeinfo
                                    .node
                                    .user_sname
                                    .clone()
                                    .unwrap_or("N/A".to_string())
                                    .to_string(),
                            )
                            .color(nodeinfo.node.colors().foreground)
                            .font(FontId::new(22.0, egui::FontFamily::Proportional)),
                        );
                    });
                ui.separator();
                ui.label(
                    RichText::new(
                        nodeinfo
                            .node
                            .user_lname
                            .clone()
                            .unwrap_or("N/A".to_string())
                            .to_string(),
                    )
                    .font(FontId::new(20.0, egui::FontFamily::Proportional)),
                );
            });

            // Battery + Voltage (with icons!) (I'm stealing the meshtastic icons for this!)
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(nodeinfo.node.get_battery_icon())
                        .font(FontId::new(18.0, egui::FontFamily::Proportional))
                        .color(nodeinfo.node.get_colored_battery_icon()),
                );
                // If battery is 101%, don't show this!
                if nodeinfo.node.battery_level.unwrap_or_default() != 101 {
                    ui.label(format!(
                        "{}%",
                        nodeinfo.node.battery_level.unwrap_or_default()
                    ));
                }
                ui.separator();
                ui.label(format!("{:.2}V", nodeinfo.node.voltage.unwrap_or(0.0)));
            });
            // TODO: Add a graph here!

            // Environmental Sensors (if present)
            // Check if we should display this based on /any/ telemetry.
            // TODO: Can we remove this ugly ass block, and make it procedural? maybe?
            let has_any_telemetry = nodeinfo.telemetry.iter().any(|t| t.has_any_sensor());

            if has_any_telemetry {
                ui.horizontal(|ui| {
                    let mut has_previous = false;
                    // Check for temperature presence (holy hell this was a pain)
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_temperature) {
                        ui.horizontal(|ui| {
                            ui.label(egui_material_icons::icons::ICON_THERMOSTAT);
                            // Grab the latest temp from telemetry.
                            let temp = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_temperature())
                                .unwrap();
                            ui.label(format!("{:.2}°C", temp))
                                .on_hover_text("Temperature");
                        });
                        has_previous = true;
                    }
                    // Humidity
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_humidity) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_HUMIDITY_PERCENTAGE);
                            let humdity = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_humidity())
                                .unwrap();
                            ui.label(format!("{:.2}%", humdity))
                                .on_hover_text("Relative Humidity");
                        });
                        has_previous = true;
                    }
                    // Pressure
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_pressure) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_SPEED);
                            let pressure = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_pressure())
                                .unwrap();
                            ui.label(format!("{:.2}hPa", pressure))
                                .on_hover_text("Barometric Pressure");
                        });
                        has_previous = true;
                    }
                    // iaq (air quality)
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_iaq) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_AQ_INDOOR);
                            let iaq = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_iaq())
                                .unwrap();
                            ui.label(format!("{}", iaq))
                                .on_hover_text("Indoor Air Quality (IAQ)");
                        });
                        has_previous = true;
                    }
                    // gas resistance
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_gas_resistance) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_SPECIAL_CHARACTER);
                            let gas_resistance = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_gas_resistance())
                                .unwrap();
                            ui.label(format!("{:.2}Mohm", gas_resistance))
                                .on_hover_text("Gas Resistance");
                        });
                        has_previous = true;
                    }
                    // Distance
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_distance) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_ARROW_RANGE);
                            let distance = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_distance())
                                .unwrap();
                            ui.label(format!("{:.2}mm", distance))
                                .on_hover_text("Ultrasonic Distance (millimetres)");
                        });
                        has_previous = true;
                    }
                    // Lux
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_lux) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_SUNNY);
                            let lux = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_lux())
                                .unwrap();
                            ui.label(format!("{:.2}lx", lux))
                                .on_hover_text("Ambient Light (Lux)");
                        });
                        has_previous = true;
                    }
                    // Wind Direction
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_wind_direction) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_AIR);
                            let wind_direction = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_wind_direction())
                                .unwrap();
                            ui.label(format!("{:.2}°", wind_direction))
                                .on_hover_text("Wind Direction");
                        });
                        has_previous = true;
                    }
                    // Wind Speed
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_wind_speed) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_AIR);
                            let wind_speed = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_wind_speed())
                                .unwrap();
                            ui.label(format!("{:.2}m/s", wind_speed))
                                .on_hover_text("Wind Speed");
                        });
                        has_previous = true;
                    }
                    // Wind Gust
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_wind_gust) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_AIR);
                            let wind_gust = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_wind_gust())
                                .unwrap();
                            ui.label(format!("{:.2}m/s", wind_gust))
                                .on_hover_text("Wind Gust");
                        });
                        has_previous = true;
                    }
                    // Wind Lull
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_wind_lull) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_AIR);
                            let wind_lull = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_wind_lull())
                                .unwrap();
                            ui.label(format!("{:.2}m/s", wind_lull))
                                .on_hover_text("Wind lull");
                        });
                        has_previous = true;
                    }
                    // Radiation
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_radiation) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_EXPLOSION);
                            let radiation = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_radiation())
                                .unwrap();
                            ui.label(format!("{:.2}µR/h", radiation))
                                .on_hover_text("Radiation (röntgen)");
                        });
                        has_previous = true;
                    }
                    // Rainfall 1h
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_rainfall_1h) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_RAINY);
                            let rainfall = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_rainfall_1h())
                                .unwrap();
                            ui.label(format!("{:.2}mm", rainfall))
                                .on_hover_text("Rainfall (1 Hour)");
                        });
                        has_previous = true;
                    }
                    // Rainfall 24h
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_rainfall_24h) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_RAINY_LIGHT);
                            let rainfall = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_rainfall_24h())
                                .unwrap();
                            ui.label(format!("{:.2}mm", rainfall))
                                .on_hover_text("Rainfall (24 Hours)");
                        });
                        has_previous = true;
                    }
                    // PM1.0
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_pm10) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_GRAIN);
                            let pm = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_pm10())
                                .unwrap();
                            ui.label(format!("{:.2}/cm³", pm))
                                .on_hover_text("Particulate Matter (<1μm)");
                        });
                        has_previous = true;
                    }
                    // PM.5
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_pm25) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_GRAIN);
                            let pm = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_pm25())
                                .unwrap();
                            ui.label(format!("{:.2}/cm³", pm))
                                .on_hover_text("Particulate Matter (<2.5μm)");
                        });
                        has_previous = true;
                    }
                    // PM10.0
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_pm100) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_GRAIN);
                            let pm = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_pm100())
                                .unwrap();
                            ui.label(format!("{:.2}/cm³", pm))
                                .on_hover_text("Particulate Matter (<10μm)");
                        });
                        has_previous = true;
                    }
                    // CO2
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_co2) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_GRAIN);
                            let co2 = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_co2())
                                .unwrap();
                            ui.label(format!("{:.2}ppm", co2))
                                .on_hover_text("CO₂ (Parts Per Million)");
                        });
                        has_previous = true;
                    }
                    // Heart BPM
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_heart_bpm) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_CARDIOLOGY);
                            let heart_bpm = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_heart_bpm())
                                .unwrap();
                            ui.label(format!("{:.2}bpm", heart_bpm))
                                .on_hover_text("Heart Rate (Beats Per Minute))");
                        });
                        has_previous = true;
                    }
                    // SP_O2
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_sp_o2) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_SPO2);
                            let heart_bpm = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_sp_o2())
                                .unwrap();
                            ui.label(format!("{:.2}%", heart_bpm))
                                .on_hover_text("Blood Oxygen Saturation");
                        });
                        has_previous = true;
                    }
                    // Body Temperature
                    if should_display_field(&nodeinfo.telemetry, Telemetry::has_body_temperature) {
                        ui.horizontal(|ui| {
                            if has_previous {
                                ui.separator();
                            }
                            ui.label(egui_material_icons::icons::ICON_BODY_SYSTEM);
                            let body_temp = nodeinfo
                                .telemetry
                                .iter()
                                .rev()
                                .find_map(|t| t.get_body_temperature())
                                .unwrap();
                            ui.label(format!("{:.2}°C", body_temp))
                                .on_hover_text("Body Temperature");
                        });
                        // has_previous = true;
                    }
                });
            };

            // Device Metrics (Air Util TX, Channel Util)
            ui.horizontal(|ui| {
                ui.label(egui_material_icons::icons::ICON_WIFI_CHANNEL);
                ui.label(format!(
                    "Channel Utilisation: {:.1}%",
                    nodeinfo.node.channel_util.unwrap_or(0.0)
                ));
                ui.separator();
                ui.label(egui_material_icons::icons::ICON_BIGTOP_UPDATES);
                ui.label(format!(
                    "Air Utilisation TX: {:.1}%",
                    nodeinfo.node.airutiltx.unwrap_or(0.0)
                ));
            });

            // First and Last Seen
            ui.horizontal(|ui| {
                let human_lastheard = humanise_timestamp(nodeinfo.node.last_heard.unwrap_or(0));
                let human_firstheard = humanise_timestamp(nodeinfo.node.first_heard.unwrap_or(0));
                ui.label(format!("First heard {}", human_firstheard));
                ui.separator();
                ui.label(format!("Last heard {}", human_lastheard));
            });

            // Check if Location is given
            // TODO: all of this
            // Double TODO: Add a leaflet map
            // Triple TODO: Add the 'location precision' as an actual square based on precision bits, instead of just a fucking circle.

            // TODO: Display Messages Sent

            // TODO: Neighbours
            // Double TODO: show this as a list (with clickable nodes to open thier own nodeinfo in new pane) and 'connection/node graph'

            // Debug stuff for testing
            ui.separator();
            ui.label(format!("FullNode Info: {:?}", nodeinfo));
            // ui.label(format!("Colour: {:?}", nodeinfo.node.colors()));
        }
    }
}
