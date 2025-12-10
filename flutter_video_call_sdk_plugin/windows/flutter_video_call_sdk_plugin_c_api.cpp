#include "include/flutter_video_call_sdk_plugin/flutter_video_call_sdk_plugin_c_api.h"

#include <flutter/plugin_registrar_windows.h>

#include "flutter_video_call_sdk_plugin.h"

void FlutterVideoCallSdkPluginCApiRegisterWithRegistrar(
    FlutterDesktopPluginRegistrarRef registrar) {
  flutter_video_call_sdk_plugin::FlutterVideoCallSdkPlugin::RegisterWithRegistrar(
      flutter::PluginRegistrarManager::GetInstance()
          ->GetRegistrar<flutter::PluginRegistrarWindows>(registrar));
}
