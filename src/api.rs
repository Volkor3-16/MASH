use crate::{
    cache::{ApiCache, NodeCache},
    structs::{FullNode, Messages, Node},
    CONFIG,
};
use log::{error, info};
use std::time::Duration;

// Global cache instances
lazy_static::lazy_static! {
    static ref NODELIST_CACHE: ApiCache = {
        let mut cache = ApiCache::new();
        cache.set_ttl("nodelist", Duration::from_secs(30)); // 30 second TTL for node list
        cache
    };

    static ref NODEINFO_CACHE: NodeCache = {
        NodeCache::new(Duration::from_secs(60)) // 1 minute TTL for node info
    };
}

// This module handles all requests to the YAMS API
// We still need to implement caching to not spam these requests on every egui update.

/// This function gets a list of all nodes seen by the server
pub(crate) fn get_nodelist() -> Result<Vec<Node>, reqwest::Error> {
    // Try to get from cache first
    if let Some(cached_nodes) = NODELIST_CACHE.get_cached::<Vec<Node>>("nodelist") {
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
    if let Err(e) = NODELIST_CACHE.set_cached("nodelist", &nodes) {
        error!("Failed to cache nodelist: {}", e);
    }

    Ok(nodes)
}

/// This function gets all the info about a singular node.
pub(crate) fn get_nodeinfo(nodeid: i64) -> Result<FullNode, reqwest::Error> {
    // Try to get from cache first
    if let Some(cached_fullnode) = NODEINFO_CACHE.get_cached::<FullNode>(nodeid) {
        info!("Using cached nodeinfo for node {}", nodeid);
        return Ok(cached_fullnode);
    }

    // If not in cache, make API call
    // Build the URL for the node we're asking about.
    let url = CONFIG.server.url.clone() + "/api/nodes/";
    let nodeurl = url + &nodeid.to_string();

    // Request it from the server, and handle the response error?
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
    if let Err(e) = NODEINFO_CACHE.set_cached(nodeid, &fullnode) {
        error!("Failed to cache nodeinfo for node {}: {}", nodeid, e);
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
