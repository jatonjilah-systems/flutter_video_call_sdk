# Video Call Optimization Algorithms - Implementation Guide

This document provides detailed implementation guidance for three critical algorithms that will significantly improve video quality, reduce lag, and handle packet loss in the Flutter video call SDK.

---

## 1. Rate-Distortion Optimization (RDO)

### Purpose
Achieves the best possible video quality at low bitrates by optimally balancing visual quality (distortion) against data size (rate).

### Core Algorithm

**Lagrangian Cost Function:**
```
J = D + λ × R
```

Where:
- **D (Distortion)**: Difference between original and compressed video (typically MSE/PSNR)
- **R (Rate)**: Number of bits required to encode
- **λ (Lambda)**: Lagrange multiplier that weights rate vs distortion trade-off

### Implementation Strategy for Rust

```rust
// Core RDO structure
pub struct RDOEncoder {
    lambda: f64,
    current_qp: u32,  // Quantization Parameter
    target_bitrate: u32,
    encoder_preset: EncoderPreset,
}

pub struct EncodingCandidate {
    mode: PredictionMode,
    motion_vector: Option<MotionVector>,
    partition_size: BlockSize,
    quantization: u32,
    estimated_bits: u32,
    distortion: f64,
}

impl RDOEncoder {
    /// Evaluate multiple encoding options and select optimal one
    pub fn select_best_encoding(&self, block: &VideoBlock) -> EncodingCandidate {
        let mut best_candidate = None;
        let mut min_cost = f64::MAX;
        
        // Generate candidate encoding options
        for candidate in self.generate_candidates(block) {
            // Calculate Lagrangian cost
            let cost = candidate.distortion + self.lambda * (candidate.estimated_bits as f64);
            
            if cost < min_cost {
                min_cost = cost;
                best_candidate = Some(candidate);
            }
        }
        
        best_candidate.unwrap()
    }
    
    /// Generate encoding candidates for a block
    fn generate_candidates(&self, block: &VideoBlock) -> Vec<EncodingCandidate> {
        let mut candidates = Vec::new();
        
        // Try different prediction modes
        for mode in &[PredictionMode::Intra, PredictionMode::Inter] {
            // Try different block partitions
            for partition in &[BlockSize::B16x16, BlockSize::B8x8, BlockSize::B4x4] {
                // Try different quantization levels
                for qp in self.get_qp_range() {
                    let candidate = self.evaluate_candidate(block, mode, partition, qp);
                    candidates.push(candidate);
                }
            }
        }
        
        candidates
    }
    
    /// Calculate distortion using MSE or SSIM
    fn calculate_distortion(&self, original: &Block, reconstructed: &Block) -> f64 {
        // Mean Squared Error
        let mut mse = 0.0;
        for (orig_pixel, recon_pixel) in original.pixels.iter().zip(&reconstructed.pixels) {
            let diff = (*orig_pixel as f64) - (*recon_pixel as f64);
            mse += diff * diff;
        }
        mse / (original.pixels.len() as f64)
    }
    
    /// Estimate bits required for encoding
    fn estimate_rate(&self, candidate: &EncodingCandidate) -> u32 {
        // This would involve entropy coding estimation
        // For H.264/H.265, this means CABAC/CAVLC bit estimation
        let mut bits = 0u32;
        
        // Motion vector bits
        if let Some(mv) = &candidate.motion_vector {
            bits += self.estimate_mv_bits(mv);
        }
        
        // Transform coefficient bits
        bits += self.estimate_residual_bits(candidate);
        
        // Mode decision bits
        bits += self.estimate_mode_bits(candidate);
        
        bits
    }
    
    /// Dynamically adjust lambda based on target bitrate and current buffer
    pub fn update_lambda(&mut self, current_bitrate: u32, buffer_fullness: f32) {
        // Lambda adjustment for bitrate control
        let bitrate_ratio = current_bitrate as f64 / self.target_bitrate as f64;
        
        // Increase lambda if over budget (prefer lower bitrate)
        // Decrease lambda if under budget (prefer higher quality)
        self.lambda *= bitrate_ratio.powf(0.5);
        
        // Clamp lambda to reasonable range
        self.lambda = self.lambda.clamp(0.1, 100.0);
    }
}

#[derive(Clone, Copy)]
pub enum PredictionMode {
    Intra,   // Predict from same frame
    Inter,   // Predict from previous frames
}

#[derive(Clone, Copy)]
pub enum BlockSize {
    B16x16,
    B8x8,
    B4x4,
}
```

