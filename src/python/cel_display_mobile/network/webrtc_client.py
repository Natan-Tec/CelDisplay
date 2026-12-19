"""WebRTC client for connecting to CelDisplay host"""

import asyncio
import json
import logging
import uuid
from typing import Callable, Optional
from dataclasses import dataclass

import aiohttp
from aiortc import RTCPeerConnection, RTCSessionDescription, RTCIceCandidate, RTCConfiguration, RTCIceServer
from aiortc.contrib.media import MediaBlackhole
from av import VideoFrame

logger = logging.getLogger(__name__)


@dataclass
class ServiceInfo:
    """Discovered service information"""
    name: str
    host: str
    port: int
    pairing_code: Optional[str] = None


class WebRTCClient:
    """WebRTC client for receiving video stream and sending input"""
    
    def __init__(
        self,
        on_frame: Callable[[VideoFrame], None],
        on_connection_state_change: Callable[[str], None],
        on_error: Callable[[Exception], None],
    ):
        self.on_frame = on_frame
        self.on_connection_state_change = on_connection_state_change
        self.on_error = on_error
        
        self.pc: Optional[RTCPeerConnection] = None
        self.data_channel = None
        self.session_id: Optional[str] = None
        self._connected = False
        self._signaling_ws = None
    
    async def connect(self, host: str, port: int, pairing_code: Optional[str] = None):
        """Connect to CelDisplay host"""
        try:
            self.on_connection_state_change("connecting")
            
            # Create peer connection
            config = RTCConfiguration(
                iceServers=[
                    RTCIceServer(urls=["stun:stun.l.google.com:19302"]),
                ]
            )
            self.pc = RTCPeerConnection(configuration=config)
            
            # Set up event handlers
            self.pc.on("connectionstatechange", self._on_connection_state_change)
            self.pc.on("track", self._on_track)
            self.pc.on("datachannel", self._on_datachannel)
            
            # Create data channel for input
            self.data_channel = self.pc.createDataChannel("input")
            self.data_channel.on("open", self._on_datachannel_open)
            self.data_channel.on("close", self._on_datachannel_close)
            
            # Connect to signaling server
            await self._connect_signaling(host, port, pairing_code)
            
        except Exception as e:
            logger.error(f"Connection failed: {e}")
            self.on_error(e)
            self.on_connection_state_change("failed")
    
    async def _connect_signaling(self, host: str, port: int, pairing_code: Optional[str]):
        """Connect to signaling WebSocket"""
        import websockets
        
        ws_url = f"ws://{host}:{port}/ws"
        logger.info(f"Connecting to signaling: {ws_url}")
        
        self._signaling_ws = await websockets.connect(ws_url)
        
        # Send join message
        self.session_id = str(uuid.uuid4())
        join_msg = {
            "type": "join",
            "session_id": self.session_id,
            "display_name": f"Phone-{uuid.uuid4().hex[:8]}",
        }
        if pairing_code:
            join_msg["pairing_code"] = pairing_code
        
        await self._signaling_ws.send(json.dumps(join_msg))
        
        # Handle signaling messages
        asyncio.create_task(self._handle_signaling())
    
    async def _handle_signaling(self):
        """Handle incoming signaling messages"""
        try:
            async for message in self._signaling_ws:
                data = json.loads(message)
                msg_type = data.get("type")
                
                if msg_type == "offer":
                    await self._handle_offer(data)
                elif msg_type == "answer":
                    await self._handle_answer(data)
                elif msg_type == "ice-candidate":
                    await self._handle_ice_candidate(data)
                elif msg_type == "error":
                    logger.error(f"Signaling error: {data.get('message')}")
                    self.on_error(Exception(data.get('message')))
                    
        except Exception as e:
            logger.error(f"Signaling error: {e}")
            self.on_error(e)
    
    async def _handle_offer(self, data: dict):
        """Handle WebRTC offer from host"""
        offer = RTCSessionDescription(sdp=data["sdp"], type=data["type"])
        await self.pc.setRemoteDescription(offer)
        
        # Create answer
        answer = await self.pc.createAnswer()
        await self.pc.setLocalDescription(answer)
        
        # Send answer
        await self._signaling_ws.send(json.dumps({
            "type": "answer",
            "sdp": self.pc.localDescription.sdp,
            "type": self.pc.localDescription.type,
            "session_id": self.session_id,
        }))
    
    async def _handle_answer(self, data: dict):
        """Handle WebRTC answer from host"""
        answer = RTCSessionDescription(sdp=data["sdp"], type=data["type"])
        await self.pc.setRemoteDescription(answer)
    
    async def _handle_ice_candidate(self, data: dict):
        """Handle ICE candidate"""
        candidate = data["candidate"]
        await self.pc.addIceCandidate(RTCIceCandidate(
            sdpMid=candidate["sdpMid"],
            sdpMLineIndex=candidate["sdpMLineIndex"],
            candidate=candidate["candidate"],
        ))
    
    def _on_connection_state_change(self):
        """Handle connection state change"""
        state = self.pc.connectionState
        logger.info(f"Connection state: {state}")
        self.on_connection_state_change(state)
        
        if state == "connected":
            self._connected = True
        elif state in ["failed", "disconnected", "closed"]:
            self._connected = False
    
    def _on_track(self, track):
        """Handle incoming media track"""
        logger.info(f"Received track: {track.kind}")
        
        if track.kind == "video":
            asyncio.create_task(self._consume_video(track))
    
    async def _consume_video(self, track):
        """Consume video frames from track"""
        try:
            while self._connected:
                frame = await track.recv()
                if frame and self.on_frame:
                    # Convert to RGB for rendering
                    rgb_frame = frame.to_ndarray(format="rgb24")
                    video_frame = VideoFrame.from_ndarray(rgb_frame, format="rgb24")
                    video_frame.pts = frame.pts
                    video_frame.time_base = frame.time_base
                    self.on_frame(video_frame)
        except Exception as e:
            logger.error(f"Video consume error: {e}")
    
    def _on_datachannel(self, channel):
        """Handle incoming data channel"""
        logger.info(f"Data channel received: {channel.label}")
        channel.on("message", self._on_datachannel_message)
    
    def _on_datachannel_open(self):
        """Handle data channel open"""
        logger.info("Data channel opened")
    
    def _on_datachannel_close(self):
        """Handle data channel close"""
        logger.info("Data channel closed")
    
    def _on_datachannel_message(self, message):
        """Handle data channel message"""
        # Handle messages from host if needed
        pass
    
    async def send_input(self, event: dict):
        """Send input event to host"""
        if self.data_channel and self.data_channel.readyState == "open":
            try:
                self.data_channel.send(json.dumps(event))
            except Exception as e:
                logger.error(f"Failed to send input: {e}")
    
    async def disconnect(self):
        """Disconnect from host"""
        self._connected = False
        
        if self._signaling_ws:
            await self._signaling_ws.close()
            self._signaling_ws = None
        
        if self.pc:
            await self.pc.close()
            self.pc = None
        
        self.on_connection_state_change("disconnected")
    
    @property
    def is_connected(self) -> bool:
        return self._connected
