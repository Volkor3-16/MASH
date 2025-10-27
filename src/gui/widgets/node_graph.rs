use log::{debug, info, trace};
use petgraph::graph::NodeIndex;
use petgraph::stable_graph::StableGraph;
use egui_graphs::{DefaultGraphView, Graph, SettingsInteraction, SettingsNavigation, SettingsStyle};

use crate::structs::NodeGraphNeighbour;
use crate::api;

// This widget displays a node graph.
// Effectively just the connections between all nodes in the mesh.
// https://github.com/blitzar-tech/egui_graphs
// TODO:
// Add Custom Layouts (from lib)
// Add Names / Shortnames
// Clickable nodes to open info page (or clickable to highlight connections, and have a button to open node_info)
// Hover to show SNR of link
// Show distances if position between two nodes is known
// Manual Panning and Zoom

#[derive(Clone)]
pub struct NodeGraphWidget {
    graph: Graph,
    last_neighbours_hash: Option<u64>,
}

impl Default for NodeGraphWidget {
    fn default() -> Self {
        // This is an empty graph. idk how to fell about this.
        let graph = Self::generate_graph(&[]);
        Self { 
            graph: Graph::from(&graph),
            last_neighbours_hash: None,
        }
    }
}

impl NodeGraphWidget {
    /// Render Node Graph UI
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // Get all the nodes neighbours from the API
        match api::get_node_neighbours() {
            Ok(neighbours) => {
                // Create a hash of the current neighbours to check if data has changed
                let neighbours_hash = Self::hash_neighbours(&neighbours.0);
                
                // Only rebuild graph if data has actually changed
                if self.last_neighbours_hash != Some(neighbours_hash) {
                    trace!("Rebuilding graph due to data change");
                    // Build the Graph with the current neighbours data
                    let new_graph = Self::generate_graph(&neighbours.0);
                    
                    // Convert the petgraph to a egui_graph (for adding labels)
                    let mut g = Graph::from(&new_graph);

                    // Grab all nodes indices into a Vec
                    let mut nodevec: Vec<NodeIndex> = Vec::new();
                    for n in g.nodes_iter() {
                        nodevec.push(n.0);
                    }

                    // Grab each node mutably!
                    for nodeindex in nodevec {
                        info!("Node Index: {nodeindex:?}");
                        let node = g.node_mut(nodeindex).unwrap();
                        info!("Node Object: {node:?}");
                    }
                    
                    // Store the generated graph for persistence between frames
                    self.graph = g;
                    self.last_neighbours_hash = Some(neighbours_hash);
                } else {
                    trace!("Graph data unchanged, skipping rebuild");
                }
                
                // Represent that visually!
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .show(ui, |ui| {
                        ui.label(format!("{} nodes", self.graph.node_count()));
                        trace!("Rendering graph with {} nodes", self.graph.node_count());
                        // Add settings
                        let settings_navigation = SettingsNavigation::new().with_zoom_and_pan_enabled(true).with_fit_to_screen_enabled(false);
                        let settings_interaction = SettingsInteraction::new().with_dragging_enabled(true).with_node_clicking_enabled(true);
                        let styles = SettingsStyle::new().with_labels_always(true);
                        ui.add(&mut DefaultGraphView::new(&mut self.graph).with_styles(&styles).with_navigations(&settings_navigation).with_interactions(&settings_interaction));
                    });
            }
            Err(e) => {
                debug!("Failed to get node neighbours: {e}");
                // Show empty graph if we can't get data
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .show(ui, |ui| {
                        ui.label("Error while loading neighbours:");
                        ui.separator();
                        ui.label(e.to_string());
                        ui.add(&mut DefaultGraphView::new(&mut self.graph));
                    });
            }
        }
    }

    /// Create a simple hash of the neighbour data to detect changes
    fn hash_neighbours(neighbours: &[NodeGraphNeighbour]) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        for neighbour in neighbours {
            neighbour.id.hash(&mut hasher);
            neighbour.neighbour_id.hash(&mut hasher);
            neighbour.time.hash(&mut hasher);
            neighbour.snr.to_bits().hash(&mut hasher); // Use to_bits() to avoid floating point comparison issues
        }
        hasher.finish()
    }

    /// This function takes all the nodes seen, and makes it into a nice graph structure.
    /// Neighbours are linked together.
    /// TODO: Investigate 'strengths' depending on SNR/RSSI
    fn generate_graph(neighbours: &[NodeGraphNeighbour]) -> StableGraph<(), ()> {
        // Create the empty graph
        let mut g = StableGraph::new();
        
        // Create a mapping from node IDs to node indices in the graph
        // This ensures we can reference nodes by their ID rather than having to search through the graph
        let mut node_indices: std::collections::HashMap<i64, petgraph::graph::NodeIndex> = std::collections::HashMap::new();
        
        // Process all neighbour relationships
        for neighbour in neighbours {
            // Add first node if it doesn't exist yet
            // Check if node_a already exists in our graph
            let node_a = if let Some(&idx) = node_indices.get(&neighbour.id) {
                // Node already exists, use the existing index
                idx
            } else {
                // Node doesn't exist, create it and store the index
                let idx = g.add_node(());
                node_indices.insert(neighbour.id, idx);
                idx
            };
            
            // Add second node if it doesn't exist yet
            // Check if node_b already exists in our graph
            let node_b = if let Some(&idx) = node_indices.get(&neighbour.neighbour_id) {
                // Node already exists, use the existing index
                idx
            } else {
                // Node doesn't exist, create it and store the index
                let idx = g.add_node(());
                node_indices.insert(neighbour.neighbour_id, idx);
                idx
            };
            
            // Add edge between the two nodes (if it doesn't already exist)
            // This prevents duplicate edges in case of bidirectional relationships
            if !g.contains_edge(node_a, node_b) {
                g.add_edge(node_a, node_b, ());
            }
        }
        // Return the graph
        debug!("Generated Graph: {g:?}");
        g
    }
}
