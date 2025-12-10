# Video Transmission Roadmap

## Current Status

The Flutter Video Call SDK currently provides **optimization algorithms** for video calls but does not yet include actual video transmission capabilities.

### ✅ What's Implemented

- **Kalman Filter Congestion Control** - Predicts network conditions and adapts bitrate
- **Reed-Solomon FEC** - Calculates packet loss recovery with adaptive redundancy
- **Rate-Distortion Optimization** - Optimizes quality/bitrate trade-off
- **Session Management** - Manages call sessions and network feedback
- **Statistics Tracking** - Real-time metrics for bitrate, FEC, and packet loss

### ❌ What's Missing for Video Transmission

1. **WebRTC Peer Connections**
   - Peer-to-peer connection establishment
   - ICE candidate exchange
   - SDP offer/answer negotiation
   - Connection state management

2. **Camera Access & Video Capture**
   - Camera enumeration and selection
   - Video stream capture
   - Audio stream capture
   - Permission handling
   - Device switching (front/back camera)

3. **Video Encoding/Decoding**
   - H.264 encoder integration
   - VP8/VP9 codec support
   - Hardware acceleration
   - Adaptive quality based on RDO
   - Frame rate control

4. **Signaling Server**
   - WebSocket server for peer discovery
   - Room/channel management
   - Peer presence tracking
   - Connection state synchronization
   - Reconnection handling

5. **Actual Video Streaming**
   - Video packet transmission
   - FEC integration with video streams
   - Congestion control feedback loop
   - Jitter buffer management
   - Synchronization (audio/video)

## Implementation Plan

### Phase 1: Foundation (Week 1)
**Goal:** Set up WebRTC infrastructure

- Add `webrtc` crate to Rust SDK
- Implement basic peer connection
- Create signaling protocol
- Add ICE/STUN/TURN support

**Deliverables:**
- Working peer connection between two clients
- Signaling server for peer discovery
- ICE candidate exchange

### Phase 2: Media Capture (Week 2)
**Goal:** Access camera and microphone

- Integrate `camera` Flutter plugin
- Add `permission_handler` for permissions
- Implement video preview
- Add audio capture

**Deliverables:**
- Camera access on all platforms
- Video preview in Flutter UI
- Audio capture ready

### Phase 3: Video Encoding (Week 3)
**Goal:** Encode and transmit video

- Integrate H.264 encoder (OpenH264)
- Add VP8 support
- Connect RDO algorithm to encoder
- Implement adaptive bitrate

**Deliverables:**
- Working video encoder
- RDO-optimized encoding
- Adaptive quality control

### Phase 4: Streaming (Week 4)
**Goal:** End-to-end video calls

- Connect camera to WebRTC
- Implement video transmission
- Add FEC to video packets
- Integrate congestion control

**Deliverables:**
- Working video calls
- FEC packet recovery
- Adaptive bitrate in action

### Phase 5: Polish (Week 5)
**Goal:** Production-ready features

- Add call controls (mute, camera switch)
- Implement reconnection logic
- Add quality indicators
- Performance optimization

**Deliverables:**
- Production-ready video calls
- Comprehensive testing
- Updated documentation

## Technical Architecture

### Rust SDK Enhancements

```rust
// New modules to add
pub mod webrtc {
    pub mod peer_connection;
    pub mod ice;
    pub mod sdp;
}

pub mod media {
    pub mod video_encoder;
    pub mod audio_encoder;
    pub mod stream_manager;
}

pub mod signaling {
    pub mod websocket;
    pub mod room;
    pub mod peer;
}
```

### Flutter Plugin Enhancements

```dart
// New API methods
class FlutterVideoCallSdk {
  // Camera access
  Future<List<CameraDevice>> getCameras();
  Future<void> startCamera(String deviceId);
  Future<void> stopCamera();
  
  // Call management
  Future<String> createCall(String peerId);
  Future<void> answerCall(String callId);
  Future<void> endCall(String callId);
  
  // Media controls
  Future<void> toggleMute();
  Future<void> switchCamera();
  Future<void> setVideoEnabled(bool enabled);
  
  // Video widgets
  Widget localVideoPreview();
  Widget remoteVideoView(String peerId);
}
```

### Signaling Server

```javascript
// WebSocket signaling server (Node.js)
const WebSocket = require('ws');

class SignalingServer {
  constructor() {
    this.rooms = new Map();
    this.peers = new Map();
  }
  
  handleJoin(peerId, roomId) { }
  handleOffer(peerId, offer) { }
  handleAnswer(peerId, answer) { }
  handleIceCandidate(peerId, candidate) { }
}
```

## Dependencies to Add

### Rust (`Cargo.toml`)
```toml
[dependencies]
webrtc = "0.9"
openh264 = "0.4"
vpx-sys = "0.1"
tokio-tungstenite = "0.21"  # WebSocket
```

### Flutter (`pubspec.yaml`)
```yaml
dependencies:
  camera: ^0.10.0
  permission_handler: ^11.0.0
  webrtc_flutter: ^0.9.0
```

## Estimated Timeline

| Phase | Duration | Complexity |
|-------|----------|------------|
| WebRTC Foundation | 1 week | High |
| Media Capture | 1 week | Medium |
| Video Encoding | 1 week | High |
| Streaming Integration | 1 week | High |
| Polish & Testing | 1 week | Medium |
| **Total** | **5 weeks** | **High** |

## Next Steps

1. **Immediate (This Week)**
   - Set up WebRTC dependencies
   - Create basic peer connection
   - Implement signaling protocol

2. **Short-term (Next 2 Weeks)**
   - Add camera access
   - Integrate video encoder
   - Connect optimization algorithms

3. **Medium-term (Next Month)**
   - Complete end-to-end video calls
   - Add all call controls
   - Comprehensive testing

4. **Long-term (2+ Months)**
   - Multi-party calls (SFU)
   - Screen sharing
   - Recording functionality
   - Advanced features

## Resources Needed

- **Development Time:** 5 weeks full-time
- **Testing Devices:** Android, iOS, Desktop
- **Infrastructure:** Signaling server hosting
- **STUN/TURN Servers:** For NAT traversal

## Success Criteria

✅ Two peers can establish video call  
✅ Camera video is transmitted with audio  
✅ FEC recovers lost packets  
✅ Congestion control adapts bitrate  
✅ RDO optimizes video quality  
✅ Calls work across platforms  
✅ Performance meets targets (<100ms latency)  

## Current Demo Limitations

The current demo app shows:
- ✅ Algorithm metrics and adaptation
- ✅ Network simulation
- ✅ Statistics tracking
- ❌ No actual video transmission
- ❌ No camera access
- ❌ No peer-to-peer calls

**This roadmap will transform the SDK from optimization-only to a complete video calling solution.**
