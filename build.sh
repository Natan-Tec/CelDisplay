#!/bin/bash
# Build script for CelDisplay

set -e

echo "Building CelDisplay..."

# Build Rust workspace
echo "Building Rust workspace..."
cargo build --release

# Check if we're building for Android
if [ "$1" == "android" ]; then
    echo "Building Android APK..."
    cd src/python
    buildozer android debug
    cd ../..
fi

echo "Build complete!"
echo ""
echo "Host binary: target/release/cel-display-host"
echo ""
echo "To run the host:"
echo "  ./target/release/cel-display-host"
echo ""
echo "To run the mobile app (development):"
echo "  cd src/python && python -m cel_display_mobile.main"
