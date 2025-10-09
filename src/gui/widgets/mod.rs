// List of widgets available.

use std::fmt;

use node_info::NodeInfoWidget;
pub mod about;
pub mod node_list;
pub mod node_info;
pub mod logging;

#[derive(Clone)]
pub(crate) enum WidgetType {
    About,                      // Shows info relevant about MASH itself.
    NodeList,                   // Shows nodes in a table
    NodeInfo(NodeInfoWidget),   // Shows information about a specific node
    Log,                        // Shows rust logging in a nice UI panel, instead of console output.
    MapView,                    // Shows Nodes on a map
    Settings,                   // Shows Settings
    SignalStrengthHistorical,   // Shows the (average) signal strength of all messages (dropdown to select specific nodes? - will that work with non-direct nodes?)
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
        }
    }
}

pub fn render_widget(widget_type: &mut WidgetType, ui: &mut egui::Ui) {
    match widget_type {
        WidgetType::About => {
            about::about_ui(ui);
        },
        WidgetType::NodeList => {
            node_list::nodelist_ui(ui);
        },
        WidgetType::NodeInfo(ref mut node_info_widget) => {
            // Render the node info widget, preserving state
            node_info_widget.ui(ui);
        },
        WidgetType::Log => {
            logging::log_ui(ui);
        },
        WidgetType::MapView => todo!(),
        WidgetType::Settings => todo!(),
        WidgetType::SignalStrengthHistorical => todo!(),
    }
}
