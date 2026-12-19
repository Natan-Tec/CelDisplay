//! Video frame types

use bytes::Bytes;
use cel_display_core::types::Resolution;
use std::time::SystemTime;

/// Raw video frame
#[derive(Debug, Clone)]
pub struct RawFrame {
    pub data: Bytes,
    pub resolution: Resolution,
    pub format: PixelFormat,
    pub timestamp: SystemTime,
    pub stride: usize,
}

/// Encoded video frame
#[derive(Debug, Clone)]
pub struct EncodedFrame {
    pub data: Bytes,
    pub is_keyframe: bool,
    pub timestamp: SystemTime,
    pub pts: i64,
    pub dts: i64,
}

/// Pixel format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    RGBA,
    BGRA,
    RGB24,
    BGR24,
    NV12,
    YUV420P,
}

impl PixelFormat {
    pub fn bytes_per_pixel(&self) -> usize {
        match self {
            PixelFormat::RGBA | PixelFormat::BGRA => 4,
            PixelFormat::RGB24 | PixelFormat::BGR24 => 3,
            PixelFormat::NV12 | PixelFormat::YUV420P => 1, // planar
        }
    }
}

/// Frame source trait
#[async_trait::async_trait]
pub trait FrameSource: Send + Sync {
    async fn next_frame(&mut self) -> anyhow::Result<RawFrame>;
    fn resolution(&self) -> Resolution;
    fn pixel_format(&self) -> PixelFormat;
}
