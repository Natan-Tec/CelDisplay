"""mDNS service discovery for CelDisplay"""

import asyncio
import logging
import socket
from typing import Callable, Optional, Dict, Any
from zeroconf import ServiceBrowser, ServiceListener, Zeroconf, ServiceInfo

logger = logging.getLogger(__name__)


class DiscoveryListener(ServiceListener):
    """Zeroconf service listener"""
    
    def __init__(
        self,
        on_service_found: Callable[[Dict[str, Any]], None],
        on_service_lost: Callable[[str], None],
    ):
        self.on_service_found = on_service_found
        self.on_service_lost = on_service_lost
    
    def add_service(self, zc: Zeroconf, type_: str, name: str) -> None:
        info = zc.get_service_info(type_, name)
        if info:
            self._process_service(info)
    
    def remove_service(self, zc: Zeroconf, type_: str, name: str) -> None:
        self.on_service_lost(name)
    
    def update_service(self, zc: Zeroconf, type_: str, name: str) -> None:
        info = zc.get_service_info(type_, name)
        if info:
            self._process_service(info)
    
    def _process_service(self, info: ServiceInfo):
        """Process discovered service"""
        # Parse addresses
        addresses = []
        for addr in info.addresses:
            try:
                addresses.append(socket.inet_ntop(socket.AF_INET, addr))
            except ValueError:
                try:
                    addresses.append(socket.inet_ntop(socket.AF_INET6, addr))
                except ValueError:
                    pass
        
        # Parse properties
        properties = {}
        if info.properties:
            for k, v in info.properties.items():
                key = k.decode() if isinstance(k, bytes) else k
                val = v.decode() if isinstance(v, bytes) else v
                properties[key] = val
        
        service_data = {
            "name": info.name,
            "type": info.type,
            "host": info.server.rstrip('.') if info.server else "",
            "port": info.port,
            "addresses": addresses,
            "properties": properties,
            "pairing_code": properties.get("pairing_code"),
        }
        
        self.on_service_found(service_data)


class DiscoveryClient:
    """mDNS discovery client for finding CelDisplay hosts"""
    
    SERVICE_TYPE = "_cel-display._tcp.local."
    
    def __init__(
        self,
        on_service_found: Callable[[Dict[str, Any]], None],
        on_service_lost: Callable[[str], None],
    ):
        self.on_service_found = on_service_found
        self.on_service_lost = on_service_lost
        self.zc: Optional[Zeroconf] = None
        self.browser: Optional[ServiceBrowser] = None
        self._running = False
    
    async def start(self):
        """Start discovery"""
        if self._running:
            return
        
        self._running = True
        self.zc = Zeroconf()
        listener = DiscoveryListener(self.on_service_found, self.on_service_lost)
        self.browser = ServiceBrowser(self.zc, self.SERVICE_TYPE, listener)
        logger.info("Started mDNS discovery for CelDisplay services")
    
    async def stop(self):
        """Stop discovery"""
        if not self._running:
            return
        
        self._running = False
        if self.browser:
            self.browser.cancel()
            self.browser = None
        if self.zc:
            self.zc.close()
            self.zc = None
        logger.info("Stopped mDNS discovery")
    
    def get_services(self) -> list:
        """Get currently discovered services (not implemented with zeroconf async)"""
        return []


async def discover_services(timeout: float = 5.0) -> list:
    """One-shot service discovery"""
    services = []
    
    def on_found(service):
        services.append(service)
    
    def on_lost(name):
        pass
    
    client = DiscoveryClient(on_found, on_lost)
    await client.start()
    
    try:
        await asyncio.sleep(timeout)
    finally:
        await client.stop()
    
    return services
