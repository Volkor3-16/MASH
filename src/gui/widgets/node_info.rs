use std::fmt::format;

use chrono::DateTime;
use chrono_humanize::HumanTime;
use egui::Label;
use egui_extras::{Column, TableBuilder};
use egui::{Context, Id};
use log::{debug, info};
use longitude::{DistanceUnit, Location};

use crate::{api::{get_nodeinfo, get_nodelist}, structs::Node};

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
    selected_node: Option<i64>
}

impl NodeInfoWidget {
    // Default settings
    pub fn new() -> Self {
        Self::default()
    }

    // Set the selected node
    pub fn set_selected_node(&mut self, selected_node: Option<i64>) {
        self.selected_node = selected_node;
    }

    // Get the selected node
    pub fn selected_node(&self) -> Option<i64> {
        self.selected_node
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
        
        // Convert these to a vec of just the nodenums.
        let node_nums: Vec<i64> = nodes.clone().into_iter().map(|node| node.num).collect();

        // info!("Vec<num>: {:?}", node_nums);

        // Check if self.selected_node is set, grab the name and use that - otherwise, no node is set.
        let mut selected_node_name = String::new(); // Empty for now!

        if let Some(selected_id) = self.selected_node {
            // Grab the name of the corresponding num
            if let Some(node) = nodes.iter().find(|n| n.num == selected_id) {
                selected_node_name = format!(
                    "Selected Node: {}",
                    node.user_sname.clone().unwrap_or_else(|| node.num.to_string())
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
                    node.user_sname.clone().unwrap_or_else(|| node.num.to_string())
                );
            }
        }

        // UI Element for Node Selection
        egui::ComboBox::from_label("Select Node")
            .selected_text(selected_node_name)
            .show_ui(ui, |ui| {
                // Generate the list of items for the dropdown. (shortname > node num)
                for node in nodes.clone() {
                    ui.selectable_value(&mut self.selected_node, Some(node.num.into()), node.user_sname.unwrap_or_else(|| node.num.to_string()));
                }
            });
        
        // If we've got a node selected, we should show the data for it.
        if let Some(selected_id) = self.selected_node {
            // Grab the full node info from the API
            let nodeinfo = get_nodeinfo(selected_id).unwrap();
            info!("Displaying node {} data: {:?}", nodeinfo.node.user_lname.clone().unwrap_or_else(|| nodeinfo.node.num.to_string()), nodeinfo);
            ui.label(format!("FullNode Info: {:?}", nodeinfo));
        }
    }
}
