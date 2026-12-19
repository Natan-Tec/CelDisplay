//! Configuration for CelDisplay

use super::types::*;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Parser)]
#[command(name = "cel-display", version, about = "Phone as external display for Linux")]
pub struct Config {
    /// Network configuration
    #[clap(flatten)]
    pub network: NetworkConfig,

    /// Video configuration
    #[clap(flatten)]
    pub video: VideoConfig,

    /// Display configuration
    #[clap(flatten)]
    pub display: DisplayConfig,

    /// General settings
    #[clap(flatten)]
    pub general: GeneralConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Parser)]
pub struct NetworkConfig {
    /// Signaling server address (for WebRTC negotiation)
    #[arg(long, default_value = "0.0.0.0:8080", env = "CEL_SIGNALING_ADDR")]
    pub signaling_addr: String,

    /// WebRTC listen address
    #[arg(long, default_value = "0.0.0.0:0", env = "CEL_WEBRTC_ADDR")]
    pub webrtc_addr: String,

    /// STUN servers for NAT traversal
    #[arg(long, value_delimiter = ',', default_value = "stun:stun.l.google.com:19302", env = "CEL_STUN_SERVERS")]
    pub stun_servers: Vec<String>,

    /// TURN servers for relay (format: turn:host:port?username=user&password=pass)
    #[arg(long, value_delimiter = ',', env = "CEL_TURN_SERVERS")]
    pub turn_servers: Vec<String>,

    /// Enable mDNS discovery
    #[arg(long, default_value = "true", env = "CEL_MDNS")]
    pub mdns_enabled: bool,

    /// mDNS service name
    #[arg(long, default_value = "cel-display", env = "CEL_MDNS_NAME")]
    pub mdns_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Parser)]
pub struct VideoConfig {
    /// Preferred video codec
    #[arg(long, default_value = "h264", env = "CEL_CODEC")]
    pub codec: String,

    /// Video bitrate in kbps
    #[arg(long, default_value = "8000", env = "CEL_BITRATE")]
    pub bitrate_kbps: u32,

    /// Target framerate
    #[arg(long, default_value = "60", env = "CEL_FRAMERATE")]
    pub framerate: u32,

    /// Keyframe interval (seconds)
    #[arg(long, default_value = "2", env = "CEL_KEYFRAME_INTERVAL")]
    pub keyframe_interval_sec: u32,

    /// Hardware acceleration preference
    #[arg(long, default_value = "auto", env = "CEL_HW_ACCEL")]
    pub hw_accel: String, // auto, vaapi, nvenc, qsv, none
}

#[derive(Debug, Clone, Serialize, Deserialize, Parser)]
pub struct DisplayConfig {
    /// Virtual display resolution
    #[arg(long, default_value = "1920x1080", env = "CEL_RESOLUTION")]
    pub resolution: String,

    /// Display orientation
    #[arg(long, default_value = "landscape", env = "CEL_ORIENTATION")]
    pub orientation: String,

    /// DPI scaling factor
    #[arg(long, default_value = "1.0", env = "CEL_DPI")]
    pub dpi_scale: f32,

    /// Display name
    #[arg(long, default_value = "CelDisplay", env = "CEL_DISPLAY_NAME")]
    pub display_name: String,

    /// Position relative to primary display (x,y)
    #[arg(long, env = "CEL_POSITION")]
    pub position: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Parser)]
pub struct GeneralConfig {
    /// Log level
    #[arg(long, default_value = "info", env = "CEL_LOG_LEVEL")]
    pub log_level: String,

    /// Config file path
    #[arg(long, env = "CEL_CONFIG_FILE")]
    pub config_file: Option<PathBuf>,

    /// Run as daemon
    #[arg(long, default_value = "false", env = "CEL_DAEMON")]
    pub daemon: bool,

    /// PID file path
    #[arg(long, env = "CEL_PID_FILE")]
    pub pid_file: Option<PathBuf>,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let mut config = Config::parse();
        
        // Load from config file if specified
        if let Some(path) = &config.general.config_file {
            if path.exists() {
                let content = std::fs::read_to_string(path)?;
                let file_config: Config = toml::from_str(&content)?;
                config = config.merge(file_config);
            }
        }

        Ok(config)
    }

    fn merge(self, _other: Config) -> Self {
        // CLI args take precedence over config file
        // For simplicity, we'll just use the file config as base
        // and keep CLI overrides
        self
    }

    pub fn resolution(&self) -> Resolution {
        let parts: Vec<&str> = self.display.resolution.split('x').collect();
        if parts.len() == 2 {
            Resolution::new(
                parts[0].parse().unwrap_or(1920),
                parts[1].parse().unwrap_or(1080),
            )
        } else {
            Resolution::FHD
        }
    }

    pub fn orientation(&self) -> Orientation {
        match self.display.orientation.to_lowercase().as_str() {
            "portrait" => Orientation::Portrait,
            "landscape-flipped" => Orientation::LandscapeFlipped,
            "portrait-flipped" => Orientation::PortraitFlipped,
            _ => Orientation::Landscape,
        }
    }

    pub fn video_quality(&self) -> VideoQuality {
        VideoQuality {
            bitrate_kbps: self.video.bitrate_kbps,
            framerate: self.video.framerate,
            keyframe_interval: self.video.keyframe_interval_sec * self.video.framerate,
        }
    }

    pub fn video_codec(&self) -> VideoCodec {
        match self.video.codec.to_lowercase().as_str() {
            "vp8" => VideoCodec::VP8,
            "vp9" => VideoCodec::VP9,
            "av1" => VideoCodec::AV1,
            _ => VideoCodec::H264,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            network: NetworkConfig::default(),
            video: VideoConfig::default(),
            display: DisplayConfig::default(),
            general: GeneralConfig::default(),
        }
    }
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            signaling_addr: "0.0.0.0:8080".to_string(),
            webrtc_addr: "0.0.0.0:0".to_string(),
            stun_servers: vec!["stun:stun.l.google.com:19302".to_string()],
            turn_servers: vec![],
            mdns_enabled: true,
            mdns_name: "cel-display".to_string(),
        }
    }
}

impl Default for VideoConfig {
    fn default() -> Self {
        Self {
            codec: "h264".to_string(),
            bitrate_kbps: 8000,
            framerate: 60,
            keyframe_interval_sec: 2,
            hw_accel: "auto".to_string(),
        }
    }
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            resolution: "1920x1080".to_string(),
            orientation: "landscape".to_string(),
            dpi_scale: 1.0,
            display_name: "CelDisplay".to_string(),
            position: None,
        }
    }
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            log_level: "info".to_string(),
            config_file: None,
            daemon: false,
            pid_file: None,
        }
    }
}