### Optimization Techniques for Real-Time

1. **Fast Mode Decision**: Limit candidate modes based on content analysis
2. **Early Termination**: Skip remaining candidates if cost is already good enough
3. **Hierarchical Search**: Start with larger blocks, refine only promising areas
4. **Perceptual Weighting**: Allocate more bits to faces/important regions

```rust
impl RDOEncoder {
    /// Fast RDO for real-time encoding
    pub fn fast_select_encoding(&self, block: &VideoBlock, scene_complexity: f32) -> EncodingCandidate {
        // Reduce candidates based on scene complexity
        let max_candidates = if scene_complexity > 0.7 {
            4  // High complexity: fewer candidates
        } else {
            8  // Low complexity: more thorough search
        };
        
        let candidates = self.generate_fast_candidates(block, max_candidates);
        
        // Early termination threshold
        let acceptable_cost = self.calculate_acceptable_cost(block);
        
        for candidate in candidates {
            let cost = candidate.distortion + self.lambda * (candidate.estimated_bits as f64);
            if cost < acceptable_cost {
                return candidate;  // Good enough, stop searching
            }
        }
        
        // Fallback to simplest encoding
        self.get_default_candidate(block)
    }
}
```

### Integration with Video Encoder

```rust
// Using with existing codec libraries
pub struct VideoEncoder {
    rdo: RDOEncoder,
    codec: Box<dyn VideoCodec>,  // H.264, VP8, VP9, AV1
}

impl VideoEncoder {
    pub fn encode_frame(&mut self, frame: &VideoFrame) -> EncodedFrame {
        // Divide frame into blocks
        for block in frame.blocks() {
            let encoding_decision = self.rdo.select_best_encoding(&block);
            self.codec.encode_block(&block, &encoding_decision);
        }
        
        // Update lambda for next frame based on actual bitrate
        let actual_bitrate = self.codec.get_current_bitrate();
        self.rdo.update_lambda(actual_bitrate, self.codec.buffer_fullness());
        
        self.codec.finalize_frame()
    }
}
```

---

## 2. Kalman Filter-Based Congestion Control

### Purpose
Reduces lag and stabilizes video calls by predicting network conditions and proactively adjusting bitrate before congestion occurs.

### Core Algorithm

The Kalman Filter estimates the one-way delay variation (queuing delay gradient) to detect congestion early.

**State Estimation:**
```
x̂(k) = x̂(k-1) + K(k) × [z(k) - x̂(k-1)]
```

Where:
- **x̂(k)**: Estimated delay gradient at time k
- **z(k)**: Measured delay variation
- **K(k)**: Kalman gain (how much to trust new measurements)

### Implementation in Rust

