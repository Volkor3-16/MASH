use egui::Color32;
use serde::{Deserialize, Serialize};

/// Struct to serialize Node rows into JSON
/// We only use this for building a List of Nodes
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Node {
    pub num: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_lname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_sname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hw_model: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_licensed: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_level: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub altitude: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision_bits: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_heard: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_heard: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_util: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airutiltx: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uptime: Option<i64>,
}

// For better handling colours.
#[derive(Debug, Clone)]
pub struct NodeColors {
    pub background: Color32,
    pub foreground: Color32,
}

impl NodeColors {
    pub fn new(background: Color32, foreground: Color32) -> Self {
        Self {
            background,
            foreground,
        }
    }
}

impl Node {
    /// Returns the 'meshtastic' brand of colours.
    pub fn colors(&self) -> NodeColors {
        let num = self.num as u32;

        // Extract the RGB Bytes from the lower 24 bits of the node number
        let r = ((num & 0xFF0000) >> 16) as f64;
        let g = ((num & 0x00FF00) >> 8) as f64;
        let b = (num & 0x0000FF) as f64;

        // Perceived brightness (same formula as android)
        let brightness = (r * 0.299 + g * 0.587 + b * 0.114) / 255.0;

        // Foreground text colour for visibility
        let foreground = if brightness > 0.5 {
            Color32::BLACK
        } else {
            Color32::WHITE
        };

        // Background colour from node ID
        let background = Color32::from_rgb(r as u8, g as u8, b as u8);

        NodeColors::new(background, foreground)
    }

    /// Returns a icon representing Battery level
    pub fn get_battery_icon(&self) -> &'static str {
        let battery_level = self.battery_level.unwrap_or_default();
        match battery_level {
            0..=100 => {
                // If it's less than 5%, show as empty.
                if battery_level <= 5 {
                    egui_material_icons::icons::ICON_BATTERY_HORIZ_000
                // 6% to 25%, show 'low'
                } else if battery_level <= 25 {
                    egui_material_icons::icons::ICON_BATTERY_LOW
                // 26% to 50%, show 'half'
                } else if battery_level <= 50 {
                    egui_material_icons::icons::ICON_BATTERY_HORIZ_050
                // 51% to 75%, show 3/4 full
                } else if battery_level <= 75 {
                    egui_material_icons::icons::ICON_BATTERY_HORIZ_075
                } else {
                    // otherwise, it's full!
                    egui_material_icons::icons::ICON_BATTERY_FULL_ALT
                }
            }
            // For when a node is plugged in, show the plug.
            101 => egui_material_icons::icons::ICON_POWER,
            // If something odd happens, show empty.
            _ => egui_material_icons::icons::ICON_BATTERY_HORIZ_000,
        }
    }

    /// Returns a colored icon representing Battery level
    pub fn get_colored_battery_icon(&self) -> egui::Color32 {
        let battery_level = self.battery_level.unwrap_or_default();

        if battery_level <= 25 {
            egui::Color32::RED // Low battery - red
        } else if battery_level <= 50 {
            egui::Color32::ORANGE // Medium battery - yellow
        } else if battery_level <= 75 {
            egui::Color32::YELLOW // Good battery - green
        } else if battery_level == 101 {
            egui::Color32::WHITE // Plugged in - White
        } else {
            egui::Color32::GREEN // 75 -> 100%, Green.
        }
    }
}

// Full Node Information
// This is used for ALL information about a specific node.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FullNode {
    pub node: Node,
    pub messages: Vec<Messages>,
    pub location_history: Vec<LocationHistory>,
    pub telemetry: Vec<Telemetry>,
    pub neighbours: Neighbours,
    pub nodeloudness: NodeLoudness,
}

