// Flutter FFI Bridge
// This module provides the interface between Rust and Flutter/Dart

use crate::webrtc::{SessionConfig, VideoCallSession, NetworkFeedback, SessionState};
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;

lazy_static::lazy_static! {
    static ref SESSIONS: Arc<Mutex<HashMap<String, Arc<Mutex<VideoCallSession>>>>> = 
        Arc::new(Mutex::new(HashMap::new()));
}

/// Initialize the SDK
pub fn init_sdk() -> Result<(), String> {
    env_logger::init();
    log::info!("Flutter Video Call SDK initialized");
    Ok(())
}

/// Create a new video call session
pub async fn create_session(
    initial_bitrate: u32,
    min_bitrate: u32,
    max_bitrate: u32,
    enable_fec: bool,
) -> Result<String, String> {
    let config = SessionConfig {
        initial_bitrate,
        min_bitrate,
        max_bitrate,
        encoder_preset: crate::rdo::EncoderPreset::Balanced,
        enable_fec,
        fec_data_shards: 10,
        fec_parity_shards: 3,
    };
    
    let session = VideoCallSession::new(config)
        .map_err(|e| format!("Failed to create session: {}", e))?;
    
    let session_id = session.get_session_id().to_string();
    
    let mut sessions = SESSIONS.lock().await;
    sessions.insert(session_id.clone(), Arc::new(Mutex::new(session)));
    
    log::info!("Created session: {}", session_id);
    Ok(session_id)
}

/// Get current target bitrate for a session
pub async fn get_target_bitrate(session_id: String) -> Result<u32, String> {
    let sessions = SESSIONS.lock().await;
    let session = sessions.get(&session_id)
        .ok_or_else(|| "Session not found".to_string())?;
    
    let session_lock = session.lock().await;
    Ok(session_lock.get_target_bitrate().await)
}

/// Update session with network feedback
pub async fn update_network_feedback(
    session_id: String,
    rtt_ms: Option<u64>,
    loss_rate: Option<f32>,
) -> Result<(), String> {
    let sessions = SESSIONS.lock().await;
    let session = sessions.get(&session_id)
        .ok_or_else(|| "Session not found".to_string())?;
    
    let mut session_lock = session.lock().await;
    
    let feedback = NetworkFeedback {
        rtt: rtt_ms.map(std::time::Duration::from_millis),
        loss_rate,
        jitter: None,
    };
    
    session_lock.update_from_feedback(feedback).await
        .map_err(|e| format!("Failed to update feedback: {}", e))?;
    
    Ok(())
}

/// Get session statistics
pub async fn get_session_stats(session_id: String) -> Result<SessionStatsFFI, String> {
    let sessions = SESSIONS.lock().await;
    let session = sessions.get(&session_id)
        .ok_or_else(|| "Session not found".to_string())?;
    
    let session_lock = session.lock().await;
    let stats = session_lock.get_stats().await;
    
    Ok(SessionStatsFFI {
        session_id: stats.session_id,
        state: match stats.state {
            SessionState::Idle => "idle".to_string(),
            SessionState::Connecting => "connecting".to_string(),
            SessionState::Connected => "connected".to_string(),
            SessionState::Disconnected => "disconnected".to_string(),
        },
        current_bitrate: stats.current_bitrate,
        fec_overhead: stats.fec_overhead.unwrap_or(0.0),
        fec_loss_rate: stats.fec_loss_rate.unwrap_or(0.0),
    })
}

/// Close a session
pub async fn close_session(session_id: String) -> Result<(), String> {
    let mut sessions = SESSIONS.lock().await;
    sessions.remove(&session_id)
        .ok_or_else(|| "Session not found".to_string())?;
    
    log::info!("Closed session: {}", session_id);
    Ok(())
}

/// Session statistics for FFI
#[derive(Debug, Clone)]
pub struct SessionStatsFFI {
    pub session_id: String,
    pub state: String,
    pub current_bitrate: u32,
    pub fec_overhead: f32,
    pub fec_loss_rate: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_create_and_close_session() {
        let session_id = create_session(1_000_000, 300_000, 3_000_000, true)
            .await
            .unwrap();
        
        assert!(!session_id.is_empty());
        
        close_session(session_id).await.unwrap();
    }
    
    #[tokio::test]
    async fn test_get_target_bitrate() {
        let session_id = create_session(1_000_000, 300_000, 3_000_000, true)
            .await
            .unwrap();
        
        let bitrate = get_target_bitrate(session_id.clone()).await.unwrap();
        assert!(bitrate > 0);
        
        close_session(session_id).await.unwrap();
    }
}
