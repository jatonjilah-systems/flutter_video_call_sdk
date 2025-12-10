/// Rate-Distortion Optimization for video encoding
use std::cmp::Ordering;

/// RDO Encoder configuration
pub struct RDOEncoder {
    /// Lambda parameter for rate-distortion trade-off
    lambda: f64,
    
    /// Current quantization parameter
    current_qp: u32,
    
    /// Target bitrate (bps)
    target_bitrate: u32,
    
    /// Encoder preset
    preset: EncoderPreset,
}

#[derive(Debug, Clone, Copy)]
pub enum EncoderPreset {
    Fast,       // Mobile/low-power
    Balanced,   // Desktop
    Quality,    // High-quality encoding
}

impl RDOEncoder {
    pub fn new(target_bitrate: u32, preset: EncoderPreset) -> Self {
        let lambda = Self::calculate_initial_lambda(target_bitrate);
        
        Self {
            lambda,
            current_qp: 26,  // Default QP
            target_bitrate,
            preset,
        }
    }
    
    /// Calculate initial lambda from bitrate
    fn calculate_initial_lambda(bitrate: u32) -> f64 {
        // Empirical formula: lambda ≈ 0.85 * 2^((QP-12)/3)
        // For now, use simple mapping
        let qp = if bitrate > 2_000_000 {
            22.0  // High bitrate
        } else if bitrate > 1_000_000 {
            26.0  // Medium bitrate
        } else {
            30.0  // Low bitrate
        };
        
        0.85 * 2_f64.powf((qp - 12.0) / 3.0)
    }
    
    /// Evaluate encoding candidate
    pub fn evaluate_candidate(&self, candidate: &EncodingCandidate) -> f64 {
        // Lagrangian cost: J = D + λ * R
        candidate.distortion + self.lambda * (candidate.estimated_bits as f64)
    }
    
    /// Select best encoding option from candidates
    pub fn select_best_encoding(&self, candidates: &[EncodingCandidate]) -> Option<EncodingCandidate> {
        candidates
            .iter()
            .min_by(|a, b| {
                let cost_a = self.evaluate_candidate(a);
                let cost_b = self.evaluate_candidate(b);
                cost_a.partial_cmp(&cost_b).unwrap_or(Ordering::Equal)
            })
            .cloned()
    }
    
    /// Update lambda based on actual bitrate
    pub fn update_lambda(&mut self, actual_bitrate: u32, buffer_fullness: f32) {
        let bitrate_ratio = actual_bitrate as f64 / self.target_bitrate as f64;
        
        // Adjust lambda based on bitrate deviation
        if bitrate_ratio > 1.1 {
            // Over budget, increase lambda (prefer lower bitrate)
            self.lambda *= 1.1;
        } else if bitrate_ratio < 0.9 {
            // Under budget, decrease lambda (prefer higher quality)
            self.lambda *= 0.9;
        }
        
        // Adjust based on buffer fullness
        if buffer_fullness > 0.8 {
            self.lambda *= 1.05;  // Buffer filling up, reduce bitrate
        } else if buffer_fullness < 0.2 {
            self.lambda *= 0.95;  // Buffer low, can increase bitrate
        }
        
        // Clamp lambda to reasonable range
        self.lambda = self.lambda.clamp(0.1, 100.0);
    }
    
    /// Get current lambda
    pub fn get_lambda(&self) -> f64 {
        self.lambda
    }
    
    /// Set target bitrate
    pub fn set_target_bitrate(&mut self, bitrate: u32) {
        self.target_bitrate = bitrate;
        self.lambda = Self::calculate_initial_lambda(bitrate);
    }
}

/// Encoding candidate for RDO evaluation
#[derive(Debug, Clone)]
pub struct EncodingCandidate {
    pub mode: PredictionMode,
    pub partition_size: BlockSize,
    pub quantization: u32,
    pub estimated_bits: u32,
    pub distortion: f64,
}

