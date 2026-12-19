//! WebRTC media streaming - simplified stub

use cel_display_core::types::{Resolution, VideoCodec, VideoQuality};
use cel_display_core::error::*;
use cel_display_video::frame::RawFrame;
use webrtc::api::media_engine::MediaEngine;
use webrtc::api::APIBuilder;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::track::track_local::track_local_static_rtp::TrackLocalStaticRTP;
use webrtc::track::track_local::TrackLocal;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

/// WebRTC streamer for sending video to phone
pub struct WebRTCStreamer {
    config: StreamConfig,
    peer_connection: Option<Arc<webrtc::peer_connection::RTCPeerConnection>>,
    video_track: Option<Arc<TrackLocalStaticRTP>>,
    frame_rx: Option<mpsc::Receiver<RawFrame>>,
}

#[derive(Debug, Clone)]
pub struct StreamConfig {
    pub resolution: Resolution,
    pub codec: VideoCodec,
    pub quality: VideoQuality,
    pub stun_servers: Vec<String>,
    pub turn_servers: Vec<String>,
    pub hw_accel: String,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            resolution: Resolution::FHD,
            codec: VideoCodec::H264,
            quality: VideoQuality::default(),
            stun_servers: vec!["stun:stun.l.google.com:19302".to_string()],
            turn_servers: vec![],
            hw_accel: "auto".to_string(),
        }
    }
}

impl WebRTCStreamer {
    pub fn new(config: StreamConfig) -> Self {
        Self {
            config,
            peer_connection: None,
            video_track: None,
            frame_rx: None,
        }
    }

    pub async fn init(&mut self, frame_rx: mpsc::Receiver<RawFrame>) -> Result<()> {
        self.frame_rx = Some(frame_rx);
        
        // Create WebRTC peer connection
        let mut media_engine = MediaEngine::default();
        
        // Register default codecs
        media_engine.register_default_codecs().map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;

        let api = APIBuilder::new()
            .with_media_engine(media_engine)
            .build();

        let ice_servers = self.config.stun_servers.iter()
            .map(|s| RTCIceServer {
                urls: vec![s.clone()],
                ..Default::default()
            })
            .chain(self.config.turn_servers.iter().map(|s| {
                let parts: Vec<&str> = s.split('?').collect();
                let mut server = RTCIceServer {
                    urls: vec![parts[0].to_string()],
                    ..Default::default()
                };
                if parts.len() > 1 {
                    let params: Vec<&str> = parts[1].split('&').collect();
                    for param in params {
                        let kv: Vec<&str> = param.split('=').collect();
                        if kv.len() == 2 {
                            match kv[0] {
                                "username" => server.username = kv[1].to_string(),
                                "password" => server.credential = kv[1].to_string(),
                                _ => {}
                            }
                        }
                    }
                }
                server
            }))
            .collect();

        let config = RTCConfiguration {
            ice_servers,
            ..Default::default()
        };

        let peer_connection = Arc::new(api.new_peer_connection(config).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?);

        // Create video track
        let mime_type = match self.config.codec {
            VideoCodec::H264 => webrtc::api::media_engine::MIME_TYPE_H264,
            VideoCodec::VP8 => webrtc::api::media_engine::MIME_TYPE_VP8,
            VideoCodec::VP9 => webrtc::api::media_engine::MIME_TYPE_VP9,
            VideoCodec::AV1 => webrtc::api::media_engine::MIME_TYPE_AV1,
        };
        
        let video_track = Arc::new(TrackLocalStaticRTP::new(
            webrtc::rtp_transceiver::rtp_codec::RTCRtpCodecCapability {
                mime_type: mime_type.to_string(),
                clock_rate: 90000,
                channels: 0,
                sdp_fmtp_line: "".to_string(),
                rtcp_feedback: vec![],
            },
            "video".to_string(),
            "cel-display".to_string(),
        ));

        // Add track to peer connection
        let rtp_sender = peer_connection.add_track(Arc::clone(&video_track) as Arc<dyn TrackLocal + Send + Sync>).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        
        // Read RTCP packets
        tokio::spawn(async move {
            let mut rtcp_buf = vec![0u8; 1500];
            while let Ok((_, _)) = rtp_sender.read(&mut rtcp_buf).await {}
        });

        self.peer_connection = Some(peer_connection);
        self.video_track = Some(video_track);

        Ok(())
    }

