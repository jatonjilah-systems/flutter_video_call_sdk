import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_video_call_sdk_plugin/flutter_video_call_sdk_plugin.dart';

void main() {
  test('SDK initialization', () async {
    final sdk = FlutterVideoCallSdk.instance;
    await sdk.initialize();
    expect(sdk, isNotNull);
  });

  test('Session creation', () async {
    final sdk = FlutterVideoCallSdk.instance;
    await sdk.initialize();
    
    final sessionId = await sdk.createSession(
      initialBitrate: 1000000,
      minBitrate: 300000,
      maxBitrate: 3000000,
      enableFec: true,
    );
    
    expect(sessionId, isNotNull);
    expect(sessionId.isNotEmpty, true);
  });

  test('Get target bitrate', () async {
    final sdk = FlutterVideoCallSdk.instance;
    await sdk.initialize();
    
    final sessionId = await sdk.createSession(
      initialBitrate: 1000000,
      minBitrate: 300000,
      maxBitrate: 3000000,
      enableFec: true,
    );
    
    final bitrate = await sdk.getTargetBitrate(sessionId);
    expect(bitrate, greaterThan(0));
  });

  test('Session stats', () async {
    final sdk = FlutterVideoCallSdk.instance;
    await sdk.initialize();
    
    final sessionId = await sdk.createSession(
      initialBitrate: 1000000,
      minBitrate: 300000,
      maxBitrate: 3000000,
      enableFec: true,
    );
    
    final stats = await sdk.getSessionStats(sessionId);
    expect(stats.sessionId, equals(sessionId));
    expect(stats.currentBitrate, greaterThan(0));
  });

  test('Network quality detection', () {
    final excellent = NetworkQuality.fromMetrics(rttMs: 20, lossRate: 0.0);
    expect(excellent, equals(NetworkQuality.excellent));
    
    final poor = NetworkQuality.fromMetrics(rttMs: 250, lossRate: 0.1);
    expect(poor, equals(NetworkQuality.poor));
  });
}
