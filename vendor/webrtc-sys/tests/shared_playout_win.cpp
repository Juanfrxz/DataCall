// Build with MSVC from vendor/webrtc-sys:
// cl /std:c++20 /EHsc /Iinclude tests\shared_playout_win.cpp ole32.lib
// Opens only a local render endpoint and fills it with silence.
#include "livekit/shared_playout_win.h"
#include <tlhelp32.h>
#include <cassert>
#include <chrono>
#include <cstdio>

using livekit_ffi::SharedPlayout;
using namespace std::chrono_literals;

static DWORD Threads() {
  HANDLE snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
  assert(snapshot != INVALID_HANDLE_VALUE);
  THREADENTRY32 item{};
  item.dwSize = sizeof(item);
  DWORD total = 0;
  if (Thread32First(snapshot, &item)) {
    do {
      if (item.th32OwnerProcessID == GetCurrentProcessId()) ++total;
    } while (Thread32Next(snapshot, &item));
  }
  CloseHandle(snapshot);
  return total;
}

static DWORD Handles() {
  DWORD value = 0;
  assert(GetProcessHandleCount(GetCurrentProcess(), &value));
  return value;
}

static void Cycle() {
  auto silent = [](int16_t*) {};
  {
    SharedPlayout bad;
    assert(!bad.Open("nonexistent-datacall-render-endpoint", silent));
  }
  {
    SharedPlayout cancelled;
    assert(cancelled.Open("", silent));
    assert(!cancelled.Active());
  }
  std::atomic<unsigned> blocks{0};
  {
    SharedPlayout render;
    assert(render.Open("", [&](int16_t*) { ++blocks; }));
    assert(render.Start() && render.Start());
    for (int i = 0; i < 60 && blocks < 6; ++i) std::this_thread::sleep_for(10ms);
    assert(render.Active() && blocks >= 6);
  }
  auto stopped = blocks.load();
  std::this_thread::sleep_for(30ms);
  assert(blocks == stopped);
}

int main() {
  Cycle();  // warm up COM and audio engine
  Cycle();
  const auto threads = Threads(), handles = Handles();
  for (int i = 0; i < 10; ++i) Cycle();
  std::this_thread::sleep_for(200ms);
  std::printf("threads %lu -> %lu, handles %lu -> %lu\n",
              threads, Threads(), handles, Handles());
  assert(Threads() <= threads + 2);
  assert(Handles() <= handles + 6);
}
