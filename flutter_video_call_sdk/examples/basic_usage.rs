// Example: Using the Flutter Video Call SDK
// This demonstrates how to use the SDK in a Rust application

use flutter_video_call_sdk::*;
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize the SDK
    init_sdk()?;
    println!("SDK initialized!");
    
    // Example 1: Create a video call session
    println!("\n=== Example 1: Creating a Session ===");
    let session_id = create_session(
        1_000_000,  // 1 Mbps initial bitrate
        300_000,    // 300 kbps minimum
        3_000_000,  // 3 Mbps maximum
        true,       // Enable FEC
    ).await?;
    
    println!("Created session: {}", session_id);
    
    // Example 2: Get current target bitrate
    println!("\n=== Example 2: Getting Target Bitrate ===");
    let bitrate = get_target_bitrate(session_id.clone()).await?;
    println!("Current target bitrate: {} bps ({} Mbps)", bitrate, bitrate as f32 / 1_000_000.0);
    
    // Example 3: Simulate network feedback
    println!("\n=== Example 3: Simulating Network Feedback ===");
    
    // Good network conditions
    println!("Simulating good network (low RTT, no loss)...");
    update_network_feedback(
        session_id.clone(),
        Some(20),    // 20ms RTT
        Some(0.0),   // 0% packet loss
    ).await?;
    
    let stats = get_session_stats(session_id.clone()).await?;
    println!("After good network feedback:");
    println!("  State: {}", stats.state);
    println!("  Bitrate: {} bps", stats.current_bitrate);
    println!("  FEC Overhead: {:.1}%", stats.fec_overhead);
    
    // Bad network conditions
    println!("\nSimulating bad network (high RTT, packet loss)...");
    update_network_feedback(
        session_id.clone(),
        Some(150),   // 150ms RTT
        Some(0.08),  // 8% packet loss
    ).await?;
    
    let stats = get_session_stats(session_id.clone()).await?;
    println!("After bad network feedback:");
    println!("  State: {}", stats.state);
    println!("  Bitrate: {} bps", stats.current_bitrate);
    println!("  FEC Overhead: {:.1}%", stats.fec_overhead);
    println!("  Loss Rate: {:.1}%", stats.fec_loss_rate * 100.0);
    
    // Example 4: Direct use of algorithms
    println!("\n=== Example 4: Using Algorithms Directly ===");
    
    // Kalman Filter for delay estimation
    println!("\n--- Kalman Filter ---");
    let mut kalman = KalmanFilter::new();
    println!("Simulating delay measurements:");
    for i in 0..5 {
        let delay = 10.0 + (i as f64 * 2.0);  // Increasing delay
        let estimated = kalman.update(delay);
        println!("  Measurement: {:.2}ms, Estimated gradient: {:.2}ms", delay, estimated);
    }
    
    // FEC Encoder/Decoder
    println!("\n--- Forward Error Correction ---");
    let fec_encoder = FECEncoder::new(10, 3)?;  // 10 data, 3 parity (30% overhead)
    println!("FEC Configuration: 10 data shards, 3 parity shards");
    println!("Overhead: {:.1}%", fec_encoder.get_overhead());
    
    // Create test packets
    let packets: Vec<Vec<u8>> = (0..10)
        .map(|i| vec![i as u8; 100])
        .collect();
    
    // Encode with FEC
    let encoded_shards = fec_encoder.encode_packets(packets.clone())?;
    println!("Encoded {} packets into {} shards", packets.len(), encoded_shards.len());
    
    // Simulate packet loss (lose 3 packets)
    let mut received: Vec<Option<Vec<u8>>> = encoded_shards
        .into_iter()
        .enumerate()
        .map(|(i, shard)| {
            if i == 2 || i == 5 || i == 8 {
                None  // Lost packets
            } else {
                Some(shard)
            }
        })
        .collect();
    
    println!("Simulated loss of 3 packets");
    
    // Decode and recover
    let fec_decoder = FECDecoder::new(10, 3)?;
    let recovered = fec_decoder.decode_packets(received)?;
    println!("Successfully recovered all {} original packets!", recovered.len());
    
    // RDO Encoder
    println!("\n--- Rate-Distortion Optimization ---");
    let mut rdo = RDOEncoder::new(1_000_000, EncoderPreset::Balanced);
    println!("RDO Encoder initialized with 1 Mbps target");
    println!("Initial lambda: {:.2}", rdo.get_lambda());
    
    // Simulate bitrate changes
    rdo.update_lambda(1_200_000, 0.5);  // Over budget
    println!("After over-budget scenario, lambda: {:.2}", rdo.get_lambda());
    
    rdo.update_lambda(800_000, 0.5);  // Under budget
    println!("After under-budget scenario, lambda: {:.2}", rdo.get_lambda());
    
    // Example 5: Congestion Control
    println!("\n=== Example 5: Congestion Control ===");
    let mut congestion_controller = CongestionController::new(1_000_000, 300_000, 3_000_000);
    println!("Initial bitrate: {} bps", congestion_controller.get_target_bitrate());
    
    let start = Instant::now();
    
    // Simulate good network (no delay increase)
    println!("\nSimulating good network conditions:");
    for i in 0..5 {
        let send_time = start + Duration::from_millis(i * 100);
        let arrival_time = send_time + Duration::from_millis(50);  // Constant delay
        congestion_controller.on_packet_arrival(send_time, arrival_time, 1200);
        println!("  Packet {}: Bitrate = {} bps", i, congestion_controller.get_target_bitrate());
    }
    
    // Simulate congestion (increasing delay)
    println!("\nSimulating network congestion:");
    for i in 0..5 {
        let send_time = start + Duration::from_millis((i + 5) * 100);
        let arrival_time = send_time + Duration::from_millis(50 + i * 20);  // Increasing delay
        congestion_controller.on_packet_arrival(send_time, arrival_time, 1200);
        println!("  Packet {}: Bitrate = {} bps, State = {:?}", 
                 i, congestion_controller.get_target_bitrate(), congestion_controller.get_state());
    }
    
    let stats = congestion_controller.get_stats();
    println!("\nFinal congestion stats:");
    println!("  Packets processed: {}", stats.packets_processed);
    println!("  Average delay variation: {:.2}ms", stats.avg_delay_variation);
    println!("  Final bitrate: {} bps", stats.current_bitrate);
    
    // Close the session
    println!("\n=== Closing Session ===");
    close_session(session_id).await?;
    println!("Session closed successfully!");
    
    Ok(())
}
