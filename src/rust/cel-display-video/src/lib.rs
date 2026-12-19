//! CelDisplay Video - Video capture and encoding

pub mod capture;
pub mod encoder;
pub mod frame;

pub use capture::{CaptureBackend, CaptureManager, create_frame_source};
pub use encoder::{VideoEncoder, detect_hw_accel};
pub use frame::{EncodedFrame, PixelFormat, RawFrame, FrameSource};
