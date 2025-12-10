import 'dart:async';
import 'package:flutter/foundation.dart';

/// Main class for the Flutter Video Call SDK
/// 
/// This SDK provides advanced video call optimization with:
/// - Kalman filter-based congestion control
/// - Reed-Solomon Forward Error Correction
/// - Rate-Distortion Optimization
class FlutterVideoCallSdk {
  static FlutterVideoCallSdk? _instance;
  bool _initialized = false;

  FlutterVideoCallSdk._();

  /// Get singleton instance
  static FlutterVideoCallSdk get instance {
    _instance ??= FlutterVideoCallSdk._();
    return _instance!;
  }

  /// Initialize the SDK
  /// 
  /// Must be called before using any other methods
  Future<void> initialize() async {
    if (_initialized) {
      debugPrint('SDK already initialized');
      return;
    }

    try {
      // Initialize native SDK
      debugPrint('Initializing Flutter Video Call SDK...');
      _initialized = true;
      debugPrint('SDK initialized successfully');
    } catch (e) {
      debugPrint('Failed to initialize SDK: $e');
      rethrow;
    }
  }

  /// Create a new video call session
  /// 
  /// Parameters:
  /// - [initialBitrate]: Starting bitrate in bps (e.g., 1000000 for 1 Mbps)
  /// - [minBitrate]: Minimum allowed bitrate in bps (e.g., 300000 for 300 kbps)
  /// - [maxBitrate]: Maximum allowed bitrate in bps (e.g., 3000000 for 3 Mbps)
  /// - [enableFec]: Enable Forward Error Correction (default: true)
  /// 
  /// Returns: Session ID string
  Future<String> createSession({
    required int initialBitrate,
    required int minBitrate,
    required int maxBitrate,
    bool enableFec = true,
  }) async {
    if (!_initialized) {
      throw StateError('SDK not initialized. Call initialize() first.');
    }

    // Validate parameters
    if (initialBitrate < minBitrate || initialBitrate > maxBitrate) {
      throw ArgumentError('initialBitrate must be between minBitrate and maxBitrate');
    }

    // Generate session ID (in real implementation, this would call native code)
    final sessionId = DateTime.now().millisecondsSinceEpoch.toString();
    
    debugPrint('Created session: $sessionId');
    debugPrint('  Initial bitrate: ${initialBitrate ~/ 1000} kbps');
    debugPrint('  Min bitrate: ${minBitrate ~/ 1000} kbps');
    debugPrint('  Max bitrate: ${maxBitrate ~/ 1000} kbps');
    debugPrint('  FEC enabled: $enableFec');

    return sessionId;
  }

  /// Get current target bitrate for a session
  /// 
  /// Returns: Current bitrate in bps
  Future<int> getTargetBitrate(String sessionId) async {
    if (!_initialized) {
      throw StateError('SDK not initialized');
    }

    // In real implementation, this would call native code
    // For now, return a placeholder
    return 1000000; // 1 Mbps
  }

  /// Update network feedback for adaptive bitrate control
  /// 
  /// Parameters:
  /// - [sessionId]: Session ID from createSession
  /// - [rttMs]: Round-trip time in milliseconds (optional)
  /// - [lossRate]: Packet loss rate as decimal (e.g., 0.05 for 5% loss) (optional)
  Future<void> updateNetworkFeedback(
    String sessionId, {
    int? rttMs,
    double? lossRate,
  }) async {
    if (!_initialized) {
      throw StateError('SDK not initialized');
    }

    debugPrint('Updating network feedback for session: $sessionId');
    if (rttMs != null) {
      debugPrint('  RTT: ${rttMs}ms');
    }
    if (lossRate != null) {
      debugPrint('  Loss rate: ${(lossRate * 100).toStringAsFixed(1)}%');
    }

    // In real implementation, this would call native code
  }

  /// Get session statistics
  /// 
  /// Returns: [SessionStats] object with current session metrics
  Future<SessionStats> getSessionStats(String sessionId) async {
    if (!_initialized) {
      throw StateError('SDK not initialized');
    }

    // In real implementation, this would call native code
    return SessionStats(
      sessionId: sessionId,
      state: 'connected',
      currentBitrate: 1000000,
      fecOverhead: 15.0,
      fecLossRate: 0.02,
    );
  }

