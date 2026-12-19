//! X11 capture - simplified stub (needs full x11rb integration)

use super::{FrameSource, PixelFormat, RawFrame};
use cel_display_core::types::Resolution;
use anyhow::{Context, Result};
use std::time::SystemTime;

/// X11 capture placeholder - implement with x11rb properly
pub struct X11Capture {
    resolution: Resolution,
    format: PixelFormat,
}

impl X11Capture {
    pub async fn new(resolution: Resolution) -> Result<Self> {
        // Check if we're on X11
        if std::env::var("DISPLAY").is_err() {
            return Err(anyhow::anyhow!("No DISPLAY environment variable"));
        }
        
        // For now, return error to fall back to other backends
        // Full implementation needs proper x11rb API
        Err(anyhow::anyhow!("X11 capture not fully implemented - use DRM or PipeWire"))
    }
}

#[async_trait::async_trait]
impl FrameSource for X11Capture {
    async fn next_frame(&mut self) -> Result<RawFrame> {
        unimplemented!("X11 capture needs full x11rb integration")
    }

    fn resolution(&self) -> Resolution {
        self.resolution
    }

    fn pixel_format(&self) -> PixelFormat {
        self.format
    }
}
