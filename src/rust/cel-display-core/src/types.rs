//! Core types for CelDisplay

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Display resolution
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

impl Resolution {
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub const HD: Resolution = Resolution::new(1280, 720);
    pub const FHD: Resolution = Resolution::new(1920, 1080);
    pub const QHD: Resolution = Resolution::new(2560, 1440);
    pub const FOUR_K: Resolution = Resolution::new(3840, 2160);
}

/// Display orientation
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Orientation {
    #[default]
    Landscape,
    Portrait,
    LandscapeFlipped,
    PortraitFlipped,
}

/// Video codec preference
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum VideoCodec {
    #[default]
    H264,
    VP8,
    VP9,
    AV1,
}

/// Video quality settings
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VideoQuality {
    pub bitrate_kbps: u32,
    pub framerate: u32,
    pub keyframe_interval: u32,
}

impl Default for VideoQuality {
    fn default() -> Self {
        Self {
            bitrate_kbps: 8000,
            framerate: 60,
            keyframe_interval: 60,
        }
    }
}

/// Input event types from phone
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputEvent {
    /// Touch events
    Touch {
        id: u32,
        x: f32,
        y: f32,
        pressure: f32,
        action: TouchAction,
    },
    /// Mouse events
    Mouse {
        x: i32,
        y: i32,
        button: MouseButton,
        action: MouseAction,
    },
    /// Keyboard events
    Keyboard {
        key: String,
        action: KeyAction,
        modifiers: Vec<KeyModifier>,
    },
    /// Scroll events
    Scroll {
        x: i32,
        y: i32,
        delta_x: f32,
        delta_y: f32,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TouchAction {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MouseAction {
    Press,
    Release,
    Move,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum KeyAction {
    Press,
    Release,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum KeyModifier {
    Shift,
    Ctrl,
    Alt,
    Meta,
    Super,
}

/// Session information
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionInfo {
    pub id: Uuid,
    pub resolution: Resolution,
    pub orientation: Orientation,
    pub codec: VideoCodec,
    pub quality: VideoQuality,
    pub created_at: u64,
}

/// Network signaling message
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SignalingMessage {
    Offer { sdp: String, session_id: Uuid },
    Answer { sdp: String, session_id: Uuid },
    IceCandidate { candidate: String, session_id: Uuid },
    Join { session_id: Uuid, display_name: String },
    Leave { session_id: Uuid },
    Error { message: String },
    Ping,
    Pong,
}

impl Resolution {
    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn rotated(&self) -> Self {
        Self::new(self.height, self.width)
    }
}