```rust
use std::time::{Duration, Instant};

/// Kalman Filter for delay gradient estimation
pub struct KalmanFilter {
    // State estimate
    delay_gradient: f64,
    
    // Error covariance
    estimate_error: f64,
    
    // Process noise (how much we expect delay to change)
    process_noise: f64,
    
    // Measurement noise (how noisy are our measurements)
    measurement_noise: f64,
    
    // Kalman gain
    kalman_gain: f64,
}

impl KalmanFilter {
    pub fn new() -> Self {
        Self {
            delay_gradient: 0.0,
            estimate_error: 1.0,
            process_noise: 0.001,
            measurement_noise: 0.1,
            kalman_gain: 0.0,
        }
    }
    
    /// Update filter with new delay measurement
    pub fn update(&mut self, measured_delay: f64) -> f64 {
        // Prediction step
        let predicted_gradient = self.delay_gradient;
        let predicted_error = self.estimate_error + self.process_noise;
        
        // Update Kalman gain
        self.kalman_gain = predicted_error / (predicted_error + self.measurement_noise);
        
        // Update estimate with measurement
        self.delay_gradient = predicted_gradient + 
            self.kalman_gain * (measured_delay - predicted_gradient);
        
        // Update error covariance
        self.estimate_error = (1.0 - self.kalman_gain) * predicted_error;
        
        self.delay_gradient
    }
    
    /// Predict future delay gradient
    pub fn predict(&self, steps_ahead: usize) -> f64 {
        // Simple linear prediction
        self.delay_gradient * (steps_ahead as f64)
    }
}

/// Google Congestion Control (GCC) implementation
pub struct CongestionController {
    kalman_filter: KalmanFilter,
    
    // Current sending rate
    current_bitrate: u32,
    
    // Target bitrate limits
    min_bitrate: u32,
    max_bitrate: u32,
    
    // Delay threshold for congestion detection
    delay_threshold: f64,
    
    // Packet tracking
    last_packet_time: Option<Instant>,
    last_arrival_time: Option<Instant>,
    
    // State
    state: CongestionState,
    
    // Rate control parameters
    increase_rate: f64,  // Multiplicative increase
    decrease_rate: f64,  // Multiplicative decrease
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CongestionState {
    Increase,   // Network has capacity, increase bitrate
    Hold,       // Stable, maintain current bitrate
    Decrease,   // Congestion detected, reduce bitrate
}

impl CongestionController {
    pub fn new(initial_bitrate: u32, min: u32, max: u32) -> Self {
        Self {
            kalman_filter: KalmanFilter::new(),
            current_bitrate: initial_bitrate,
            min_bitrate: min,
            max_bitrate: max,
            delay_threshold: 10.0,  // 10ms threshold
            last_packet_time: None,
            last_arrival_time: None,
            state: CongestionState::Hold,
            increase_rate: 1.05,  // 5% increase
            decrease_rate: 0.85,  // 15% decrease
        }
    }
    
    /// Process packet arrival and update bitrate
    pub fn on_packet_arrival(
        &mut self,
        send_time: Instant,
        arrival_time: Instant,
        packet_size: usize,
    ) -> u32 {
        // Calculate inter-arrival time
        let arrival_delta = if let Some(last_arrival) = self.last_arrival_time {
            arrival_time.duration_since(last_arrival).as_secs_f64()
        } else {
            0.0
        };
        
        // Calculate inter-departure time
        let departure_delta = if let Some(last_send) = self.last_packet_time {
            send_time.duration_since(last_send).as_secs_f64()
        } else {
            0.0
        };
        
        // Calculate delay variation (queuing delay gradient)
        let delay_variation = if arrival_delta > 0.0 && departure_delta > 0.0 {
            (arrival_delta - departure_delta) * 1000.0  // Convert to ms
        } else {
            0.0
        };
        
        // Update Kalman filter
        let estimated_gradient = self.kalman_filter.update(delay_variation);
        
        // Detect congestion state
        self.update_state(estimated_gradient);
        
        // Adjust bitrate based on state
        self.adjust_bitrate();
        
        // Update tracking
        self.last_packet_time = Some(send_time);
        self.last_arrival_time = Some(arrival_time);
        
        self.current_bitrate
    }
    
    /// Update congestion state based on delay gradient
    fn update_state(&mut self, delay_gradient: f64) {
        // Adaptive threshold based on current state
        let threshold = match self.state {
            CongestionState::Increase => self.delay_threshold * 0.8,
            CongestionState::Hold => self.delay_threshold,
            CongestionState::Decrease => self.delay_threshold * 1.2,
        };
        
        self.state = if delay_gradient > threshold {
            CongestionState::Decrease
        } else if delay_gradient < -threshold * 0.5 {
            CongestionState::Increase
        } else {
            CongestionState::Hold
        };
    }
    
    /// Adjust bitrate based on congestion state
    fn adjust_bitrate(&mut self) {
        match self.state {
            CongestionState::Increase => {
                // Additive increase for gradual probing
                let increase = (self.current_bitrate as f64 * 0.05) as u32;
                self.current_bitrate = (self.current_bitrate + increase)
                    .min(self.max_bitrate);
            }
            CongestionState::Decrease => {
                // Multiplicative decrease for fast response
                self.current_bitrate = ((self.current_bitrate as f64 * self.decrease_rate) as u32)
                    .max(self.min_bitrate);
            }
            CongestionState::Hold => {
                // Maintain current bitrate
            }
        }
    }
    
    /// Get current target bitrate
    pub fn get_target_bitrate(&self) -> u32 {
        self.current_bitrate
    }
    
    /// Handle packet loss feedback
    pub fn on_packet_loss(&mut self, loss_rate: f32) {
        if loss_rate > 0.05 {  // More than 5% loss
            // Aggressive reduction
            self.current_bitrate = ((self.current_bitrate as f64 * 0.7) as u32)
                .max(self.min_bitrate);
            self.state = CongestionState::Decrease;
        }
    }
    
    /// Handle RTT feedback
    pub fn on_rtt_update(&mut self, rtt: Duration) {
        // Adjust thresholds based on RTT
        let rtt_ms = rtt.as_millis() as f64;
        self.delay_threshold = (rtt_ms * 0.1).max(5.0);  // 10% of RTT, min 5ms
    }
}
```

