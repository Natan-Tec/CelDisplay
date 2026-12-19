"""Video renderer using Kivy textures"""

import logging
import threading
from typing import Optional
from collections import deque

import numpy as np
from av import VideoFrame
from kivy.graphics.texture import Texture
from kivy.clock import mainthread

logger = logging.getLogger(__name__)


class VideoRenderer:
    """Renders video frames to Kivy texture"""
    
    def __init__(self, max_buffer_size: int = 3):
        self.max_buffer_size = max_buffer_size
        self._frame_buffer = deque(maxlen=max_buffer_size)
        self._texture: Optional[Texture] = None
        self._lock = threading.Lock()
        self._running = True
        self._frame_count = 0
        self._last_pts = 0
    
    def on_frame(self, frame: VideoFrame):
        """Called when a new video frame arrives"""
        if not self._running:
            return
        
        try:
            # Convert frame to numpy array (RGB)
            if frame.format.name != "rgb24":
                frame = frame.reformat(format="rgb24")
            
            arr = frame.to_ndarray(format="rgb24")
            
            with self._lock:
                self._frame_buffer.append(arr)
                self._frame_count += 1
                self._last_pts = frame.pts
                
        except Exception as e:
            logger.error(f"Frame processing error: {e}")
    
    def get_texture(self) -> Optional[Texture]:
        """Get the latest frame as a Kivy texture"""
        with self._lock:
            if not self._frame_buffer:
                return None
            
            # Get latest frame
            frame = self._frame_buffer[-1]
            
            # Create or update texture
            h, w = frame.shape[:2]
            
            if self._texture is None or self._texture.width != w or self._texture.height != h:
                self._texture = Texture.create(size=(w, h), colorfmt='rgb')
                self._texture.flip_vertical()
            
            # Update texture buffer
            self._texture.blit_buffer(frame.tobytes(), colorfmt='rgb', bufferfmt='ubyte')
            
            return self._texture
    
    def get_stats(self) -> dict:
        """Get renderer statistics"""
        with self._lock:
            return {
                "frame_count": self._frame_count,
                "buffer_size": len(self._frame_buffer),
                "last_pts": self._last_pts,
                "texture_size": (self._texture.width, self._texture.height) if self._texture else None,
            }
    
    def stop(self):
        """Stop the renderer"""
        self._running = False
        with self._lock:
            self._frame_buffer.clear()
            self._texture = None
