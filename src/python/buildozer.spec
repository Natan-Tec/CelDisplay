[app]

# Application name
title = CelDisplay

# Package name
package.name = celdisplay

# Package domain
package.domain = org.celdisplay

# Source code directory
source.dir = .

# Source files to include
source.include_exts = py,png,jpg,kv,atlas,json,toml

# Version
version = 0.1.0

# Requirements
requirements = python3,kivy,kivymd,aiortc,aiohttp,websockets,av,numpy,zeroconf,qrcode,pillow,python-dotenv

# Orientation
orientation = landscape

# OS version
osx.python_version = 3
osx.kivy_version = 2.3.0

# Android specific
android.permissions = INTERNET,ACCESS_NETWORK_STATE,ACCESS_WIFI_STATE,CHANGE_WIFI_MULTICAST_STATE,RECORD_AUDIO,MODIFY_AUDIO_SETTINGS
android.api = 33
android.minapi = 24
android.ndk = 25b
android.gradle_dependencies = 
android.enable_androidx = True
android.gradle_repos = google,mavenCentral

# Permissions for screen capture (if needed)
# android.permissions += FOREGROUND_SERVICE,FOREGROUND_SERVICE_MEDIA_PROJECTION

# Buildozer
log_level = 2
warn_on_root = 1

[buildozer]

# Buildozer version
# buildozer_version = 1.5.0
