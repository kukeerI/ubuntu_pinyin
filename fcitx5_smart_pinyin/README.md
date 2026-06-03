# Fcitx5 Smart Pinyin Plugin

Fcitx5 plugin for the Smart Pinyin Input Engine.

## Dependencies

- Fcitx5 development libraries
- Rust (for building the core engine)
- CMake
- C++ compiler (GCC or Clang)

## Building

```bash
# Install dependencies (Ubuntu/Debian)
sudo apt-get install fcitx5-dev libfcitx5config-dev libfcitx5core-dev

# Build the Rust core engine
cd ..
cargo build --release

# Build the Fcitx5 plugin
cd fcitx5_smart_pinyin
mkdir -p build && cd build
cmake .. -DCMAKE_INSTALL_PREFIX=/usr
make -j$(nproc)
```

## Installation

```bash
sudo make install
```

## Configuration

After installation, restart Fcitx5 and add "Smart Pinyin" from the input method list.

## Files

- `src/smart_pinyin.cpp` - Main plugin implementation
- `src/smart_pinyin.h` - Plugin header
- `data/smart_pinyin.conf` - Input method configuration
- `data/smart_pinyin-addon.conf` - Addon configuration
- `CMakeLists.txt` - Build configuration

## License

MIT License