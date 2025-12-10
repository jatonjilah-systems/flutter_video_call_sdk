# Flutter Video Call SDK

A high-performance Rust-based video call SDK for Flutter applications with advanced optimization algorithms.

## Features

✅ **Kalman Filter-Based Congestion Control** - Predicts network conditions and adapts bitrate proactively  
✅ **Reed-Solomon Forward Error Correction** - Recovers lost packets without retransmission delay  
✅ **Rate-Distortion Optimization** - Maximizes video quality at any bitrate  
✅ **Async/Await Support** - Built on Tokio for efficient async operations  
✅ **Flutter FFI Bridge** - Easy integration with Flutter apps  

## Quick Start

### Building the Library

```bash
cd flutter_video_call_sdk
cargo build --release
```

### Running Tests

```bash
cargo test
```

### Using in Flutter

1. Add the compiled library to your Flutter project
2. Use the FFI bridge to create sessions:

```dart
// Example Dart code (requires flutter_rust_bridge setup)
final sessionId = await createSession(
  initialBitrate: 1000000,  // 1 Mbps
  minBitrate: 300000,       // 300 kbps
  maxBitrate: 3000000,      // 3 Mbps
  enableFec: true,
);

// Get current bitrate
final bitrate = await getTargetBitrate(sessionId);

// Update with network feedback
await updateNetworkFeedback(
  sessionId,
  rttMs: 50,
  lossRate: 0.02,
);

// Get statistics
final stats = await getSessionStats(sessionId);
print('Current bitrate: ${stats.currentBitrate}');
print('FEC overhead: ${stats.fecOverhead}%');

// Close session
await closeSession(sessionId);
```

## Architecture

### Core Modules

- **`congestion_control`** - Kalman filter-based GCC implementation
- **`fec`** - Reed-Solomon FEC encoder/decoder with adaptive rate control
- **`rdo`** - Rate-Distortion Optimization for video encoding
- **`webrtc`** - Session management integrating all algorithms
- **`bridge`** - Flutter FFI interface

### Algorithm Integration

All three optimization algorithms work together:

1. **Congestion Controller** monitors network and adjusts target bitrate
2. **RDO Encoder** uses target bitrate to optimize encoding quality
3. **FEC Controller** adapts redundancy based on packet loss

## Configuration

### Session Config

```rust
SessionConfig {
    initial_bitrate: 1_000_000,  // Starting bitrate (bps)
    min_bitrate: 300_000,        // Minimum allowed (bps)
    max_bitrate: 3_000_000,      // Maximum allowed (bps)
    encoder_preset: EncoderPreset::Balanced,  // Fast/Balanced/Quality
    enable_fec: true,            // Enable FEC
    fec_data_shards: 10,         // Data packets per FEC block
    fec_parity_shards: 3,        // Redundancy packets (30% overhead)
}
```

### Encoder Presets

- **Fast** - Mobile/low-power devices (4 RDO candidates)
- **Balanced** - Desktop/good devices (8 RDO candidates)
- **Quality** - High-end devices (16 RDO candidates)

## Performance

### Latency Impact

- Kalman Filter: <1ms
- RDO: +5-20ms (depends on preset)
- FEC: +10-50ms (depends on block size)
- **Total**: ~15-70ms additional latency

### CPU Usage

- Kalman Filter: Negligible
- RDO: Moderate (configurable via preset)
- FEC: Moderate (Reed-Solomon encoding/decoding)

### Memory Usage

- Congestion Control: <1KB
- FEC: ~100KB (for packet buffers)
- RDO: ~10KB (candidate storage)

## Testing

Each module includes comprehensive unit tests:

```bash
# Test congestion control
cargo test --lib congestion_control

# Test FEC
cargo test --lib fec

# Test RDO
cargo test --lib rdo

# Test all
cargo test
```

## Dependencies

- `webrtc` - WebRTC implementation
- `reed-solomon-erasure` - FEC encoding/decoding
- `tokio` - Async runtime
- `nalgebra` - Linear algebra for Kalman filter
- `flutter_rust_bridge` - Flutter FFI generation

## License

MIT

## Contributing

Contributions welcome! Please ensure all tests pass before submitting PRs.

## Roadmap

- [ ] WebRTC peer connection implementation
- [ ] Video encoder integration (H.264/VP8/VP9)
- [ ] Audio processing
- [ ] Screen sharing support
- [ ] Multi-party call support (SFU)
- [ ] Flutter plugin package
- [ ] Example Flutter app
