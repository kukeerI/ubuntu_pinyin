#!/bin/bash

set -e

echo "Building Smart Pinyin Engine (Rust core)..."
cd ..
cargo build --release

echo "Building Fcitx5 plugin..."
cd fcitx5_smart_pinyin
mkdir -p build
cd build

cmake .. \
    -DCMAKE_INSTALL_PREFIX=/usr \
    -DCMAKE_BUILD_TYPE=Release

make -j$(nproc)

echo "Build completed successfully!"
echo "To install, run: sudo make install"