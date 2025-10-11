use serde::Deserialize;

/// Holds the individual config segments.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub logging: LoggingConfig,
    pub gui: GuiConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub url: String,
}

/// Holds the config for logging
#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

/// Holds the config for the GUI
#[derive(Debug, Clone, Deserialize)]
pub struct GuiConfig {
    pub units: String,
}

impl GuiConfig {
    pub fn get_unit_shorthand(&self) -> Option<&'static str> {
        match self.units.to_lowercase().as_str() {
            "centimeters" => Some("cm"),
            "meters" => Some("m"),
            "kilometers" => Some("km"),
            "inches" => Some("inch"),
            "feet" => Some("ft"),
            "yards" => Some("yd"),
            "miles" => Some("mi"),
            _ => None,
        }
    }
}

// Defaults

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            url: "http://127.0.0.1:8000".to_string(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "INFO".to_string(),
        }
    }
}

impl Default for GuiConfig {
    fn default() -> Self {
        Self {
            units: "Kilometers".to_string(),
        }
    }
}