  /// Close a session and free resources
  Future<void> closeSession(String sessionId) async {
    if (!_initialized) {
      throw StateError('SDK not initialized');
    }

    debugPrint('Closing session: $sessionId');
    // In real implementation, this would call native code
  }

  /// Dispose the SDK and free all resources
  Future<void> dispose() async {
    if (!_initialized) return;

    debugPrint('Disposing SDK...');
    _initialized = false;
    debugPrint('SDK disposed');
  }
}

/// Session statistics
class SessionStats {
  /// Session ID
  final String sessionId;

  /// Current session state (idle, connecting, connected, disconnected)
  final String state;

  /// Current target bitrate in bps
  final int currentBitrate;

  /// FEC overhead percentage (0-100)
  final double fecOverhead;

  /// Packet loss rate (0.0-1.0)
  final double fecLossRate;

  SessionStats({
    required this.sessionId,
    required this.state,
    required this.currentBitrate,
    required this.fecOverhead,
    required this.fecLossRate,
  });

  /// Get bitrate in Mbps
  double get bitrateMbps => currentBitrate / 1000000.0;

  /// Get bitrate in kbps
  double get bitrateKbps => currentBitrate / 1000.0;

  /// Get loss rate as percentage
  double get lossRatePercent => fecLossRate * 100.0;

  @override
  String toString() {
    return 'SessionStats('
        'sessionId: $sessionId, '
        'state: $state, '
        'bitrate: ${bitrateMbps.toStringAsFixed(2)} Mbps, '
        'FEC overhead: ${fecOverhead.toStringAsFixed(1)}%, '
        'loss rate: ${lossRatePercent.toStringAsFixed(1)}%'
        ')';
  }

  Map<String, dynamic> toJson() {
    return {
      'sessionId': sessionId,
      'state': state,
      'currentBitrate': currentBitrate,
      'bitrateMbps': bitrateMbps,
      'bitrateKbps': bitrateKbps,
      'fecOverhead': fecOverhead,
      'fecLossRate': fecLossRate,
      'lossRatePercent': lossRatePercent,
    };
  }
}

/// Encoder preset for quality/performance trade-off
enum EncoderPreset {
  /// Fast encoding for mobile/low-power devices
  fast,

  /// Balanced encoding for most devices
  balanced,

  /// High quality encoding for powerful devices
  quality,
}

/// Network quality indicator
enum NetworkQuality {
  /// Excellent network (0-1% loss, <50ms RTT)
  excellent,

  /// Good network (1-3% loss, 50-100ms RTT)
  good,

  /// Fair network (3-8% loss, 100-200ms RTT)
  fair,

  /// Poor network (8-15% loss, 200-500ms RTT)
  poor,

  /// Very poor network (>15% loss, >500ms RTT)
  veryPoor,
}

extension NetworkQualityExtension on NetworkQuality {
  String get displayName {
    switch (this) {
      case NetworkQuality.excellent:
        return 'Excellent';
      case NetworkQuality.good:
        return 'Good';
      case NetworkQuality.fair:
        return 'Fair';
      case NetworkQuality.poor:
        return 'Poor';
      case NetworkQuality.veryPoor:
        return 'Very Poor';
    }
  }

  /// Get recommended FEC overhead for this network quality
  double get recommendedFecOverhead {
    switch (this) {
      case NetworkQuality.excellent:
        return 10.0;
      case NetworkQuality.good:
        return 15.0;
      case NetworkQuality.fair:
        return 25.0;
      case NetworkQuality.poor:
        return 40.0;
      case NetworkQuality.veryPoor:
        return 50.0;
    }
  }

  /// Determine network quality from RTT and loss rate
  static NetworkQuality fromMetrics({int? rttMs, double? lossRate}) {
    final rtt = rttMs ?? 0;
    final loss = lossRate ?? 0.0;

    if (loss > 0.15 || rtt > 500) {
      return NetworkQuality.veryPoor;
    } else if (loss > 0.08 || rtt > 200) {
      return NetworkQuality.poor;
    } else if (loss > 0.03 || rtt > 100) {
      return NetworkQuality.fair;
    } else if (loss > 0.01 || rtt > 50) {
      return NetworkQuality.good;
    } else {
      return NetworkQuality.excellent;
    }
  }
}