### Integration with WebRTC

```rust
pub struct VideoCallSession {
    congestion_controller: CongestionController,
    encoder: VideoEncoder,
    packet_sender: PacketSender,
}

impl VideoCallSession {
    /// Send video packet and track timing
    pub fn send_video_packet(&mut self, packet: VideoPacket) {
        let send_time = Instant::now();
        
        // Attach timing info to packet
        let mut packet_with_timing = packet;
        packet_with_timing.send_timestamp = send_time;
        
        self.packet_sender.send(packet_with_timing);
    }
    
    /// Receive feedback from remote peer
    pub fn on_receiver_report(&mut self, report: ReceiverReport) {
        for packet_feedback in report.packets {
            self.congestion_controller.on_packet_arrival(
                packet_feedback.send_time,
                packet_feedback.arrival_time,
                packet_feedback.size,
            );
        }
        
        // Update encoder bitrate
        let target_bitrate = self.congestion_controller.get_target_bitrate();
        self.encoder.set_target_bitrate(target_bitrate);
        
        // Update RDO lambda based on new bitrate
        self.encoder.rdo.update_lambda(target_bitrate, 0.5);
    }
}
```

---

## 3. Forward Error Correction (FEC)

### Purpose
Recovers lost packets without retransmission delay by sending redundant data, critical for real-time video where retransmission is too slow.

### Reed-Solomon vs LDPC

| Feature | Reed-Solomon | LDPC |
|---------|-------------|------|
| **Complexity** | Moderate | High |
| **Error Correction** | Excellent for burst errors | Excellent for random errors |
| **Latency** | Lower (smaller blocks) | Higher (larger blocks) |
| **Best For** | Mobile networks, WiFi | High-quality streaming |
| **Implementation** | Easier | More complex |

**Recommendation for Flutter Video Call**: Start with **Reed-Solomon** for lower latency and easier implementation.

### Reed-Solomon Implementation

