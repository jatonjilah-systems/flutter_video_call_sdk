use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::congestion_control::CongestionController;
use crate::fec::AdaptiveFEC;
use crate::rdo::{RDOEncoder, EncoderPreset};

/// Video call session configuration
#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub initial_bitrate: u32,
    pub min_bitrate: u32,
    pub max_bitrate: u32,
    pub encoder_preset: EncoderPreset,
    pub enable_fec: bool,
    pub fec_data_shards: usize,
    pub fec_parity_shards: usize,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            initial_bitrate: 1_000_000,  // 1 Mbps
            min_bitrate: 300_000,        // 300 kbps
            max_bitrate: 3_000_000,      // 3 Mbps
            encoder_preset: EncoderPreset::Balanced,
            enable_fec: true,
            fec_data_shards: 10,
            fec_parity_shards: 3,
        }
    }
}

/// Main video call session
pub struct VideoCallSession {
    config: SessionConfig,
    
    /// Congestion control
    congestion_controller: Arc<Mutex<CongestionController>>,
    
    /// Forward Error Correction
    fec: Option<Arc<Mutex<AdaptiveFEC>>>,
    
    /// Rate-Distortion Optimization
    rdo_encoder: Arc<Mutex<RDOEncoder>>,
    
    /// Session state
    state: SessionState,
    
    /// Session ID
    session_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Connecting,
    Connected,
    Disconnected,
}

impl VideoCallSession {
    pub fn new(config: SessionConfig) -> Result<Self> {
        let congestion_controller = Arc::new(Mutex::new(
            CongestionController::new(
                config.initial_bitrate,
                config.min_bitrate,
                config.max_bitrate,
            )
        ));
        
        let fec = if config.enable_fec {
            Some(Arc::new(Mutex::new(
                AdaptiveFEC::new(config.fec_data_shards, config.fec_parity_shards)?
            )))
        } else {
            None
        };
        
        let rdo_encoder = Arc::new(Mutex::new(
            RDOEncoder::new(config.initial_bitrate, config.encoder_preset)
        ));
        
        Ok(Self {
            config,
            congestion_controller,
            fec,
            rdo_encoder,
            state: SessionState::Idle,
            session_id: uuid::Uuid::new_v4().to_string(),
        })
    }
    
    /// Get session ID
    pub fn get_session_id(&self) -> &str {
        &self.session_id
    }
    
    /// Get current state
    pub fn get_state(&self) -> SessionState {
        self.state
    }
    
    /// Set session state
    pub fn set_state(&mut self, state: SessionState) {
        self.state = state;
    }
    
    /// Get current target bitrate
    pub async fn get_target_bitrate(&self) -> u32 {
        self.congestion_controller.lock().await.get_target_bitrate()
    }
    
    /// Get congestion controller
    pub fn congestion_controller(&self) -> Arc<Mutex<CongestionController>> {
        Arc::clone(&self.congestion_controller)
    }
    
    /// Get FEC controller
    pub fn fec_controller(&self) -> Option<Arc<Mutex<AdaptiveFEC>>> {
        self.fec.as_ref().map(Arc::clone)
    }
    
    /// Get RDO encoder
    pub fn rdo_encoder(&self) -> Arc<Mutex<RDOEncoder>> {
        Arc::clone(&self.rdo_encoder)
    }
    
    /// Update all controllers based on network feedback
    pub async fn update_from_feedback(&mut self, feedback: NetworkFeedback) -> Result<()> {
        // Update congestion controller
        if let Some(rtt) = feedback.rtt {
            self.congestion_controller.lock().await.on_rtt_update(rtt);
        }
        
        if let Some(loss_rate) = feedback.loss_rate {
            self.congestion_controller.lock().await.on_packet_loss(loss_rate);
        }
        
        // Update FEC
        if let Some(fec) = &self.fec {
            if let Some(loss_rate) = feedback.loss_rate {
                let mut fec_lock = fec.lock().await;
                fec_lock.report_packet(loss_rate < 0.01);
                fec_lock.adjust_fec_rate()?;
            }
        }
        
        // Update RDO lambda
        let target_bitrate = self.get_target_bitrate().await;
        self.rdo_encoder.lock().await.set_target_bitrate(target_bitrate);
        
        Ok(())
    }
    
    /// Get session statistics
    pub async fn get_stats(&self) -> SessionStats {
        let congestion_stats = self.congestion_controller.lock().await.get_stats();
        
        let fec_stats = if let Some(fec) = &self.fec {
            Some(fec.lock().await.get_stats())
        } else {
            None
        };
        
        SessionStats {
            session_id: self.session_id.clone(),
            state: self.state,
            current_bitrate: congestion_stats.current_bitrate,
            congestion_state: congestion_stats.state,
            fec_overhead: fec_stats.as_ref().map(|s| s.overhead),
            fec_loss_rate: fec_stats.as_ref().map(|s| s.loss_rate),
        }
    }
}

/// Network feedback from receiver
#[derive(Debug, Clone)]
pub struct NetworkFeedback {
    pub rtt: Option<std::time::Duration>,
    pub loss_rate: Option<f32>,
    pub jitter: Option<f32>,
}

/// Session statistics
#[derive(Debug, Clone)]
pub struct SessionStats {
    pub session_id: String,
    pub state: SessionState,
    pub current_bitrate: u32,
    pub congestion_state: crate::congestion_control::CongestionState,
    pub fec_overhead: Option<f32>,
    pub fec_loss_rate: Option<f32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_session_creation() {
        let config = SessionConfig::default();
        let session = VideoCallSession::new(config).unwrap();
        
        assert_eq!(session.get_state(), SessionState::Idle);
        assert!(session.get_target_bitrate().await > 0);
    }
    
    #[tokio::test]
    async fn test_feedback_update() {
        let config = SessionConfig::default();
        let mut session = VideoCallSession::new(config).unwrap();
        
        let feedback = NetworkFeedback {
            rtt: Some(std::time::Duration::from_millis(50)),
            loss_rate: Some(0.05),
            jitter: None,
        };
        
        session.update_from_feedback(feedback).await.unwrap();
        
        // Bitrate should be adjusted based on loss
        let stats = session.get_stats().await;
        assert!(stats.current_bitrate > 0);
    }
}
