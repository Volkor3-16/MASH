use std::time::Duration;
use figment::{Figment, providers::{Format, Toml, Env}};
use lazy_static::lazy_static;
use log::{error, info, debug};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

mod config;
// mod gui;
mod api;
mod structs;
mod cache;
mod gui;

use crate::config::AppConfig;

// Setup the config globally because I can't figure out how to pass it to functions I don't call directly.
// This is evaluated at runtime, and not compilation. \o/
// Also, we try to merge configs. so envvars > config > defaults > error
lazy_static! {
    pub static ref CONFIG: AppConfig = {
        let config = Figment::new()
            .merge(Toml::file("config.toml"))
            .merge(Env::prefixed("yamm_"))
            .extract()
            .unwrap_or_default();
        info!("Loaded Config!");
        debug!("full config: {:?}", config);
        config
    };
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer().compact())
        .with(EnvFilter::new(&CONFIG.logging.level))
        .init();

    // Test print the output of a request using cache
    let nodes = api::get_nodelist();
    match nodes {
        Ok(nodes) => info!("NodeList: {:?}", nodes),
        Err(e) => error!("Failed to fetch nodes: {}", e),
    }

    gui::run_gui();
    Ok(())
}

pub mod built_info {
    include!(concat!(env!("OUT_DIR"), "/built.rs"));
}
