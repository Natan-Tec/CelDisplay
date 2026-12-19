//! Screen capture backends

pub mod drm;
pub mod x11;
pub mod wayland;

pub use drm::DrmCapture;
pub use x11::X11Capture;
pub use wayland::{WaylandCapture, PipeWireCapture};

use super::frame::{FrameSource, PixelFormat, RawFrame};
use cel_display_core::types::Resolution;
use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureBackend {
    Auto,
    DRM,
    X11,
    Wayland,
    PipeWire,
}

pub async fn create_frame_source(
    backend: CaptureBackend,
    resolution: Resolution,
) -> Result<Box<dyn FrameSource>> {
    let backends = match backend {
        CaptureBackend::Auto => vec![
            CaptureBackend::DRM,
            CaptureBackend::PipeWire,
            CaptureBackend::Wayland,
            CaptureBackend::X11,
        ],
        b => vec![b],
    };

    let mut last_error = None;
    for b in backends {
        match create_backend(b, resolution).await {
            Ok(source) => return Ok(source),
            Err(e) => {
                tracing::warn!("Backend {:?} failed: {}", b, e);
                last_error = Some(e);
            }
        }
    }

    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("No capture backend available")))
}

async fn create_backend(backend: CaptureBackend, resolution: Resolution) -> Result<Box<dyn FrameSource>> {
    match backend {
        CaptureBackend::DRM => {
            drm::DrmCapture::new(resolution).await.map(|c| Box::new(c) as Box<dyn FrameSource>)
        }
        CaptureBackend::X11 => {
            x11::X11Capture::new(resolution).await.map(|c| Box::new(c) as Box<dyn FrameSource>)
        }
        CaptureBackend::Wayland => {
            wayland::WaylandCapture::new(resolution).await.map(|c| Box::new(c) as Box<dyn FrameSource>)
        }
        CaptureBackend::PipeWire => {
            wayland::PipeWireCapture::new(resolution).await.map(|c| Box::new(c) as Box<dyn FrameSource>)
        }
        CaptureBackend::Auto => unreachable!(),
    }
}

pub struct CaptureManager {
    source: Box<dyn FrameSource>,
    frame_tx: tokio::sync::mpsc::Sender<RawFrame>,
    target_fps: u32,
}

impl CaptureManager {
    pub fn new(source: Box<dyn FrameSource>, target_fps: u32, buffer_size: usize) -> (Self, tokio::sync::mpsc::Receiver<RawFrame>) {
        let (frame_tx, frame_rx) = tokio::sync::mpsc::channel(buffer_size);
        let manager = Self {
            source,
            frame_tx,
            target_fps,
        };
        (manager, frame_rx)
    }

    pub async fn run(&mut self) -> Result<()> {
        let frame_interval = std::time::Duration::from_millis(1000 / self.target_fps as u64);
        
        loop {
            let start = std::time::Instant::now();
            
            match self.source.next_frame().await {
                Ok(frame) => {
                    if self.frame_tx.send(frame).await.is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!("Capture error: {}", e);
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
            }

            let elapsed = start.elapsed();
            if elapsed < frame_interval {
                tokio::time::sleep(frame_interval - elapsed).await;
            }
        }

        Ok(())
    }
}
