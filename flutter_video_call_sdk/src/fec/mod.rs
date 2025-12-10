use reed_solomon_erasure::galois_8::ReedSolomon;
use std::collections::HashMap;
use anyhow::{Result, anyhow};

/// FEC Encoder using Reed-Solomon codes
pub struct FECEncoder {
    /// Reed-Solomon encoder
    rs: ReedSolomon,
    
    /// Number of data shards
    data_shards: usize,
    
    /// Number of parity shards (redundancy)
    parity_shards: usize,
    
    /// Maximum packet size
    max_packet_size: usize,
    
    /// Current FEC rate
    current_fec_rate: f32,
}

impl FECEncoder {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self> {
        let rs = ReedSolomon::new(data_shards, parity_shards)
            .map_err(|e| anyhow!("Failed to create RS encoder: {:?}", e))?;
        
        Ok(Self {
            rs,
            data_shards,
            parity_shards,
            max_packet_size: 1200,  // MTU consideration
            current_fec_rate: parity_shards as f32 / data_shards as f32,
        })
    }
    
    /// Encode video packets with FEC
    pub fn encode_packets(&self, packets: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
        if packets.is_empty() {
            return Err(anyhow!("No packets to encode"));
        }
        
        if packets.len() != self.data_shards {
            return Err(anyhow!(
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
            .map_err(|e| anyhow!("Encoding failed: {:?}", e))?;
        
        Ok(shards)
    }
    
    /// Get current FEC overhead percentage
    pub fn get_overhead(&self) -> f32 {
        self.current_fec_rate * 100.0
    }
    
    /// Get configuration
    pub fn get_config(&self) -> (usize, usize) {
        (self.data_shards, self.parity_shards)
    }
}

/// FEC Decoder using Reed-Solomon codes
pub struct FECDecoder {
    rs: ReedSolomon,
    data_shards: usize,
    parity_shards: usize,
}

impl FECDecoder {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self> {
        let rs = ReedSolomon::new(data_shards, parity_shards)
            .map_err(|e| anyhow!("Failed to create RS decoder: {:?}", e))?;
        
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
    ) -> Result<Vec<Vec<u8>>> {
        if shards.len() != self.data_shards + self.parity_shards {
            return Err(anyhow!("Invalid number of shards"));
        }
        
        // Check if we have enough shards to decode
        let available = shards.iter().filter(|s| s.is_some()).count();
        if available < self.data_shards {
            return Err(anyhow!(
                "Not enough shards: need {}, have {}",
                self.data_shards, available
            ));
        }
        
        // Reconstruct
        self.rs.reconstruct(&mut shards)
            .map_err(|e| anyhow!("Reconstruction failed: {:?}", e))?;
        
        // Extract data shards
        Ok(shards
            .into_iter()
            .take(self.data_shards)
            .map(|s| s.unwrap())
            .collect())
    }
    
    /// Get configuration
    pub fn get_config(&self) -> (usize, usize) {
        (self.data_shards, self.parity_shards)
    }
}

/// Adaptive FEC controller
pub struct AdaptiveFEC {
    encoder: FECEncoder,
    decoder: FECDecoder,
    
    /// Network statistics
    packet_loss_rate: f32,
    recent_losses: Vec<bool>,
    window_size: usize,
    
    /// FEC configuration
    min_fec_rate: f32,
    max_fec_rate: f32,
    target_recovery_rate: f32,
    
    /// Statistics
    total_packets_sent: u64,
    total_packets_recovered: u64,
}

impl AdaptiveFEC {
    pub fn new(initial_data_shards: usize, initial_parity_shards: usize) -> Result<Self> {
        Ok(Self {
            encoder: FECEncoder::new(initial_data_shards, initial_parity_shards)?,
            decoder: FECDecoder::new(initial_data_shards, initial_parity_shards)?,
            packet_loss_rate: 0.0,
            recent_losses: Vec::with_capacity(100),
            window_size: 100,
            min_fec_rate: 0.1,   // 10% redundancy minimum
            max_fec_rate: 0.5,   // 50% redundancy maximum
            target_recovery_rate: 0.95,  // Recover 95% of losses
            total_packets_sent: 0,
            total_packets_recovered: 0,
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
        
        if received {
            self.total_packets_recovered += 1;
        }
        self.total_packets_sent += 1;
    }
    
    /// Adjust FEC rate based on network conditions
    pub fn adjust_fec_rate(&mut self) -> Result<(usize, usize)> {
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
            self.encoder = FECEncoder::new(data_shards, parity_shards)?;
            self.decoder = FECDecoder::new(data_shards, parity_shards)?;
        }
        
        Ok((data_shards, parity_shards))
    }
    
    /// Get current overhead percentage
    pub fn get_overhead(&self) -> f32 {
        self.encoder.get_overhead()
    }
    
    /// Get current loss rate
    pub fn get_loss_rate(&self) -> f32 {
        self.packet_loss_rate
    }
    
    /// Get encoder reference
    pub fn encoder(&self) -> &FECEncoder {
        &self.encoder
    }
    
    /// Get decoder reference
    pub fn decoder(&self) -> &FECDecoder {
        &self.decoder
    }
    
    /// Get statistics
    pub fn get_stats(&self) -> FECStats {
        FECStats {
            loss_rate: self.packet_loss_rate,
            overhead: self.get_overhead(),
            total_sent: self.total_packets_sent,
            total_recovered: self.total_packets_recovered,
            recovery_rate: if self.total_packets_sent > 0 {
                self.total_packets_recovered as f32 / self.total_packets_sent as f32
            } else {
                0.0
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct FECStats {
    pub loss_rate: f32,
    pub overhead: f32,
    pub total_sent: u64,
    pub total_recovered: u64,
    pub recovery_rate: f32,
}

/// FEC Packet metadata
#[derive(Debug, Clone)]
pub struct FECPacket {
    pub sequence: u32,
    pub shard_index: usize,
    pub total_shards: usize,
    pub data: Vec<u8>,
}

/// Video stream sender with FEC
pub struct VideoStreamSender {
    fec: AdaptiveFEC,
    packet_buffer: Vec<Vec<u8>>,
    sequence_number: u32,
}

impl VideoStreamSender {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self> {
        Ok(Self {
            fec: AdaptiveFEC::new(data_shards, parity_shards)?,
            packet_buffer: Vec::new(),
            sequence_number: 0,
        })
    }
    
    /// Add packet to buffer
    pub fn add_packet(&mut self, packet: Vec<u8>) {
        self.packet_buffer.push(packet);
    }
    
    /// Encode buffered packets with FEC
    pub fn encode_buffered(&mut self) -> Result<Vec<FECPacket>> {
        let (data_shards, _) = self.fec.encoder().get_config();
        
        if self.packet_buffer.len() < data_shards {
            return Ok(Vec::new());  // Not enough packets yet
        }
        
        let data_packets: Vec<Vec<u8>> = self.packet_buffer
            .drain(..data_shards)
            .collect();
        
        // Encode with FEC
        let all_shards = self.fec.encoder().encode_packets(data_packets)?;
        
        // Create FEC packets
        let mut fec_packets = Vec::new();
        for (i, shard) in all_shards.iter().enumerate() {
            let packet = FECPacket {
                sequence: self.sequence_number,
                shard_index: i,
                total_shards: all_shards.len(),
                data: shard.clone(),
            };
            fec_packets.push(packet);
        }
        
        self.sequence_number += 1;
        Ok(fec_packets)
    }
    
    /// Handle receiver feedback
    pub fn on_feedback(&mut self, lost_packets: Vec<u32>) -> Result<()> {
        for _ in lost_packets {
            self.fec.report_packet(false);
        }
        
        self.fec.adjust_fec_rate()?;
        Ok(())
    }
}

/// Video stream receiver with FEC
pub struct VideoStreamReceiver {
    fec: AdaptiveFEC,
    shard_buffer: HashMap<u32, Vec<Option<Vec<u8>>>>,
}

impl VideoStreamReceiver {
    pub fn new(data_shards: usize, parity_shards: usize) -> Result<Self> {
        Ok(Self {
            fec: AdaptiveFEC::new(data_shards, parity_shards)?,
            shard_buffer: HashMap::new(),
        })
    }
    
    /// Process received FEC packet
    pub fn on_packet_received(&mut self, packet: FECPacket) -> Result<Option<Vec<Vec<u8>>>> {
        // Get or create shard buffer for this sequence
        let shards = self.shard_buffer
            .entry(packet.sequence)
            .or_insert_with(|| vec![None; packet.total_shards]);
        
        // Store received shard
        shards[packet.shard_index] = Some(packet.data);
        
        // Check if we can decode
        let received_count = shards.iter().filter(|s| s.is_some()).count();
        let (data_shards, _) = self.fec.decoder().get_config();
        
        if received_count >= data_shards {
            // Attempt decoding
            let recovered_packets = self.fec.decoder().decode_packets(shards.clone())?;
            
            // Clean up buffer
            self.shard_buffer.remove(&packet.sequence);
            
            Ok(Some(recovered_packets))
        } else {
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fec_encoding_decoding() {
        let encoder = FECEncoder::new(10, 5).unwrap();
        let decoder = FECDecoder::new(10, 5).unwrap();
        
        // Create test packets
        let packets: Vec<Vec<u8>> = (0..10)
            .map(|i| vec![i as u8; 100])
            .collect();
        
        // Encode
        let shards = encoder.encode_packets(packets.clone()).unwrap();
        assert_eq!(shards.len(), 15);  // 10 data + 5 parity
        
        // Simulate loss of 5 packets
        let mut received_shards: Vec<Option<Vec<u8>>> = shards
            .into_iter()
            .enumerate()
            .map(|(i, s)| if i < 10 { Some(s) } else { None })
            .collect();
        
        // Decode
        let recovered = decoder.decode_packets(received_shards).unwrap();
        assert_eq!(recovered.len(), 10);
        
        // Verify data
        for (i, packet) in recovered.iter().enumerate() {
            assert_eq!(packet[0], i as u8);
        }
    }
    
    #[test]
    fn test_adaptive_fec() {
        let mut fec = AdaptiveFEC::new(10, 2).unwrap();
        
        // Simulate packet loss
        for _ in 0..10 {
            fec.report_packet(false);
        }
        
        // FEC rate should increase
        let initial_overhead = fec.get_overhead();
        fec.adjust_fec_rate().unwrap();
        let new_overhead = fec.get_overhead();
        
        assert!(new_overhead > initial_overhead);
    }
}
