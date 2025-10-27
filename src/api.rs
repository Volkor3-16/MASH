use crate::{
    CONFIG, cache::GenericCache, structs::{FullNode, Messages, Neighbours, Node, NodeGraphNeighbours}
};
use log::{debug, error, info, trace};
use std::time::Duration;

// Global cache instance
lazy_static::lazy_static! {
    static ref GENERIC_CACHE: GenericCache = GenericCache::new();
}

// Initialize TTLs for different cache keys
fn init_cache_ttl() -> GenericCache {
    let mut cache = GenericCache::new();
    cache.set_ttl("nodelist", Duration::from_secs(30)); // 30 second TTL for node list
    cache.set_ttl("nodeinfo", Duration::from_secs(60)); // 1 minute TTL for node info
    cache.set_ttl("neighbours", Duration::from_secs(60)); // 1 minute TTL for neighbours
    cache
}

// This module handles all requests to the YAMS API
// We still need to implement caching to not spam these requests on every egui update.

/// This function gets a list of all nodes seen by the server
pub(crate) fn get_nodelist() -> Result<Vec<Node>, reqwest::Error> {
    // Try to get from cache first
    if let Some(cached_nodes) = GENERIC_CACHE.get_cached::<Vec<Node>>("nodelist") {
        info!("Using cached nodelist");
        return Ok(cached_nodes);
    }

    // If not in cache, make API call
    let url = CONFIG.server.url.clone() + "/api/nodes";

    let response = reqwest::blocking::get(url)?;
    if !response.status().is_success() {
        error!("API request failed with status: {}", response.status());
        return Err(response.error_for_status().unwrap_err());
    }

    let nodes: Vec<Node> = response.json()?;
    info!("Successfully fetched {} nodes", nodes.len());

    // Cache the result
    if let Err(e) = GENERIC_CACHE.set_cached("nodelist", &nodes) {
        error!("Failed to cache nodelist: {e}");
    }

    Ok(nodes)
}

/// This function gets all the info about a singular node.
pub(crate) fn get_nodeinfo(nodeid: i64) -> Result<FullNode, reqwest::Error> {
    // Create a cache key unique to the node
    let cache_key = format!("nodeinfo_{nodeid}");
    
    // Check if the entry exists in the cache
    if let Some(cached_fullnode) = GENERIC_CACHE.get_cached::<FullNode>(&cache_key) {
        info!("Using cached nodeinfo for node {nodeid}");
        return Ok(cached_fullnode);
    }

    // Make the web request if it's not in the cache
    let url = CONFIG.server.url.clone() + "/api/nodes/";
    let nodeurl = url + &nodeid.to_string();

    let response = reqwest::blocking::get(nodeurl)?;
    if !response.status().is_success() {
        error!("API request failed with status: {}", response.status());
        return Err(response.error_for_status().unwrap_err());
    }

    // Parse the response into a FullNode object
    let fullnode: FullNode = response.json()?;

    info!(
        "Successfully fetched node {}.",
        fullnode
            .node
            .user_sname
            .clone()
            .unwrap_or(fullnode.node.num.to_string())
    );

    // Cache the result
    if let Err(e) = GENERIC_CACHE.set_cached(&cache_key, &fullnode) {
        error!("Failed to cache nodeinfo for node {nodeid}: {e}");
    }

    Ok(fullnode)
}

/// This function gets all the messages seen by the server
/// We use a cursor to grab more than 500 messages at a time.
pub(crate) fn get_messages(cursor: Option<i64>) -> Result<Vec<Messages>, reqwest::Error> {
    todo!()
}

/// This function gets all the info needed for map display
/// - Node names
/// - Locations
/// - Neighbour Links
/// - Last Heard
/// - And more soon!?!
pub(crate) fn get_mapinfo() {
    todo!()
}

/// This function gets all the packets seen by the server
/// We use a cursor to grab more than 500 at a time.
pub(crate) fn get_packets(cursor: Option<i64>) {
    todo!()
}


/// This function gets all the unique node neighbours seen by the server
/// Used for generated node graphs
pub(crate) fn get_node_neighbours() -> Result<NodeGraphNeighbours, reqwest::Error> {   
    // Check if the entry exists in the cache
    if let Some(cached_neighbours) = GENERIC_CACHE.get_cached::<NodeGraphNeighbours>("neighbours") {
        trace!("Using cached neighbours for node neighbours");
        return Ok(cached_neighbours);
    }

    // Make the web request if it's not in the cache
    let url = CONFIG.server.url.clone() + "/api/nodeneighbours";
    let response = reqwest::blocking::get(&url)?;
    
    // If there's a error, log and return it
    if !response.status().is_success() {
        error!("Failed to fetch node neighbours: {}", response.status());
        return Err(reqwest::Error::from(response.error_for_status().unwrap_err()));
    }

    // Parse the response into the NodeGraphNeighbours struct
    let neighbours: NodeGraphNeighbours = response.json()?;
    debug!("Fetched {} node neighbours", neighbours.0.len());

    // Cache the result (or log error)
    if let Err(e) = GENERIC_CACHE.set_cached("neighbours", neighbours.clone()) {
        error!("Failed to cache neighbour data: {e}");
    }
    
    Ok(neighbours)
}