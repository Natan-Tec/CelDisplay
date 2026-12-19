//! mDNS service discovery for automatic pairing - simplified stub

use cel_display_core::error::*;
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;

/// Discovered CelDisplay service
#[derive(Debug, Clone)]
pub struct DiscoveredService {
    pub id: Uuid,
    pub name: String,
    pub hostname: String,
    pub addresses: Vec<IpAddr>,
    pub port: u16,
    pub properties: HashMap<String, String>,
}

/// Service discovery for finding CelDisplay instances
pub struct ServiceDiscovery {
    daemon: Option<ServiceDaemon>,
    services: Arc<RwLock<HashMap<String, DiscoveredService>>>,
    event_tx: Option<mpsc::UnboundedSender<ServiceEvent>>,
}

impl ServiceDiscovery {
    pub fn new() -> Result<Self> {
        let daemon = ServiceDaemon::new().map_err(|e| CelDisplayError::Network(e.to_string()))?;
        Ok(Self {
            daemon: Some(daemon),
            services: Arc::new(RwLock::new(HashMap::new())),
            event_tx: None,
        })
    }

    /// Start browsing for CelDisplay services
    pub async fn start_browse(&mut self, _service_type: &str) -> Result<mpsc::UnboundedReceiver<ServiceEvent>> {
        let (tx, rx) = mpsc::unbounded_channel();
        self.event_tx = Some(tx.clone());

        let _daemon = self.daemon.as_ref().unwrap();
        let _services = self.services.clone();
        
        // mdns-sd 0.11 doesn't use async - simplified stub
        let _receiver = _daemon.browse("_cel-display._tcp.local.").map_err(|e| CelDisplayError::Network(e.to_string()))?;
        
        // For now, return empty receiver - real implementation needs async handling
        tokio::spawn(async move {
            // Would handle events here
        });

        Ok(rx)
    }

    /// Register this machine as a CelDisplay service
    pub async fn register_service(
        &self,
        name: &str,
        port: u16,
        properties: HashMap<String, String>,
    ) -> Result<()> {
        let daemon = self.daemon.as_ref().unwrap();
        
        // ServiceInfo::new accepts HashMap<String, String> directly via IntoTxtProperties
        let service = ServiceInfo::new(
            "_cel-display._tcp.local.",
            name,
            name,
            "local.",
            port,
            properties,
        ).map_err(|e| CelDisplayError::Network(e.to_string()))?;

        daemon.register(service).map_err(|e| CelDisplayError::Network(e.to_string()))?;
        tracing::info!("Registered mDNS service: {} on port {}", name, port);
        Ok(())
    }

    /// Unregister service
    pub async fn unregister_service(&self, name: &str) -> Result<()> {
        let daemon = self.daemon.as_ref().unwrap();
        daemon.unregister(name).map_err(|e| CelDisplayError::Network(e.to_string()))?;
        Ok(())
    }

    /// Get all discovered services
    pub async fn get_services(&self) -> Vec<DiscoveredService> {
        self.services.read().await.values().cloned().collect()
    }

    /// Shutdown discovery
    pub async fn shutdown(&mut self) {
        if let Some(daemon) = self.daemon.take() {
            daemon.shutdown();
        }
    }
}

/// Pairing code generator/validator for easy phone pairing
pub struct PairingManager {
    codes: Arc<RwLock<HashMap<String, (String, u64)>>>,
}

impl PairingManager {
    pub fn new() -> Self {
        Self {
            codes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Generate a 6-digit pairing code
    pub async fn generate_code(&self, device_name: &str) -> String {
        use rand::Rng;
        let code: u32 = rand::thread_rng().gen_range(100000..999999);
        let code_str = format!("{:06}", code);
        
        let mut codes = self.codes.write().await;
        codes.insert(code_str.clone(), (device_name.to_string(), 
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() + 300)); // 5 minute expiry
        
        code_str
    }

    /// Validate a pairing code
    pub async fn validate_code(&self, code: &str) -> Option<String> {
        let mut codes = self.codes.write().await;
        if let Some((device_name, expiry)) = codes.remove(code) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            if now < expiry {
                return Some(device_name);
            }
        }
        None
    }

    /// Clean expired codes
    pub async fn cleanup(&self) {
        let mut codes = self.codes.write().await;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        codes.retain(|_, (_, expiry)| *expiry > now);
    }
}