    pub async fn create_offer(&self) -> Result<RTCSessionDescription> {
        let pc = self.peer_connection.as_ref().ok_or_else(|| anyhow::anyhow!("Peer connection not initialized"))?;
        let offer = pc.create_offer(None).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        pc.set_local_description(offer.clone()).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        Ok(offer)
    }

    pub async fn set_remote_description(&self, desc: RTCSessionDescription) -> Result<()> {
        let pc = self.peer_connection.as_ref().ok_or_else(|| anyhow::anyhow!("Peer connection not initialized"))?;
        pc.set_remote_description(desc).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        Ok(())
    }

    pub async fn add_ice_candidate(&self, candidate: webrtc::ice_transport::ice_candidate::RTCIceCandidateInit) -> Result<()> {
        let pc = self.peer_connection.as_ref().ok_or_else(|| anyhow::anyhow!("Peer connection not initialized"))?;
        pc.add_ice_candidate(candidate).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        Ok(())
    }

    pub async fn start_streaming(&mut self) -> Result<()> {
        let _video_track = self.video_track.as_ref().ok_or_else(|| anyhow::anyhow!("Video track not initialized"))?;
        let mut _frame_rx = self.frame_rx.take().ok_or_else(|| anyhow::anyhow!("Frame receiver not initialized"))?;

        let pc = self.peer_connection.as_ref().ok_or_else(|| anyhow::anyhow!("Peer connection not initialized"))?;
        
        // Monitor connection state
        let pc_clone = Arc::clone(pc);
        tokio::spawn(async move {
            pc_clone.on_peer_connection_state_change(Box::new(move |state: RTCPeerConnectionState| {
                tracing::info!("Connection state: {:?}", state);
                Box::pin(async move {})
            }));
        });

        // Main streaming loop - stub
        let frame_interval = Duration::from_millis(1000 / self.config.quality.framerate as u64);
        let mut interval_timer = interval(frame_interval);

        loop {
            interval_timer.tick().await;
            // Stub: would send frames here
        }
    }
}

/// WebRTC receiver for receiving input events from phone
pub struct WebRTCReceiver {
    peer_connection: Option<Arc<webrtc::peer_connection::RTCPeerConnection>>,
    data_channel: Option<Arc<webrtc::data_channel::RTCDataChannel>>,
    input_tx: mpsc::UnboundedSender<cel_display_core::types::InputEvent>,
}

impl WebRTCReceiver {
    pub fn new(input_tx: mpsc::UnboundedSender<cel_display_core::types::InputEvent>) -> Self {
        Self {
            peer_connection: None,
            data_channel: None,
            input_tx,
        }
    }

    pub async fn init(&mut self, config: StreamConfig) -> Result<()> {
        let mut media_engine = MediaEngine::default();
        media_engine.register_default_codecs().map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;

        let api = APIBuilder::new()
            .with_media_engine(media_engine)
            .build();

        let ice_servers = config.stun_servers.iter()
            .map(|s| RTCIceServer {
                urls: vec![s.clone()],
                ..Default::default()
            })
            .collect();

        let rtc_config = RTCConfiguration {
            ice_servers,
            ..Default::default()
        };

        let peer_connection = Arc::new(api.new_peer_connection(rtc_config).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?);

        // Create data channel for input events
        let data_channel = peer_connection.create_data_channel("input", None).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        
        let input_tx = self.input_tx.clone();
        data_channel.on_message(Box::new(move |msg| {
            if let Ok(text) = String::from_utf8(msg.data.to_vec()) {
                if let Ok(event) = serde_json::from_str::<cel_display_core::types::InputEvent>(&text) {
                    let _ = input_tx.send(event);
                }
            }
            Box::pin(async {})
        }));

        self.peer_connection = Some(peer_connection);
        self.data_channel = Some(data_channel);

        Ok(())
    }

    pub async fn create_offer(&self) -> Result<RTCSessionDescription> {
        let pc = self.peer_connection.as_ref().ok_or_else(|| anyhow::anyhow!("Peer connection not initialized"))?;
        let offer = pc.create_offer(None).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        pc.set_local_description(offer.clone()).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        Ok(offer)
    }

    pub async fn set_remote_description(&self, desc: RTCSessionDescription) -> Result<()> {
        let pc = self.peer_connection.as_ref().ok_or_else(|| anyhow::anyhow!("Peer connection not initialized"))?;
        pc.set_remote_description(desc).await.map_err(|e| CelDisplayError::WebRTC(e.to_string()))?;
        Ok(())
    }
}
