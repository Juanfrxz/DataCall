// DataCall: render on the chosen endpoint when the legacy WebRTC ADM
// cannot negotiate a format (e.g. an eight-channel 96 kHz virtual device).
#pragma once
#ifdef _WIN32
#include <windows.h>
#include <audioclient.h>
#include <mmdeviceapi.h>
#include <wrl/client.h>

#include <algorithm>
#include <atomic>
#include <cstdint>
#include <functional>
#include <future>
#include <string>
#include <thread>

namespace livekit_ffi {
class SharedPlayout {
 public:
  using Fill = std::function<void(int16_t*)>;
  static constexpr UINT32 kFrames = 480;
  static constexpr UINT32 kChannels = 2;

  SharedPlayout() = default;
  SharedPlayout(const SharedPlayout&) = delete;
  SharedPlayout& operator=(const SharedPlayout&) = delete;
  ~SharedPlayout() {
    if (thread_.joinable()) {
      SetEvent(stop_);
      thread_.join();
    }
    if (stop_) CloseHandle(stop_);
    if (start_) CloseHandle(start_);
    if (ready_) CloseHandle(ready_);
  }

  // An empty id means the user's system default, never an arbitrary speaker.
  bool Open(std::string id, Fill fill) {
    if (!stop_ || !start_ || !ready_ || thread_.joinable()) return false;
    auto opened = opened_.get_future();
    thread_ = std::thread([this, id = std::move(id), fill = std::move(fill)] {
      const HRESULT com = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
      if (SUCCEEDED(com)) {
        Render(id, fill);
        CoUninitialize();
      }
      if (!initialized_) opened_.set_value(false);
      running_ = false;
    });
    return opened.get();
  }

  bool Start() {
    if (start_requested_) return running_;
    start_requested_ = true;
    SetEvent(start_);
    return started_.get_future().get();
  }

  bool Active() const { return running_; }
  bool Initialized() const { return initialized_ && (!start_requested_ || running_); }

 private:
  void Render(const std::string& id, const Fill& fill) {
    using Microsoft::WRL::ComPtr;
    ComPtr<IMMDeviceEnumerator> devices;
    ComPtr<IMMDevice> endpoint;
    ComPtr<IAudioClient> client;
    ComPtr<IAudioRenderClient> output;
    if (FAILED(CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL,
                                IID_PPV_ARGS(&devices)))) return;
    if (id.empty()) {
      if (FAILED(devices->GetDefaultAudioEndpoint(eRender, eConsole, &endpoint))) return;
    } else {
      const int n = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, id.c_str(), -1, nullptr, 0);
      if (n <= 1) return;
      std::wstring key(n, L'\0');
      if (!MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, id.c_str(), -1, key.data(), n) ||
          FAILED(devices->GetDevice(key.c_str(), &endpoint))) return;
    }
    if (FAILED(endpoint->Activate(__uuidof(IAudioClient), CLSCTX_ALL, nullptr,
                                  reinterpret_cast<void**>(client.GetAddressOf())))) return;

    // WebRTC mixes 10 ms stereo PCM blocks. Let the shared Windows engine do
    // channel mapping and sample-rate conversion, without changing system settings.
    WAVEFORMATEX pcm{WAVE_FORMAT_PCM, 2, 48000, 192000, 4, 16, 0};
    constexpr DWORD flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK |
                            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM |
                            AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
    UINT32 capacity = 0;
    if (FAILED(client->Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 400000, 0, &pcm, nullptr)) ||
        FAILED(client->GetBufferSize(&capacity)) || capacity < kFrames ||
        FAILED(client->SetEventHandle(ready_)) ||
        FAILED(client->GetService(IID_PPV_ARGS(&output)))) return;

    initialized_ = true;
    opened_.set_value(true);
    HANDLE commands[] = {stop_, start_};
    if (WaitForMultipleObjects(2, commands, FALSE, INFINITE) != WAIT_OBJECT_0 + 1) {
      started_.set_value(false);
      return;
    }
    running_ = SUCCEEDED(client->Start());
    started_.set_value(running_);
    if (!running_) return;
    HANDLE events[] = {stop_, ready_};
    while (WaitForMultipleObjects(2, events, FALSE, 2000) == WAIT_OBJECT_0 + 1) {
      UINT32 padding = 0;
      if (FAILED(client->GetCurrentPadding(&padding))) break;
      // Keep up to two blocks queued. Never request partial WebRTC frames.
      while (padding < 2 * kFrames && padding + kFrames <= capacity) {
        BYTE* bytes = nullptr;
        if (FAILED(output->GetBuffer(kFrames, &bytes))) return;
        auto* samples = reinterpret_cast<int16_t*>(bytes);
        std::fill_n(samples, kFrames * kChannels, int16_t{0});
        fill(samples);
        if (FAILED(output->ReleaseBuffer(kFrames, 0))) return;
        padding += kFrames;
      }
    }
    client->Stop();
  }

  HANDLE stop_ = CreateEventW(nullptr, TRUE, FALSE, nullptr);
  HANDLE start_ = CreateEventW(nullptr, TRUE, FALSE, nullptr);
  HANDLE ready_ = CreateEventW(nullptr, FALSE, FALSE, nullptr);
  std::promise<bool> opened_;
  std::promise<bool> started_;
  std::atomic<bool> running_{false};
  bool initialized_ = false;
  bool start_requested_ = false;
  std::thread thread_;
};
}  // namespace livekit_ffi
#endif