```rust
use reed_solomon_erasure::galois_8::ReedSolomon;

pub struct FECEncoder {
    // Reed-Solomon encoder
    rs: ReedSolomon,
    
    // Number of data shards
    data_shards: usize,
    
    // Number of parity shards (redundancy)
    parity_shards: usize,
    
    // Maximum packet size
    max_packet_size: usize,
    
    // Adaptive FEC rate
    current_fec_rate: f32,
}

impl FECEncoder {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self, String> {
        let rs = ReedSolomon::new(data_shards, parity_shards)
            .map_err(|e| format!("Failed to create RS encoder: {:?}", e))?;
        
        Ok(Self {
            rs,
            data_shards,
            parity_shards,
            max_packet_size: 1200,  // MTU consideration
            current_fec_rate: parity_shards as f32 / data_shards as f32,
        })
    }
    
    /// Encode video packets with FEC
    pub fn encode_packets(&self, packets: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
        if packets.len() != self.data_shards {
            return Err(format!(
                "Expected {} packets, got {}",
                self.data_shards,
                packets.len()
            ));
        }
        
        // Pad packets to same size
        let max_size = packets.iter().map(|p| p.len()).max().unwrap_or(0);
        let mut shards: Vec<Vec<u8>> = packets
            .into_iter()
            .map(|mut p| {
                p.resize(max_size, 0);
                p
            })
            .collect();
        
        // Add empty parity shards
        for _ in 0..self.parity_shards {
            shards.push(vec![0u8; max_size]);
        }
        
        // Encode
        self.rs.encode(&mut shards)
            .map_err(|e| format!("Encoding failed: {:?}", e))?;
        
        Ok(shards)
    }
}

pub struct FECDecoder {
    rs: ReedSolomon,
    data_shards: usize,
    parity_shards: usize,
}

impl FECDecoder {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self, String> {
        let rs = ReedSolomon::new(data_shards, parity_shards)
            .map_err(|e| format!("Failed to create RS decoder: {:?}", e))?;
        
        Ok(Self {
            rs,
            data_shards,
            parity_shards,
        })
    }
    
    /// Decode packets, recovering from losses
    pub fn decode_packets(
        &self,
        mut shards: Vec<Option<Vec<u8>>>,
    ) -> Result<Vec<Vec<u8>>, String> {
        if shards.len() != self.data_shards + self.parity_shards {
            return Err("Invalid number of shards".to_string());
        }
        
        // Check if we have enough shards to decode
        let available = shards.iter().filter(|s| s.is_some()).count();
        if available < self.data_shards {
            return Err(format!(
                "Not enough shards: need {}, have {}",
                self.data_shards, available
            ));
        }
        
        // Reconstruct
        self.rs.reconstruct(&mut shards)
            .map_err(|e| format!("Reconstruction failed: {:?}", e))?;
        
        // Extract data shards
        Ok(shards
            .into_iter()
            .take(self.data_shards)
            .map(|s| s.unwrap())
            .collect())
    }
}

/// Adaptive FEC controller
pub struct AdaptiveFEC {
    encoder: FECEncoder,
    decoder: FECDecoder,
    
    // Network statistics
    packet_loss_rate: f32,
    recent_losses: Vec<bool>,
    window_size: usize,
    
    // FEC configuration
    min_fec_rate: f32,
    max_fec_rate: f32,
    target_recovery_rate: f32,
}

impl AdaptiveFEC {
    pub fn new(initial_data_shards: usize, initial_parity_shards: usize) -> Result<Self, String> {
        Ok(Self {
            encoder: FECEncoder::new(initial_data_shards, initial_parity_shards)?,
            decoder: FECDecoder::new(initial_data_shards, initial_parity_shards)?,
            packet_loss_rate: 0.0,
            recent_losses: Vec::with_capacity(100),
            window_size: 100,
            min_fec_rate: 0.1,   // 10% redundancy minimum
            max_fec_rate: 0.5,   // 50% redundancy maximum
            target_recovery_rate: 0.95,  // Recover 95% of losses
        })
    }
    
    /// Update loss statistics
    pub fn report_packet(&mut self, received: bool) {
        self.recent_losses.push(!received);
        
        if self.recent_losses.len() > self.window_size {
            self.recent_losses.remove(0);
        }
        
        // Calculate loss rate
        let losses = self.recent_losses.iter().filter(|&&lost| lost).count();
        self.packet_loss_rate = losses as f32 / self.recent_losses.len() as f32;
    }
    
    /// Adjust FEC rate based on network conditions
    pub fn adjust_fec_rate(&mut self) -> (usize, usize) {
        // Calculate required FEC rate to achieve target recovery
        let required_fec_rate = if self.packet_loss_rate > 0.0 {
            (self.packet_loss_rate / self.target_recovery_rate)
                .clamp(self.min_fec_rate, self.max_fec_rate)
        } else {
            self.min_fec_rate
        };
        
        // Convert to shard counts
        let data_shards = 10;  // Fixed for simplicity
        let parity_shards = (data_shards as f32 * required_fec_rate).ceil() as usize;
        
        // Recreate encoder/decoder if configuration changed
        if parity_shards != self.encoder.parity_shards {
            self.encoder = FECEncoder::new(data_shards, parity_shards)
                .expect("Failed to create encoder");
            self.decoder = FECDecoder::new(data_shards, parity_shards)
                .expect("Failed to create decoder");
        }
        
        (data_shards, parity_shards)
    }
    
    /// Get current overhead percentage
    pub fn get_overhead(&self) -> f32 {
        self.encoder.current_fec_rate * 100.0
    }
}
```

