//! Video encoding using FFmpeg - stub implementation

use super::frame::{EncodedFrame, RawFrame};
use cel_display_core::types::{Resolution, VideoCodec, VideoQuality};
use bytes::Bytes;
use std::time::SystemTime;

pub struct VideoEncoder {
    pts: i64,
    framerate: u32,
}

impl VideoEncoder {
    pub fn new(
        _codec_type: VideoCodec,
        _resolution: Resolution,
        quality: VideoQuality,
        _hw_accel: &str,
    ) -> anyhow::Result<Self> {
        // Stub - real implementation needs ffmpeg-next 9.1 API
        Ok(Self {
            pts: 0,
            framerate: quality.framerate,
        })
    }

    pub fn encode(&mut self, frame: &RawFrame) -> anyhow::Result<Vec<EncodedFrame>> {
        // Stub: just return the raw frame data as "encoded"
        // Real implementation would use ffmpeg to encode
        self.pts += 1;
        Ok(vec![EncodedFrame {
            data: frame.data.clone(),
            is_keyframe: self.pts % 60 == 0,
            timestamp: SystemTime::now(),
            pts: self.pts,
            dts: self.pts,
        }])
    }

    pub fn flush(&mut self) -> anyhow::Result<Vec<EncodedFrame>> {
        Ok(vec![])
    }
}

/// Hardware acceleration detection
pub fn detect_hw_accel() -> &'static str {
    // Check for NVIDIA
    if std::path::Path::new("/dev/nvidia0").exists() || std::path::Path::new("/dev/nvidiactl").exists() {
        return "nvenc";
    }
    
    // Check for VAAPI (Intel/AMD)
    if std::path::Path::new("/dev/dri/renderD128").exists() {
        return "vaapi";
    }

    "none"
}
