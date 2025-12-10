// Flutter Video Call SDK
// Main library entry point

pub mod congestion_control;
pub mod fec;
pub mod rdo;
pub mod webrtc;
pub mod bridge;

// Re-export main types for convenience
pub use congestion_control::{CongestionController, CongestionState, KalmanFilter};
pub use fec::{AdaptiveFEC, FECEncoder, FECDecoder, FECPacket};
pub use rdo::{RDOEncoder, EncoderPreset, VideoBlock};
pub use webrtc::{VideoCallSession, SessionConfig, SessionState, NetworkFeedback};
pub use bridge::{init_sdk, create_session, get_target_bitrate, update_network_feedback, get_session_stats, close_session};

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
