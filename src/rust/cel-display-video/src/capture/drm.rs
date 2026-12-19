//! DRM/KMS capture - placeholder

use super::{FrameSource, PixelFormat, RawFrame};
use cel_display_core::types::Resolution;
use anyhow::Result;
use std::time::SystemTime;

/// DRM capture placeholder
pub struct DrmCapture {
    resolution: Resolution,
    format: PixelFormat,
}

impl DrmCapture {
    pub async fn new(resolution: Resolution) -> Result<Self> {
        // Check for DRM device
        if !std::path::Path::new("/dev/dri/card0").exists() 
            && !std::path::Path::new("/dev/dri/card1").exists() {
            return Err(anyhow::anyhow!("No DRM device found"));
        }
        
        Err(anyhow::anyhow!("DRM capture not fully implemented"))
    }
}

#[async_trait::async_trait]
impl FrameSource for DrmCapture {
    async fn next_frame(&mut self) -> Result<RawFrame> {
        unimplemented!("DRM capture needs full libdrm integration")
    }

    fn resolution(&self) -> Resolution {
        self.resolution
    }

    fn pixel_format(&self) -> PixelFormat {
        self.format
    }
}
