// List of widgets available.

use std::fmt;

use chrono::DateTime;
use chrono_humanize::HumanTime;
use node_info::NodeInfoWidget;

use crate::{gui::widgets::node_graph::NodeGraphWidget, structs::Telemetry};
pub mod about;
pub mod logging;
pub mod node_info;
pub mod node_list;
pub mod node_graph;

#[derive(Clone)]
pub(crate) enum WidgetType {
    About,                      // Shows info relevant about MASH itself.
    NodeList,                   // Shows nodes in a table
    NodeInfo(NodeInfoWidget),   // Shows information about a specific node
    Log,                        // Shows rust logging in a nice UI panel, instead of console output.
    MapView,                    // Shows Nodes on a map
    Settings,                   // Shows Settings
    SignalStrengthHistorical,   // Shows the (average) signal strength of all messages (dropdown to select specific nodes? - will that work with non-direct nodes?)
    NeighbourMap,               // Shows a map of neighbours for a given node.
    NodeGraph(NodeGraphWidget), // Shows a nodegraph of all the 'links' in the mesh.
}

/// Nice formatting for them, for rendering on the tab headers
impl fmt::Display for WidgetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WidgetType::About => write!(f, "About MASH"),
            WidgetType::NodeList => write!(f, "Node List"),
            WidgetType::Log => write!(f, "Log"),
            WidgetType::MapView => write!(f, "Map View"),
            WidgetType::Settings => write!(f, "Settings"),
            WidgetType::SignalStrengthHistorical => write!(f, "Signal Strength Historical"),
            WidgetType::NodeInfo(_) => write!(f, "Node"),
            WidgetType::NeighbourMap => write!(f, "Neighbours Map"),
            WidgetType::NodeGraph(_) => write!(f, "Node Graph")
        }
    }
}

pub fn render_widget(widget_type: &mut WidgetType, ui: &mut egui::Ui) {
    match widget_type {
        WidgetType::About => {
                about::about_ui(ui);
            }
        WidgetType::NodeList => {
                node_list::nodelist_ui(ui);
            }
        WidgetType::NodeInfo(ref mut node_info_widget) => {
                // Render the node info widget, preserving state
                node_info_widget.ui(ui);
            }
        WidgetType::Log => {
                // logging::log_ui(ui);
            }
        WidgetType::MapView => todo!(),
        WidgetType::Settings => todo!(),
        WidgetType::SignalStrengthHistorical => todo!(),
        WidgetType::NeighbourMap => todo!(),
        WidgetType::NodeGraph(ref mut node_graph) => {
                // Render the node graph widget, preserving state?
                node_graph.ui(ui);
        }
    }
}

// Helper function to figure out if a Node has any telemetry of a given type.
pub fn should_display_field(
    telemetries: &Vec<Telemetry>,
    field_check: impl Fn(&Telemetry) -> bool,
) -> bool {
    telemetries.iter().any(field_check)
}

// Helper function to humanise timestamps (why does every single dashboard I look at not have this??)
pub fn humanise_timestamp(timestamp: i64) -> String {
    let now = chrono::Local::now().to_utc();
    if timestamp == 0 {
        return String::from("Unknown");
    }
    let last_heard = DateTime::from_timestamp(timestamp, 0).unwrap();
    let duration = last_heard - now;
    HumanTime::from(duration).to_string()
}