### Integration with Video Streaming

```rust
pub struct VideoStreamSender {
    fec: AdaptiveFEC,
    packet_buffer: Vec<Vec<u8>>,
    sequence_number: u32,
}

impl VideoStreamSender {
    pub fn send_frame(&mut self, frame_data: Vec<u8>) {
        // Split frame into packets
        let packets = self.packetize_frame(frame_data);
        
        // Add to buffer
        self.packet_buffer.extend(packets);
        
        // When we have enough packets, apply FEC
        if self.packet_buffer.len() >= self.fec.encoder.data_shards {
            let data_packets: Vec<Vec<u8>> = self.packet_buffer
                .drain(..self.fec.encoder.data_shards)
                .collect();
            
            // Encode with FEC
            match self.fec.encoder.encode_packets(data_packets.clone()) {
                Ok(all_shards) => {
                    // Send all shards (data + parity)
                    for (i, shard) in all_shards.iter().enumerate() {
                        let packet = FECPacket {
                            sequence: self.sequence_number,
                            shard_index: i,
                            total_shards: all_shards.len(),
                            data: shard.clone(),
                        };
                        self.send_packet(packet);
                        self.sequence_number += 1;
                    }
                }
                Err(e) => {
                    eprintln!("FEC encoding failed: {}", e);
                    // Fallback: send without FEC
                    for packet in data_packets {
                        self.send_raw_packet(packet);
                    }
                }
            }
        }
    }
    
    /// Handle receiver feedback
    pub fn on_feedback(&mut self, lost_packets: Vec<u32>) {
        // Update FEC statistics
        for seq in lost_packets {
            self.fec.report_packet(false);
        }
        
        // Adjust FEC rate
        let (data, parity) = self.fec.adjust_fec_rate();
        println!("FEC adjusted: {}/{} ({}% overhead)", 
                 data, parity, self.fec.get_overhead());
    }
}

pub struct VideoStreamReceiver {
    fec: AdaptiveFEC,
    shard_buffer: HashMap<u32, Vec<Option<Vec<u8>>>>,
}

impl VideoStreamReceiver {
    pub fn on_packet_received(&mut self, packet: FECPacket) {
        // Get or create shard buffer for this sequence
        let shards = self.shard_buffer
            .entry(packet.sequence)
            .or_insert_with(|| vec![None; packet.total_shards]);
        
        // Store received shard
        shards[packet.shard_index] = Some(packet.data);
        
        // Check if we can decode
        let received_count = shards.iter().filter(|s| s.is_some()).count();
        
        if received_count >= self.fec.decoder.data_shards {
            // Attempt decoding
            match self.fec.decoder.decode_packets(shards.clone()) {
                Ok(recovered_packets) => {
                    // Successfully recovered all data packets
                    for packet in recovered_packets {
                        self.process_video_packet(packet);
                    }
                    
                    // Clean up buffer
                    self.shard_buffer.remove(&packet.sequence);
                }
                Err(e) => {
                    eprintln!("FEC decoding failed: {}", e);
                }
            }
        }
    }
}

#[derive(Clone)]
struct FECPacket {
    sequence: u32,
    shard_index: usize,
    total_shards: usize,
    data: Vec<u8>,
}
```

---

## Combined System Architecture

### How All Three Work Together

