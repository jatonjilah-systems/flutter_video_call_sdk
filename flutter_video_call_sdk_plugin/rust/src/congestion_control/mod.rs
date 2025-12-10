use std::time::{Duration, Instant};

/// Kalman Filter for delay gradient estimation
pub struct KalmanFilter {
    /// State estimate (delay gradient)
    delay_gradient: f64,
    
    /// Error covariance
    estimate_error: f64,
    
    /// Process noise (how much we expect delay to change)
    process_noise: f64,
    
    /// Measurement noise (how noisy are our measurements)
    measurement_noise: f64,
    
    /// Kalman gain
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
        self.delay_gradient * (steps_ahead as f64)
    }
}

impl Default for KalmanFilter {
    fn default() -> Self {
        Self::new()
    }
}

/// Congestion state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CongestionState {
    Increase,   // Network has capacity, increase bitrate
    Hold,       // Stable, maintain current bitrate
    Decrease,   // Congestion detected, reduce bitrate
}

/// Google Congestion Control (GCC) implementation
pub struct CongestionController {
    kalman_filter: KalmanFilter,
    
    /// Current sending rate (bps)
    current_bitrate: u32,
    
    /// Target bitrate limits
    min_bitrate: u32,
    max_bitrate: u32,
    
    /// Delay threshold for congestion detection (ms)
    delay_threshold: f64,
    
    /// Packet tracking
    last_packet_time: Option<Instant>,
    last_arrival_time: Option<Instant>,
    
    /// State
    state: CongestionState,
    
    /// Rate control parameters
    increase_rate: f64,
    decrease_rate: f64,
    
    /// Statistics
    packets_processed: u64,
    total_delay_variation: f64,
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
            packets_processed: 0,
            total_delay_variation: 0.0,
        }
    }
    
    /// Process packet arrival and update bitrate
    pub fn on_packet_arrival(
        &mut self,
        send_time: Instant,
        arrival_time: Instant,
        _packet_size: usize,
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
        
        // Update statistics
        self.packets_processed += 1;
        self.total_delay_variation += delay_variation.abs();
        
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
    
    /// Get current congestion state
    pub fn get_state(&self) -> CongestionState {
        self.state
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
    
    /// Get statistics
    pub fn get_stats(&self) -> CongestionStats {
        CongestionStats {
            current_bitrate: self.current_bitrate,
            state: self.state,
            packets_processed: self.packets_processed,
            avg_delay_variation: if self.packets_processed > 0 {
                self.total_delay_variation / self.packets_processed as f64
            } else {
                0.0
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct CongestionStats {
    pub current_bitrate: u32,
    pub state: CongestionState,
    pub packets_processed: u64,
    pub avg_delay_variation: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    
    #[test]
    fn test_kalman_filter_convergence() {
        let mut filter = KalmanFilter::new();
        
        // Simulate constant delay
        for _ in 0..100 {
            filter.update(5.0);
        }
        
        // Should converge close to 5.0
        assert!((filter.delay_gradient - 5.0).abs() < 0.5);
    }
    
    #[test]
    fn test_congestion_controller_increase() {
        let mut controller = CongestionController::new(500_000, 100_000, 2_000_000);
        
        let start = Instant::now();
        
        // Simulate good network conditions (no delay increase)
        for i in 0..10 {
            let send_time = start + Duration::from_millis(i * 100);
            let arrival_time = send_time + Duration::from_millis(50);
            controller.on_packet_arrival(send_time, arrival_time, 1200);
        }
        
        // Bitrate should increase
        assert!(controller.get_target_bitrate() > 500_000);
    }
    
    #[test]
    fn test_congestion_controller_decrease() {
        let mut controller = CongestionController::new(1_000_000, 100_000, 2_000_000);
        
        let start = Instant::now();
        
        // Simulate congestion (increasing delay)
        for i in 0..10 {
            let send_time = start + Duration::from_millis(i * 100);
            let arrival_time = send_time + Duration::from_millis(50 + i * 10);
            controller.on_packet_arrival(send_time, arrival_time, 1200);
        }
        
        // Bitrate should decrease
        assert!(controller.get_target_bitrate() < 1_000_000);
    }
}
