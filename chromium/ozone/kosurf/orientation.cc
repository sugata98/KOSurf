// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later

#include "ui/ozone/platform/kosurf/orientation.h"

#include <fcntl.h>
#include <linux/input.h>
#include <sys/ioctl.h>
#include <unistd.h>

#include <array>
#include <memory>
#include <vector>

#include "base/containers/span.h"
#include "base/files/file_enumerator.h"
#include "base/files/file_path.h"
#include "base/files/scoped_file.h"
#include "base/functional/bind.h"
#include "base/logging.h"
#include "base/no_destructor.h"
#include "base/posix/eintr_wrapper.h"
#include "base/task/current_thread.h"
#include "base/time/time.h"
#include "base/timer/timer.h"

namespace kosurf {

namespace {

// The sensor's values for each way up (the NTX boards' MSC_RAW codes).
constexpr int kPortraitDown = 0x17;
constexpr int kPortraitUp = 0x18;
constexpr int kLandscapeRight = 0x19;
constexpr int kLandscapeLeft = 0x1a;

// The sensor can report a few ways up while the device is being turned;
// wait until it has settled, as a page rotation costs a full E Ink flash.
constexpr base::TimeDelta kSettle = base::Milliseconds(400);

OrientationMode g_mode = OrientationMode::kAuto;
std::optional<Rotation> g_sensed;

bool IsLandscape(Rotation r) {
  return r == Rotation::k90 || r == Rotation::k270;
}

void Apply() {
  SetRotation(ChooseRotation(g_mode, g_sensed, CurrentRotation()));
}

constexpr size_t kBitsPerLong = sizeof(unsigned long) * 8;
template <size_t N>
using Bits = std::array<unsigned long, N / kBitsPerLong + 1>;

template <size_t N>
bool HasBit(const Bits<N>& bits, size_t bit) {
  return (bits.at(bit / kBitsPerLong) >> (bit % kBitsPerLong)) & 1;
}

// Whether this input device reports EV_MSC/MSC_RAW.
bool ReportsRaw(int fd) {
  Bits<EV_MAX + 1> types = {};
  Bits<MSC_MAX + 1> msc = {};
  if (ioctl(fd, EVIOCGBIT(0, sizeof(types)), types.data()) < 0 ||
      !HasBit<EV_MAX + 1>(types, EV_MSC)) {
    return false;
  }
  return ioctl(fd, EVIOCGBIT(EV_MSC, sizeof(msc)), msc.data()) >= 0 &&
         HasBit<MSC_MAX + 1>(msc, MSC_RAW);
}

class Sensor : public base::MessagePumpForUI::FdWatcher {
 public:
  void Start() {
    if (started_)
      return;
    started_ = true;
    base::FileEnumerator devices(base::FilePath("/dev/input"), false,
                                 base::FileEnumerator::FILES,
                                 FILE_PATH_LITERAL("event*"));
    for (base::FilePath path = devices.Next(); !path.empty();
         path = devices.Next()) {
      base::ScopedFD fd(
          HANDLE_EINTR(open(path.value().c_str(), O_RDONLY | O_NONBLOCK)));
      if (!fd.is_valid() || !ReportsRaw(fd.get()))
        continue;
      auto watch = std::make_unique<Watch>(std::move(fd));
      if (base::CurrentUIThread::Get()->WatchFileDescriptor(
              watch->fd.get(), /*persistent=*/true,
              base::MessagePumpForUI::WATCH_READ, &watch->controller, this)) {
        VLOG(1) << "KOSurf: tilt sensor on " << path.value();
        watches_.push_back(std::move(watch));
      }
    }
  }

  // base::MessagePumpForUI::FdWatcher:
  void OnFileCanReadWithoutBlocking(int fd) override {
    std::array<input_event, 16> events;
    ssize_t n;
    while ((n = HANDLE_EINTR(read(fd, events.data(), sizeof(events)))) > 0) {
      const size_t count = static_cast<size_t>(n) / sizeof(input_event);
      for (const input_event& e : base::span(events).first(count)) {
        if (e.type != EV_MSC || e.code != MSC_RAW)
          continue;
        if (auto rotation = RotationFromSensor(e.value)) {
          pending_ = *rotation;
          settle_.Start(FROM_HERE, kSettle,
                        base::BindOnce(&Sensor::Settled,
                                       base::Unretained(this)));
        }
      }
    }
  }
  void OnFileCanWriteWithoutBlocking(int fd) override {}

 private:
  struct Watch {
    explicit Watch(base::ScopedFD f)
        : fd(std::move(f)), controller(FROM_HERE) {}
    base::ScopedFD fd;
    base::MessagePumpForUI::FdWatchController controller;
  };

  void Settled() {
    g_sensed = pending_;
    Apply();
  }

  bool started_ = false;
  Rotation pending_ = Rotation::k0;
  base::OneShotTimer settle_;
  std::vector<std::unique_ptr<Watch>> watches_;
};

Sensor& GetSensor() {
  static base::NoDestructor<Sensor> sensor;
  return *sensor;
}

}  // namespace

std::optional<OrientationMode> OrientationModeFromString(std::string_view s) {
  if (s == "auto")
    return OrientationMode::kAuto;
  if (s == "portrait")
    return OrientationMode::kPortrait;
  if (s == "landscape")
    return OrientationMode::kLandscape;
  return std::nullopt;
}

std::string_view ToString(OrientationMode mode) {
  switch (mode) {
    case OrientationMode::kAuto:
      return "auto";
    case OrientationMode::kPortrait:
      return "portrait";
    case OrientationMode::kLandscape:
      return "landscape";
  }
  return "auto";
}

OrientationMode CurrentOrientationMode() {
  return g_mode;
}

void SetOrientationMode(OrientationMode mode) {
  g_mode = mode;
  Apply();
}

void StartOrientationSensor() {
  GetSensor().Start();
}

std::optional<Rotation> RotationFromSensor(int raw) {
  // KOSurf's rotation turns the page against the device: when the Kobo is
  // turned to landscape right, the page must turn the other way to stay
  // upright. Checked on a Libra Colour.
  switch (raw) {
    case kPortraitUp:
      return Rotation::k0;
    case kLandscapeRight:
      return Rotation::k270;
    case kPortraitDown:
      return Rotation::k180;
    case kLandscapeLeft:
      return Rotation::k90;
    default:
      return std::nullopt;
  }
}

Rotation ChooseRotation(OrientationMode mode,
                        std::optional<Rotation> sensed,
                        Rotation current) {
  switch (mode) {
    case OrientationMode::kAuto:
      return sensed.value_or(current);
    case OrientationMode::kPortrait:
      if (sensed && !IsLandscape(*sensed))
        return *sensed;
      return IsLandscape(current) ? Rotation::k0 : current;
    case OrientationMode::kLandscape:
      if (sensed && IsLandscape(*sensed))
        return *sensed;
      return IsLandscape(current) ? current : Rotation::k90;
  }
  return current;
}

}  // namespace kosurf