/// This is the struct for messages.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Messages {
    pub id: i64, // Packet ID, not Node ID.
    pub sender: i64,
    pub destination: i64,
    pub time: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LocationHistory {
    pub time: i64,
    pub longitude: f64,
    pub latitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub altitude: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision_bits: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Telemetry {
    pub time: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_level: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_util: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub airutiltx: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_humidity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barometric_pressure: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_resistance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iaq: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lux: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_direction: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_gust: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_lull: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radiation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rainfall_1h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rainfall_24h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pm10: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pm25: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pm100: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heart_bpm: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sp_o2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_temperature: Option<f64>,
}

impl Telemetry {
    // Helper methods for checking presence of specific fields
    pub fn has_temperature(&self) -> bool {
        self.temperature.is_some()
    }

    pub fn has_humidity(&self) -> bool {
        self.relative_humidity.is_some()
    }

    pub fn has_pressure(&self) -> bool {
        self.barometric_pressure.is_some()
    }

    pub fn has_gas_resistance(&self) -> bool {
        self.gas_resistance.is_some()
    }

    pub fn has_distance(&self) -> bool {
        self.distance.is_some()
    }

    pub fn has_iaq(&self) -> bool {
        self.iaq.is_some()
    }

    pub fn has_lux(&self) -> bool {
        self.lux.is_some()
    }

    pub fn has_wind_direction(&self) -> bool {
        self.wind_direction.is_some()
    }

    pub fn has_wind_speed(&self) -> bool {
        self.wind_speed.is_some()
    }

    pub fn has_wind_gust(&self) -> bool {
        self.wind_gust.is_some()
    }

    pub fn has_wind_lull(&self) -> bool {
        self.wind_lull.is_some()
    }

    pub fn has_radiation(&self) -> bool {
        self.radiation.is_some()
    }

    pub fn has_rainfall_1h(&self) -> bool {
        self.rainfall_1h.is_some()
    }

    pub fn has_rainfall_24h(&self) -> bool {
        self.rainfall_24h.is_some()
    }

    pub fn has_pm10(&self) -> bool {
        self.pm10.is_some()
    }

    pub fn has_pm25(&self) -> bool {
        self.pm25.is_some()
    }

    pub fn has_pm100(&self) -> bool {
        self.pm100.is_some()
    }

    pub fn has_co2(&self) -> bool {
        self.co2.is_some()
    }

    pub fn has_heart_bpm(&self) -> bool {
        self.heart_bpm.is_some()
    }

    pub fn has_sp_o2(&self) -> bool {
        self.sp_o2.is_some()
    }

    pub fn has_body_temperature(&self) -> bool {
        self.body_temperature.is_some()
    }

    // Check the existence of /any/ of them.
    pub fn has_any_sensor(&self) -> bool {
        self.temperature.is_some()
            || self.relative_humidity.is_some()
            || self.barometric_pressure.is_some()
            || self.iaq.is_some()
            || self.distance.is_some()
            || self.lux.is_some()
            || self.wind_direction.is_some()
            || self.wind_speed.is_some()
            || self.wind_gust.is_some()
            || self.wind_lull.is_some()
            || self.radiation.is_some()
            || self.rainfall_1h.is_some()
            || self.rainfall_24h.is_some()
            || self.pm10.is_some()
            || self.pm25.is_some()
            || self.pm100.is_some()
            || self.co2.is_some()
            || self.heart_bpm.is_some()
            || self.sp_o2.is_some()
            || self.body_temperature.is_some()
    }

    // Get the latest value for a specific field
    pub fn get_temperature(&self) -> Option<f64> {
        self.temperature
    }
    pub fn get_humidity(&self) -> Option<f64> {
        self.relative_humidity
    }
    pub fn get_pressure(&self) -> Option<f64> {
        self.barometric_pressure
    }
    pub fn get_iaq(&self) -> Option<i64> {
        self.iaq
    }
    pub fn get_gas_resistance(&self) -> Option<f64> {
        self.gas_resistance
    }
    pub fn get_lux(&self) -> Option<f64> {
        self.lux
    }
    pub fn get_distance(&self) -> Option<f64> {
        self.distance
    }
    pub fn get_wind_direction(&self) -> Option<f64> {
        self.wind_direction
    }
    pub fn get_wind_speed(&self) -> Option<f64> {
        self.wind_speed
    }
    pub fn get_wind_gust(&self) -> Option<f64> {
        self.wind_gust
    }
    pub fn get_wind_lull(&self) -> Option<f64> {
        self.wind_lull
    }
    pub fn get_radiation(&self) -> Option<f64> {
        self.radiation
    }
    pub fn get_rainfall_1h(&self) -> Option<f64> {
        self.rainfall_1h
    }
    pub fn get_rainfall_24h(&self) -> Option<f64> {
        self.rainfall_24h
    }
    pub fn get_pm10(&self) -> Option<f64> {
        self.pm10
    }
    pub fn get_pm25(&self) -> Option<f64> {
        self.pm25
    }
    pub fn get_pm100(&self) -> Option<f64> {
        self.pm100
    }
    pub fn get_co2(&self) -> Option<f64> {
        self.co2
    }
    pub fn get_heart_bpm(&self) -> Option<i64> {
        self.heart_bpm
    }
    pub fn get_sp_o2(&self) -> Option<f64> {
        self.sp_o2
    }
    pub fn get_body_temperature(&self) -> Option<f64> {
        self.body_temperature
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Neighbours {
    pub forward_neighbours: Vec<ForwardNeighbours>,
    pub backward_neighbours: Vec<BackwardNeighbours>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ForwardNeighbours {
    pub neighbour_id: i64,
    pub time: i64,
    pub snr: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BackwardNeighbours {
    pub id: i64,
    pub time: i64,
    pub snr: f64,
}



#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NodeGraphNeighbour {
    pub id: i64,
    pub neighbour_id: i64,
    pub time: i64,
    pub snr: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NodeGraphNeighbours(pub Vec<NodeGraphNeighbour>);

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NodeLoudness {
    pub text_message: i64,
    pub position: i64,
    pub nodeinfo: i64,
    pub routing: i64,
    pub telemetry: i64,
    pub traceroute: i64,
}