```rust
pub struct OptimizedVideoCallEngine {
    // RDO for encoding quality
    rdo_encoder: RDOEncoder,
    
    // Kalman filter for congestion control
    congestion_controller: CongestionController,
    
    // FEC for packet loss recovery
    fec_controller: AdaptiveFEC,
    
    // Video encoder
    encoder: VideoEncoder,
    
    // Network sender
    sender: VideoStreamSender,
}

impl OptimizedVideoCallEngine {
    /// Main encoding and sending loop
    pub fn process_frame(&mut self, frame: VideoFrame) {
        // 1. Get target bitrate from congestion controller
        let target_bitrate = self.congestion_controller.get_target_bitrate();
        
        // 2. Update RDO lambda based on target bitrate
        self.rdo_encoder.update_lambda(target_bitrate, 0.5);
        
        // 3. Encode frame with RDO
        let encoded_frame = self.encoder.encode_frame(&frame);
        
        // 4. Apply FEC based on current network conditions
        self.sender.send_frame(encoded_frame.data);
        
        // 5. Adjust FEC rate based on recent losses
        self.fec_controller.adjust_fec_rate();
    }
    
    /// Handle network feedback
    pub fn on_network_feedback(&mut self, feedback: NetworkFeedback) {
        // Update congestion controller
        self.congestion_controller.on_receiver_report(feedback.receiver_report);
        
        // Update FEC controller
        for seq in feedback.lost_packets {
            self.fec_controller.report_packet(false);
        }
        
        // Update RTT
        if let Some(rtt) = feedback.rtt {
            self.congestion_controller.on_rtt_update(rtt);
        }
    }
}
```

---

## Performance Considerations

### CPU Usage Optimization

1. **RDO**: Use fast presets for mobile, full RDO for desktop
2. **Kalman Filter**: Very lightweight, negligible CPU impact
3. **FEC**: Reed-Solomon is CPU-intensive; use SIMD optimizations

```rust
// Feature flags for different platforms
#[cfg(target_os = "android")]
const RDO_PRESET: RDOPreset = RDOPreset::Fast;

#[cfg(target_os = "ios")]
const RDO_PRESET: RDOPreset = RDOPreset::Fast;

#[cfg(not(target_os = "android"))]
#[cfg(not(target_os = "ios"))]
const RDO_PRESET: RDOPreset = RDOPreset::Balanced;
```

### Memory Usage

- **RDO**: Minimal (just candidate storage)
- **Kalman**: Negligible (few float values)
- **FEC**: Moderate (needs packet buffers)

### Latency Impact

- **RDO**: +5-20ms encoding time
- **Kalman**: <1ms processing
- **FEC**: +10-50ms (depends on block size)

**Total added latency**: ~15-70ms (acceptable for video calls)

---

## Recommended Rust Crates

```toml
[dependencies]
# Video encoding
openh264 = "0.4"           # H.264 codec
vpx-sys = "0.1"            # VP8/VP9 codec

# FEC
reed-solomon-erasure = "6.0"  # Reed-Solomon implementation

# Math/Linear Algebra
nalgebra = "0.32"          # For Kalman filter matrices

# Async runtime
tokio = { version = "1.35", features = ["full"] }

# FFI for Flutter
flutter_rust_bridge = "2.0"

# Serialization
serde = { version = "1.0", features = ["derive"] }
bincode = "1.3"
```

---

## Testing Strategy

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_rdo_cost_calculation() {
        let rdo = RDOEncoder::new(1000000, 30);
        // Test that higher quality = higher cost at same bitrate
    }
    
    #[test]
    fn test_kalman_filter_convergence() {
        let mut filter = KalmanFilter::new();
        // Test that filter converges to true value
    }
    
    #[test]
    fn test_fec_recovery() {
        let encoder = FECEncoder::new(10, 5).unwrap();
        let decoder = FECDecoder::new(10, 5).unwrap();
        
        // Test recovery with up to 5 lost packets
    }
}
```

---

## Next Steps for Implementation

1. **Phase 1**: Implement Kalman-based congestion control (easiest, biggest impact)
2. **Phase 2**: Add adaptive FEC with Reed-Solomon
3. **Phase 3**: Integrate RDO into encoder (most complex)

Each phase can be deployed independently and will provide immediate benefits!
