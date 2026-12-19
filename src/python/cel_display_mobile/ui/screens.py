"""UI screens for CelDisplay Mobile"""

from kivy.lang import Builder
from kivy.uix.screenmanager import ScreenManager, Screen
from kivy.uix.boxlayout import BoxLayout
from kivy.uix.image import Image
from kivy.uix.label import Label
from kivy.uix.button import Button
from kivy.uix.textinput import TextInput
from kivy.uix.scrollview import ScrollView
from kivy.uix.gridlayout import GridLayout
from kivy.metrics import dp
from kivy.clock import Clock
from kivy.graphics.texture import Texture
from kivymd.uix.screen import MDScreen
from kivymd.uix.card import MDCard
from kivymd.uix.button import MDRaisedButton, MDIconButton
from kivymd.uix.label import MDLabel
from kivymd.uix.toolbar import MDTopAppBar
from kivymd.uix.dialog import MDDialog
from kivymd.uix.boxlayout import MDBoxLayout
from kivymd.uix.list import OneLineAvatarIconListItem, IconLeftWidget
from kivymd.toast import toast

KV = '''
<ConnectionScreen>:
    orientation: 'vertical'
    MDTopAppBar:
        title: "CelDisplay"
        elevation: 4
    ScrollView:
        MDBoxLayout:
            id: services_container
            orientation: 'vertical'
            adaptive_height: True
            padding: dp(16)
            spacing: dp(16)
    MDBoxLayout:
        size_hint_y: None
        height: dp(60)
        padding: dp(16)
        spacing: dp(16)
        MDRaisedButton:
            text: "Manual Connect"
            on_release: root.show_manual_connect()
        MDRaisedButton:
            text: "Scan QR Code"
            on_release: root.scan_qr_code()

<DisplayScreen>:
    orientation: 'vertical'
    MDTopAppBar:
        title: "CelDisplay - Connected"
        elevation: 4
        left_action_items: [["arrow-left", lambda x: root.disconnect()]]
    Image:
        id: video_display
        allow_stretch: True
        keep_ratio: True
    MDBoxLayout:
        size_hint_y: None
        height: dp(60)
        padding: dp(16)
        spacing: dp(16)
        MDIconButton:
            icon: "mouse"
            on_release: root.toggle_mouse_mode()
        MDIconButton:
            icon: "keyboard"
            on_release: root.show_keyboard()
        MDIconButton:
            icon: "fullscreen"
            on_release: root.toggle_fullscreen()
        MDIconButton:
            icon: "cog"
            on_release: root.show_settings()

<ManualConnectDialog>:
    orientation: 'vertical'
    spacing: dp(16)
    padding: dp(16)
    size_hint_y: None
    height: dp(200)
    MDTextField:
        id: host_input
        hint_text: "Host IP or hostname"
        helper_text: "e.g., 192.168.1.100"
    MDTextField:
        id: port_input
        hint_text: "Port"
        text: "8080"
        input_filter: "int"
    MDTextField:
        id: code_input
        hint_text: "Pairing Code (optional)"
        helper_text: "6-digit code from host"

<ServiceCard>:
    orientation: 'horizontal'
    size_hint_y: None
    height: dp(80)
    padding: dp(16)
    spacing: dp(16)
    MDBoxLayout:
        orientation: 'vertical'
        MDLabel:
            id: name_label
            text: "Service Name"
            font_style: "H6"
        MDLabel:
            id: address_label
            text: "192.168.1.100:8080"
            font_style: "Caption"
            theme_text_color: "Secondary"
    MDRaisedButton:
        text: "Connect"
        on_release: root.connect()
'''

Builder.load_string(KV)


class ServiceCard(MDCard):
    """Card for displaying discovered service"""
    
    def __init__(self, service_info: dict, on_connect_callback, **kwargs):
        super().__init__(**kwargs)
        self.service_info = service_info
        self.on_connect_callback = on_connect_callback
        
        self.ids.name_label.text = service_info.get('name', 'Unknown')
        host = service_info.get('host', '')
        port = service_info.get('port', 8080)
        self.ids.address_label.text = f"{host}:{port}"
    
    def connect(self):
        if self.on_connect_callback:
            self.on_connect_callback(self.service_info)


