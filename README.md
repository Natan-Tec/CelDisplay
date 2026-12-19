# CelDisplay

Turn your Android phone into an external display for Linux. Like Super Display, but for Linux.

## Architecture

```
┌─────────────────┐     WebRTC      ┌─────────────────┐
│  Linux Host     │ ◄─────────────► │  Android Phone  │
│  (Rust)         │   Video + Input │  (Python/Kivy)  │
└─────────────────┘                 └─────────────────┘
       ▲                                     ▲
       │                                     │
  ┌────┴────┐                          ┌────┴────┐
  │ Capture │                          │ Render  │
  │ Encode  │                          │ Decode  │
  │ Input   │                          │ Touch   │
  └─────────┘                          └─────────┘
```

## Components

### Rust (Linux Host)
- **cel-display-core** - Core types, config, error handling
- **cel-display-video** - Screen capture (X11/DRM/PipeWire) + FFmpeg encoding
- **cel-display-network** - WebRTC signaling, streaming, mDNS discovery
- **cel-display-host** - Main host binary

### Python (Android App)
- **cel_display_mobile** - KivyMD app with WebRTC client
- Video rendering via Kivy textures
- mDNS discovery for auto-pairing
- Touch/mouse/keyboard input forwarding

## Features

- 🖥️ **Multiple capture backends**: X11, DRM/KMS, PipeWire (Wayland)
- ⚡ **Hardware acceleration**: NVENC, VAAPI, QSV
- 📱 **Low latency**: WebRTC with H.264, tuned for zerolatency
- 🔍 **Auto-discovery**: mDNS/Bonjour for zero-config pairing
- 🔐 **Secure pairing**: 6-digit codes for easy connection
- 🎮 **Input forwarding**: Touch, mouse, keyboard, scroll

## Requirements

### Linux Host
- Rust 1.75+
- FFmpeg with hardware encoding support
- X11 or Wayland with PipeWire
- `video` group membership for DRM access

### Android App
- Python 3.10+
- Kivy 2.3+
- Buildozer for APK building

## Building

### Linux Host
```bash
cd CelDisplay
cargo build --release
./target/release/cel-display-host
```

### Android App
```bash
cd CelDisplay/src/python
pip install -e .
# For development:
python -m cel_display_mobile.main
# For Android:
buildozer android debug
```

## Configuration

Config file at `~/.config/cel-display/config.toml` or `/etc/cel-display/config.toml`:

```toml
[network]
signaling_addr = "0.0.0.0:8080"
stun_servers = ["stun:stun.l.google.com:19302"]
turn_servers = []
mdns_enabled = true

[video]
codec = "h264"
bitrate_kbps = 8000
framerate = 60
keyframe_interval_sec = 2
hw_accel = "auto"  # auto, nvenc, vaapi, qsv, none

[display]
resolution = "1920x1080"
orientation = "landscape"
dpi_scale = 1.0
display_name = "CelDisplay"

[general]
log_level = "info"
daemon = false
```

Command line options override config file:
```bash
cel-display-host --resolution 2560x1440 --bitrate 15000 --hw-accel nvenc
```

## Usage

1. **Start the host** on Linux:
   ```bash
   cel-display-host
   ```
   Note the pairing code displayed (e.g., `123456`)

2. **Open the app** on your Android phone

3. **Connect** - either:
   - Tap the discovered service in the list
   - Enter the pairing code manually
   - Scan the QR code (future)

4. **Use your phone** as a second monitor!

## Input Modes

- **Touch mode** (default): Touch = mouse click, drag = drag
- **Mouse mode**: Touchpad-like relative mouse movement
- **Keyboard**: On-screen or physical keyboard input

## Roadmap

- [ ] DRM/KMS capture implementation
- [ ] PipeWire capture for Wayland
- [ ] Audio forwarding
- [ ] Multi-monitor support
- [ ] QR code pairing
- [ ] File transfer channel
- [ ] Clipboard sync
- [ ] iOS app (Swift)

## License

MIT
