//! CelDisplay Host - Linux application that turns phone into external display

use cel_display_core::config::Config;
use cel_display_core::types::*;
use cel_display_network::signaling::{SignalingClient, SignalingServer};
use cel_display_network::streaming::{WebRTCStreamer, StreamConfig};
use cel_display_network::discovery::{ServiceDiscovery, PairingManager};
use cel_display_video::capture::{create_frame_source, CaptureBackend, CaptureManager};
use cel_display_video::encoder::detect_hw_accel;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{info, error, warn};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Load configuration
    let config = Config::load()?;
    info!("Starting CelDisplay Host");
    info!("Resolution: {}", config.display.resolution);
    info!("Codec: {}", config.video.codec);
    info!("Hardware acceleration: {}", config.video.hw_accel);

    // Detect hardware acceleration
    let hw_accel = if config.video.hw_accel == "auto" {
        detect_hw_accel()
    } else {
        &config.video.hw_accel
    };
    info!("Using hardware acceleration: {}", hw_accel);

    // Create frame capture source
    let resolution = config.resolution();
    let backend = match config.video.hw_accel.as_str() {
        "drm" => CaptureBackend::DRM,
        "x11" => CaptureBackend::X11,
        "wayland" => CaptureBackend::Wayland,
        "pipewire" => CaptureBackend::PipeWire,
        _ => CaptureBackend::Auto,
    };

    let frame_source = create_frame_source(backend, resolution).await?;
    info!("Frame capture initialized: {}x{}", resolution.width, resolution.height);

    // Create capture manager
    let (mut capture_manager, frame_rx) = CaptureManager::new(
        frame_source,
        config.video.framerate,
        5,
    );

    // Create stream config
    let stream_config = StreamConfig {
        resolution,
        codec: config.video_codec(),
        quality: config.video_quality(),
        stun_servers: config.network.stun_servers.clone(),
        turn_servers: config.network.turn_servers.clone(),
        hw_accel: config.video.hw_accel.clone(),
    };

    // Create WebRTC streamer
    let mut streamer = WebRTCStreamer::new(stream_config);
    streamer.init(frame_rx).await?;
    info!("WebRTC streamer initialized");

    // Setup signaling
    let signaling_addr = config.network.signaling_addr.parse()?;
    let signaling_server = SignalingServer::new(signaling_addr);
    
    // Start signaling server in background
    let server_handle = tokio::spawn(async move {
        if let Err(e) = signaling_server.run().await {
            error!("Signaling server error: {}", e);
        }
    });

    // Start mDNS discovery
    let mut discovery = ServiceDiscovery::new()?;
    let display_name = config.display.display_name.clone();
    let mdns_port = signaling_addr.port();
    let mut props = std::collections::HashMap::new();
    props.insert("version".to_string(), "0.1.0".to_string());
    props.insert("resolution".to_string(), format!("{}x{}", resolution.width, resolution.height));
    discovery.register_service(&display_name, mdns_port, props).await?;

    // Generate pairing code
    let pairing = PairingManager::new();
    let pairing_code = pairing.generate_code(&display_name).await;
    info!("Pairing code: {}", pairing_code);
    info!("Enter this code in the CelDisplay app on your phone");

    // Start capture
    let capture_handle = tokio::spawn(async move {
        if let Err(e) = capture_manager.run().await {
            error!("Capture error: {}", e);
        }
    });

    // For now, we'll create a simple signaling client flow
    // In practice, this would wait for a phone to connect via the pairing code
    
    info!("CelDisplay Host running. Press Ctrl+C to stop.");
    
    // Wait for shutdown signal
    tokio::signal::ctrl_c().await?;
    
    info!("Shutting down...");
    
    // Cleanup
    server_handle.abort();
    capture_handle.abort();
    discovery.shutdown().await;
    
    Ok(())
}