impl EncodingCandidate {
    pub fn new(
        mode: PredictionMode,
        partition_size: BlockSize,
        quantization: u32,
    ) -> Self {
        Self {
            mode,
            partition_size,
            quantization,
            estimated_bits: 0,
            distortion: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredictionMode {
    Intra,   // Predict from same frame
    Inter,   // Predict from previous frames
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockSize {
    B16x16,
    B8x8,
    B4x4,
}

/// Video block for encoding
#[derive(Debug, Clone)]
pub struct VideoBlock {
    pub pixels: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

impl VideoBlock {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            pixels: vec![0; width * height],
            width,
            height,
        }
    }
    
    /// Calculate MSE (Mean Squared Error) distortion
    pub fn calculate_mse(&self, reconstructed: &VideoBlock) -> f64 {
        if self.pixels.len() != reconstructed.pixels.len() {
            return f64::MAX;
        }
        
        let mut mse = 0.0;
        for (orig, recon) in self.pixels.iter().zip(&reconstructed.pixels) {
            let diff = (*orig as f64) - (*recon as f64);
            mse += diff * diff;
        }
        
        mse / self.pixels.len() as f64
    }
    
    /// Calculate PSNR (Peak Signal-to-Noise Ratio)
    pub fn calculate_psnr(&self, reconstructed: &VideoBlock) -> f64 {
        let mse = self.calculate_mse(reconstructed);
        if mse == 0.0 {
            return f64::INFINITY;
        }
        
        let max_pixel_value = 255.0;
        20.0 * (max_pixel_value / mse.sqrt()).log10()
    }
}

/// Fast RDO helper for real-time encoding
pub struct FastRDO {
    encoder: RDOEncoder,
    max_candidates: usize,
}

impl FastRDO {
    pub fn new(target_bitrate: u32, preset: EncoderPreset) -> Self {
        let max_candidates = match preset {
            EncoderPreset::Fast => 4,
            EncoderPreset::Balanced => 8,
            EncoderPreset::Quality => 16,
        };
        
        Self {
            encoder: RDOEncoder::new(target_bitrate, preset),
            max_candidates,
        }
    }
    
    /// Generate limited candidates for fast encoding
    pub fn generate_fast_candidates(&self, _block: &VideoBlock) -> Vec<EncodingCandidate> {
        let mut candidates = Vec::new();
        
        // Try both prediction modes
        for mode in &[PredictionMode::Intra, PredictionMode::Inter] {
            // Try different block sizes
            for size in &[BlockSize::B16x16, BlockSize::B8x8] {
                // Try limited QP values
                for qp in &[22, 26, 30] {
                    candidates.push(EncodingCandidate::new(*mode, *size, *qp));
                    
                    if candidates.len() >= self.max_candidates {
                        return candidates;
                    }
                }
            }
        }
        
        candidates
    }
    
    /// Select best encoding with early termination
    pub fn fast_select(&self, block: &VideoBlock, candidates: &[EncodingCandidate]) -> Option<EncodingCandidate> {
        let acceptable_cost = self.calculate_acceptable_cost(block);
        
        for candidate in candidates {
            let cost = self.encoder.evaluate_candidate(candidate);
            if cost < acceptable_cost {
                return Some(candidate.clone());
            }
        }
        
        // Fallback to best candidate
        self.encoder.select_best_encoding(candidates)
    }
    
    fn calculate_acceptable_cost(&self, _block: &VideoBlock) -> f64 {
        // Simple heuristic: acceptable cost based on lambda
        self.encoder.get_lambda() * 1000.0
    }
    
    /// Get encoder reference
    pub fn encoder_mut(&mut self) -> &mut RDOEncoder {
        &mut self.encoder
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_rdo_cost_calculation() {
        let rdo = RDOEncoder::new(1_000_000, EncoderPreset::Balanced);
        
        let candidate1 = EncodingCandidate {
            mode: PredictionMode::Intra,
            partition_size: BlockSize::B16x16,
            quantization: 26,
            estimated_bits: 1000,
            distortion: 50.0,
        };
        
        let candidate2 = EncodingCandidate {
            mode: PredictionMode::Inter,
            partition_size: BlockSize::B8x8,
            quantization: 22,
            estimated_bits: 1500,
            distortion: 30.0,
        };
        
        let cost1 = rdo.evaluate_candidate(&candidate1);
        let cost2 = rdo.evaluate_candidate(&candidate2);
        
        // Lower distortion candidate should have lower cost despite higher bits
        assert!(cost2 < cost1);
    }
    
    #[test]
    fn test_mse_calculation() {
        let mut block1 = VideoBlock::new(8, 8);
        let mut block2 = VideoBlock::new(8, 8);
        
        // Fill with test data
        for i in 0..64 {
            block1.pixels[i] = 100;
            block2.pixels[i] = 110;
        }
        
        let mse = block1.calculate_mse(&block2);
        assert_eq!(mse, 100.0);  // (110-100)^2 = 100
    }
    
    #[test]
    fn test_lambda_update() {
        let mut rdo = RDOEncoder::new(1_000_000, EncoderPreset::Balanced);
        let initial_lambda = rdo.get_lambda();
        
        // Simulate over-budget scenario
        rdo.update_lambda(1_200_000, 0.5);
        assert!(rdo.get_lambda() > initial_lambda);
        
        // Simulate under-budget scenario
        rdo.update_lambda(800_000, 0.5);
        assert!(rdo.get_lambda() < initial_lambda);
    }
}