class ConnectionScreen(MDScreen):
    """Screen for discovering and connecting to hosts"""
    
    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.services = {}
    
    def add_discovered_service(self, service_info: dict):
        """Add a discovered service to the list"""
        name = service_info.get('name', '')
        if name not in self.services:
            card = ServiceCard(
                service_info,
                on_connect_callback=self.connect_to_service
            )
            self.services[name] = card
            self.ids.services_container.add_widget(card)
    
    def remove_discovered_service(self, service_name: str):
        """Remove a service from the list"""
        if service_name in self.services:
            self.ids.services_container.remove_widget(self.services[service_name])
            del self.services[service_name]
    
    def connect_to_service(self, service_info: dict):
        """Connect to a service"""
        app = self.manager.app if hasattr(self.manager, 'app') else None
        if app and hasattr(app, 'connect_to_service'):
            import asyncio
            asyncio.create_task(app.connect_to_service(service_info))
    
    def show_manual_connect(self):
        """Show manual connection dialog"""
        from kivymd.uix.dialog import MDDialog
        from kivymd.uix.button import MDFlatButton
        
        content = ManualConnectDialog()
        self.dialog = MDDialog(
            title="Manual Connection",
            type="custom",
            content_cls=content,
            buttons=[
                MDFlatButton(text="Cancel", on_release=lambda x: self.dialog.dismiss()),
                MDFlatButton(text="Connect", on_release=lambda x: self._do_manual_connect(content)),
            ],
        )
        self.dialog.open()
    
    def _do_manual_connect(self, content):
        host = content.ids.host_input.text.strip()
        port = int(content.ids.port_input.text.strip() or "8080")
        code = content.ids.code_input.text.strip() or None
        
        if not host:
            toast("Please enter host address")
            return
        
        app = self.manager.app if hasattr(self.manager, 'app') else None
        if app and hasattr(app, 'connect_with_code'):
            import asyncio
            asyncio.create_task(app.connect_with_code(host, port, code))
        
        self.dialog.dismiss()
    
    def scan_qr_code(self):
        """Scan QR code for pairing"""
        toast("QR code scanning not implemented yet")


class DisplayScreen(MDScreen):
    """Screen for displaying the remote desktop"""
    
    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.mouse_mode = False
        self.fullscreen = False
    
    def update_video_texture(self, texture: Texture):
        """Update the video display with new texture"""
        self.ids.video_display.texture = texture
    
    def set_connection_state(self, state: str):
        """Update connection state"""
        if state == "connected":
            self.manager.current = "display"
        elif state in ["disconnected", "failed"]:
            self.manager.current = "connection"
            toast(f"Connection {state}")
    
    def disconnect(self):
        """Disconnect from host"""
        app = self.manager.app if hasattr(self.manager, 'app') else None
        if app and hasattr(app, 'webrtc_client') and app.webrtc_client:
            import asyncio
            asyncio.create_task(app.webrtc_client.disconnect())
        self.manager.current = "connection"
    
    def toggle_mouse_mode(self):
        """Toggle mouse mode"""
        self.mouse_mode = not self.mouse_mode
        toast(f"Mouse mode: {'On' if self.mouse_mode else 'Off'}")
    
    def show_keyboard(self):
        """Show on-screen keyboard"""
        toast("Keyboard not implemented yet")
    
    def toggle_fullscreen(self):
        """Toggle fullscreen"""
        self.fullscreen = not self.fullscreen
        toast(f"Fullscreen: {'On' if self.fullscreen else 'Off'}")
    
    def show_settings(self):
        """Show settings"""
        toast("Settings not implemented yet")
    
    def on_touch_down(self, touch):
        """Handle touch events"""
        if self.mouse_mode:
            # Send mouse event
            app = self.manager.app if hasattr(self.manager, 'app') else None
            if app:
                event = {
                    "type": "mouse",
                    "x": int(touch.x),
                    "y": int(touch.y),
                    "button": "left",
                    "action": "press",
                }
                app.send_input_event(event)
        return super().on_touch_down(touch)
    
    def on_touch_move(self, touch):
        """Handle touch move"""
        if self.mouse_mode:
            app = self.manager.app if hasattr(self.manager, 'app') else None
            if app:
                event = {
                    "type": "mouse",
                    "x": int(touch.x),
                    "y": int(touch.y),
                    "button": "left",
                    "action": "move",
                }
                app.send_input_event(event)
        return super().on_touch_move(touch)
    
    def on_touch_up(self, touch):
        """Handle touch up"""
        if self.mouse_mode:
            app = self.manager.app if hasattr(self.manager, 'app') else None
            if app:
                event = {
                    "type": "mouse",
                    "x": int(touch.x),
                    "y": int(touch.y),
                    "button": "left",
                    "action": "release",
                }
                app.send_input_event(event)
        return super().on_touch_up(touch)


class ManualConnectDialog(MDBoxLayout):
    """Dialog for manual connection"""
    pass


class ScreenManager(ScreenManager):
    """Custom screen manager with app reference"""
    
    def __init__(self, **kwargs):
        super().__init__(**kwargs)
        self.app = None
        
        # Add screens
        self.connection_screen = ConnectionScreen(name="connection")
        self.display_screen = DisplayScreen(name="display")
        
        self.add_widget(self.connection_screen)
        self.add_widget(self.display_screen)
        
        self.current = "connection"
