"""CelDisplay Mobile App - Main entry point"""

import asyncio
import logging
import os
from kivy.app import App
from kivy.clock import Clock
from kivy.logger import Logger
from kivymd.app import MDApp

from cel_display_mobile.ui.screens import ScreenManager
from cel_display_mobile.network.webrtc_client import WebRTCClient
from cel_display_mobile.network.discovery import DiscoveryClient
from cel_display_mobile.video.renderer import VideoRenderer

# Configure logging
logging.basicConfig(level=logging.INFO)
Logger.setLevel(logging.INFO)


class CelDisplayMobileApp(MDApp):
    """Main CelDisplay Mobile Application"""
    
    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.title = "CelDisplay"
        self.webrtc_client: WebRTCClient | None = None
        self.discovery_client: DiscoveryClient | None = None
        self.video_renderer: VideoRenderer | None = None
        self.screen_manager: ScreenManager | None = None
        self._running = False
        self._loop: asyncio.AbstractEventLoop | None = None
    
    def build(self):
        """Build the app UI"""
        self.theme_cls.theme_style = "Dark"
        self.theme_cls.primary_palette = "Blue"
        self.theme_cls.accent_palette = "Teal"
        
        self.screen_manager = ScreenManager()
        return self.screen_manager
    
    def on_start(self):
        """Called when app starts"""
        self._running = True
        self._loop = asyncio.get_event_loop()
        
        # Initialize components
        self.video_renderer = VideoRenderer()
        self.webrtc_client = WebRTCClient(
            on_frame=self.video_renderer.on_frame,
            on_connection_state_change=self.on_connection_state_change,
            on_error=self.on_error,
        )
        self.discovery_client = DiscoveryClient(
            on_service_found=self.on_service_found,
            on_service_lost=self.on_service_lost,
        )
        
        # Start discovery
        asyncio.create_task(self.discovery_client.start())
        
        # Schedule UI updates
        Clock.schedule_interval(self.update_ui, 1/60)
    
    def on_stop(self):
        """Called when app stops"""
        self._running = False
        if self.webrtc_client:
            asyncio.create_task(self.webrtc_client.disconnect())
        if self.discovery_client:
            asyncio.create_task(self.discovery_client.stop())
        if self.video_renderer:
            self.video_renderer.stop()
    
    def update_ui(self, dt):
        """Update UI at 60fps"""
        if self.video_renderer and self.screen_manager:
            texture = self.video_renderer.get_texture()
            if texture:
                self.screen_manager.update_video_texture(texture)
    
    def on_service_found(self, service_info):
        """Called when a CelDisplay service is discovered"""
        Logger.info(f"Found service: {service_info['name']} at {service_info['host']}:{service_info['port']}")
        if self.screen_manager:
            self.screen_manager.add_discovered_service(service_info)
    
    def on_service_lost(self, service_name):
        """Called when a service is lost"""
        Logger.info(f"Lost service: {service_name}")
        if self.screen_manager:
            self.screen_manager.remove_discovered_service(service_name)
    
    def on_connection_state_change(self, state):
        """Called when WebRTC connection state changes"""
        Logger.info(f"Connection state: {state}")
        if self.screen_manager:
            self.screen_manager.set_connection_state(state)
    
    def on_error(self, error):
        """Called when an error occurs"""
        Logger.error(f"Error: {error}")
        if self.screen_manager:
            self.screen_manager.show_error(str(error))
    
    async def connect_to_service(self, service_info):
        """Connect to a discovered service"""
        if self.webrtc_client:
            await self.webrtc_client.connect(
                service_info['host'],
                service_info['port'],
                service_info.get('pairing_code')
            )
    
    async def connect_with_code(self, host: str, port: int, code: str):
        """Connect using pairing code"""
        if self.webrtc_client:
            await self.webrtc_client.connect(host, port, code)
    
    def send_input_event(self, event):
        """Send input event to host"""
        if self.webrtc_client:
            asyncio.create_task(self.webrtc_client.send_input(event))


def main():
    """Entry point"""
    app = CelDisplayMobileApp()
    app.run()


if __name__ == "__main__":
    main()
