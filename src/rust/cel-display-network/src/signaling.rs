//! WebRTC signaling server and client - simplified stub

use cel_display_core::types::{SessionInfo, SignalingMessage};
use cel_display_core::error::*;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use uuid::Uuid;
use futures_util::{stream::StreamExt, SinkExt};

/// Signaling server for WebRTC negotiation
pub struct SignalingServer {
    sessions: Arc<RwLock<HashMap<Uuid, SessionInfo>>>,
    peers: Arc<RwLock<HashMap<Uuid, mpsc::UnboundedSender<SignalingMessage>>>>,
    addr: SocketAddr,
}

impl SignalingServer {
    pub fn new(addr: SocketAddr) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            peers: Arc::new(RwLock::new(HashMap::new())),
            addr,
        }
    }

    pub async fn run(&self) -> Result<()> {
        let listener = tokio::net::TcpListener::bind(self.addr).await?;
        tracing::info!("Signaling server listening on {}", self.addr);

        while let Ok((stream, _addr)) = listener.accept().await {
            let sessions = self.sessions.clone();
            let peers = self.peers.clone();
            
            tokio::spawn(async move {
                if let Err(e) = handle_connection(stream, sessions, peers).await {
                    tracing::error!("Connection error: {}", e);
                }
            });
        }
        Ok(())
    }
}

async fn handle_connection(
    stream: tokio::net::TcpStream,
    sessions: Arc<RwLock<HashMap<Uuid, SessionInfo>>>,
    peers: Arc<RwLock<HashMap<Uuid, mpsc::UnboundedSender<SignalingMessage>>>>,
) -> Result<()> {
    let ws_stream = accept_async(stream).await.map_err(|e| CelDisplayError::Network(e.to_string()))?;
    let (mut ws_sender, mut ws_receiver) = ws_stream.split();
    
    let (tx, mut rx) = mpsc::unbounded_channel::<SignalingMessage>();
    let mut session_id: Option<Uuid> = None;

    // Clone for the recv task
    let sessions_recv = sessions.clone();
    let peers_recv = peers.clone();
    let tx_recv = tx.clone();

    // Handle incoming messages
    let recv_task = tokio::spawn(async move {
        while let Some(msg) = ws_receiver.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Ok(signal_msg) = serde_json::from_str::<SignalingMessage>(&text) {
                        match &signal_msg {
                            SignalingMessage::Join { session_id: id, display_name } => {
                                session_id = Some(*id);
                                let session = SessionInfo {
                                    id: *id,
                                    resolution: Default::default(),
                                    orientation: Default::default(),
                                    codec: Default::default(),
                                    quality: Default::default(),
                                    created_at: std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .unwrap()
                                        .as_secs(),
                                };
                                sessions_recv.write().await.insert(*id, session);
                                peers_recv.write().await.insert(*id, tx_recv.clone());
                                tracing::info!("Session joined: {} ({})", id, display_name);
                            }
                            SignalingMessage::Leave { session_id: id } => {
                                sessions_recv.write().await.remove(id);
                                peers_recv.write().await.remove(id);
                                tracing::info!("Session left: {}", id);
                                break;
                            }
                            SignalingMessage::Offer { .. } | SignalingMessage::Answer { .. } | SignalingMessage::IceCandidate { .. } => {
                                if let Some(id) = session_id {
                                    if let Some(peer_tx) = peers_recv.read().await.get(&id) {
                                        let _ = peer_tx.send(signal_msg);
                                    }
                                }
                            }
                            SignalingMessage::Ping => {
                                let _ = tx_recv.send(SignalingMessage::Pong);
                            }
                            _ => {}
                        }
                    }
                }
                Ok(Message::Close(_)) => break,
                Err(e) => {
                    tracing::error!("WebSocket error: {}", e);
                    break;
                }
                _ => {}
            }
        }
    });

    // Handle outgoing messages
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let text = serde_json::to_string(&msg).unwrap();
            if ws_sender.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });

    tokio::select! {
        _ = recv_task => {},
        _ = send_task => {},
    }

    // Cleanup
    if let Some(id) = session_id {
        sessions.write().await.remove(&id);
        peers.write().await.remove(&id);
    }

    Ok(())
}

/// Signaling client for connecting to server
pub struct SignalingClient {
    server_url: String,
    session_id: Option<Uuid>,
    tx: Option<mpsc::UnboundedSender<SignalingMessage>>,
}

impl SignalingClient {
    pub fn new(server_url: String) -> Self {
        Self {
            server_url,
            session_id: None,
            tx: None,
        }
    }

    pub async fn connect(&mut self, display_name: &str) -> Result<mpsc::UnboundedReceiver<SignalingMessage>> {
        let (tx, rx) = mpsc::unbounded_channel();
        
        let url = format!("{}/ws", self.server_url.trim_end_matches('/'));
        let (ws_stream, _) = tokio_tungstenite::connect_async(&url).await.map_err(|e| CelDisplayError::Network(e.to_string()))?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        // Send join message
        let session_id = Uuid::new_v4();
        self.session_id = Some(session_id);
        
        let join_msg = SignalingMessage::Join {
            session_id,
            display_name: display_name.to_string(),
        };
        ws_sender.send(Message::Text(serde_json::to_string(&join_msg)?.into())).await.map_err(|e| CelDisplayError::Network(e.to_string()))?;

        self.tx = Some(tx.clone());

        // Spawn receive task
        let tx_clone = tx.clone();
        tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                match msg {
                    Ok(Message::Text(text)) => {
                        if let Ok(signal_msg) = serde_json::from_str::<SignalingMessage>(&text) {
                            if tx_clone.send(signal_msg).is_err() {
                                break;
                            }
                        }
                    }
                    Ok(Message::Close(_)) => break,
                    Err(e) => {
                        tracing::error!("WebSocket error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }
        });

        Ok(rx)
    }

    pub fn send(&self, msg: SignalingMessage) -> Result<()> {
        if let Some(tx) = &self.tx {
            let _ = tx.send(msg);
        }
        Ok(())
    }

    pub fn session_id(&self) -> Option<Uuid> {
        self.session_id
    }
}
