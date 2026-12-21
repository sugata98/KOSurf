// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Puts the Kobo to sleep and wakes it with KOSurf left open. The browser
// runs as its own user and cannot suspend the Kobo, so kosurf.sh runs this
// as root beside it:
//
//   kosurf-wpe-power ENGINE_ROOT POWER_DEVICE [KOREADER_DIR]
//
// The power button sends the browser SIGWINCH (it shows its sleep screen),
// then turns off the front light and Wi-Fi and suspends to memory the way
// Nickel and KOReader do on Kobo: flag the kernel's subsystems in
// /sys/power/state-extended, wait 2 s, sync, write "mem" to
// /sys/power/state. Waking with the power button brings back the light and
// Wi-Fi and sends SIGUSR2 (the browser redraws its page). If the Kobo wakes
// on its own, or the kernel refuses to suspend, it goes back to sleep after
// 15 s. While it charges it is not suspended (Kobo's MediaTek kernels hang),
// only shown asleep until it is unplugged or the button is pressed.
//
// Wi-Fi is switched with KOReader's own scripts (from KOREADER_DIR, using
// KOReader's INTERFACE and WIFI_MODULE), as KOReader does around sleep.

#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <linux/input.h>
#include <poll.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#define LIGHT "/sys/class/backlight/mxc_msp430.0"
#define BATTERY "/sys/class/power_supply/bd71827_bat/status"
#define RETRY_MS 15000
#define REFUSED_RETRY_MS 3000  // the panel is usually done by then
#define MAX_UNEXPECTED 20

static const char *root, *kodir;
static int pwr = -1;

static void say(const char *what) {
  time_t t = time(NULL);
  char when[32];
  strftime(when, sizeof when, "%H:%M:%S", localtime(&t));
  printf("power %s: %s\n", when, what);
  fflush(stdout);
}

static int write_file(const char *path, const char *value) {
  int fd = open(path, O_WRONLY | O_CLOEXEC);
  if (fd < 0) return -1;
  ssize_t n = write(fd, value, strlen(value));
  int saved = errno;
  close(fd);
  errno = saved;
  return n == (ssize_t)strlen(value) ? 0 : -1;
}

static int read_file(const char *path, char *buf, size_t size) {
  int fd = open(path, O_RDONLY | O_CLOEXEC);
  if (fd < 0) return -1;
  ssize_t n = read(fd, buf, size - 1);
  close(fd);
  if (n < 0) return -1;
  buf[n] = 0;
  buf[strcspn(buf, "\n")] = 0;
  return 0;
}

// Waits up to ms for a power button event; returns 1 for one (value: 1
// pressed, 0 released), 0 on timeout. ms < 0 waits for ever.
static int power_event(int ms, int *value) {
  struct timespec start;
  clock_gettime(CLOCK_MONOTONIC, &start);
  for (;;) {
    int left = -1;
    if (ms >= 0) {
      struct timespec now;
      clock_gettime(CLOCK_MONOTONIC, &now);
      long gone = (now.tv_sec - start.tv_sec) * 1000 + (now.tv_nsec - start.tv_nsec) / 1000000;
      if (gone >= ms) return 0;
      left = (int)(ms - gone);
    }
    struct pollfd p = {pwr, POLLIN, 0};
    int r = poll(&p, 1, left);
    if (r < 0 && errno == EINTR) continue;
    if (r <= 0) return 0;
    struct input_event ev[8];
    ssize_t n = read(pwr, ev, sizeof ev);
    if (n < 0 && errno == EINTR) continue;
    if (n <= 0) return 0;
    for (int i = 0; i < (int)(n / (ssize_t)sizeof ev[0]); i++)
      if (ev[i].type == EV_KEY && ev[i].code == KEY_POWER && ev[i].value != 2) {
        if (value) *value = ev[i].value;
        return 1;
      }
  }
}

static void drain(void) {
  while (power_event(0, NULL)) {}
}

// Whether the button is pressed (not only released) within ms.
static int pressed_within(int ms) {
  struct timespec start, now;
  clock_gettime(CLOCK_MONOTONIC, &start);
  for (;;) {
    clock_gettime(CLOCK_MONOTONIC, &now);
    long left = ms - ((now.tv_sec - start.tv_sec) * 1000 + (now.tv_nsec - start.tv_nsec) / 1000000);
    int value;
    if (left <= 0 || !power_event((int)left, &value)) return 0;
    if (value == 1) return 1;
  }
}

// The browser's own process: kosurf-wpe running in the engine image.
static pid_t browser(void) {
  DIR *d = opendir("/proc");
  if (!d) return 0;
  pid_t found = 0;
  struct dirent *e;
  while (!found && (e = readdir(d))) {
    char *end;
    long pid = strtol(e->d_name, &end, 10);
    if (*end || pid <= 1) continue;
    char path[64], link[PATH_MAX], comm[32];
    snprintf(path, sizeof path, "/proc/%ld/root", pid);
    ssize_t n = readlink(path, link, sizeof link - 1);
    if (n <= 0) continue;
    link[n] = 0;
    if (strcmp(link, root)) continue;
    snprintf(path, sizeof path, "/proc/%ld/comm", pid);
    if (!read_file(path, comm, sizeof comm) && !strcmp(comm, "kosurf-wpe")) found = (pid_t)pid;
  }
  closedir(d);
  return found;
}

static int charging(void) {
  char s[32];
  return !read_file(BATTERY, s, sizeof s) && strcmp(s, "Discharging");
}

static int wifi_up(void) {
  const char *iface = getenv("INTERFACE");
  char path[128], flags[32];
  if (!iface || !*iface || strchr(iface, '/')) return 0;
  snprintf(path, sizeof path, "/sys/class/net/%s/flags", iface);
  return !read_file(path, flags, sizeof flags) && (strtol(flags, NULL, 0) & 1);
}

// Runs KOReader's Wi-Fi scripts, in KOReader's folder as KOReader does.
static void koreader_scripts(const char *const *scripts, int wait_for_it) {
  if (!kodir) return;
  pid_t p = fork();
  if (p < 0) return;
  if (p == 0) {
    if (chdir(kodir)) _exit(127);
    int null = open("/dev/null", O_RDWR);
    if (null >= 0) { dup2(null, 0); dup2(null, 1); dup2(null, 2); }
    for (int i = 0; scripts[i]; i++) {
      pid_t q = fork();
      if (q == 0) { execl("/bin/sh", "sh", scripts[i], (char *)NULL); _exit(127); }
      if (q > 0) waitpid(q, NULL, 0);
    }
    _exit(0);
  }
  if (wait_for_it) waitpid(p, NULL, 0);
}

static char light_was[16];

static void light_off(void) {
  light_was[0] = 0;
  if (read_file(LIGHT "/actual_brightness", light_was, sizeof light_was) || !strcmp(light_was, "0"))
    light_was[0] = 0;
  else
    write_file(LIGHT "/brightness", "0");
}

static void light_on(void) {
  if (light_was[0]) write_file(LIGHT "/brightness", light_was);
}

// One stay asleep, from the button press to the button press that wakes it.
static void sleep_until_woken(pid_t pid) {
  kill(pid, SIGWINCH);
  say("going to sleep");
  // Let the sleep screen reach the panel first. A second press wakes it.
  if (pressed_within(1500)) {
    say("awake");
    kill(pid, SIGUSR2);
    drain();
    return;
  }
  light_off();
  int wifi = wifi_up();
  if (wifi) {
    static const char *const off[] = {"./release-ip.sh", "./disable-wifi.sh", NULL};
    say("turning Wi-Fi off");
    koreader_scripts(off, 1);
  }
  drain();

  int unexpected = 0, refused = 0, value = 0, said_charging = 0;
  for (;;) {
    if (charging()) {
      // Shown asleep but not suspended; check again in a while.
      if (!said_charging++) say("charging: not suspending while plugged in");
      if (pressed_within(RETRY_MS)) break;
      continue;
    }
    if (write_file("/sys/power/state-extended", "1")) {
      say("the kernel refused to flag its subsystems; trying again");
      if (pressed_within(RETRY_MS)) break;
      continue;
    }
    // The 2 s Nickel and KOReader leave between the two writes. A press now
    // cancels the sleep.
    if (pressed_within(2000)) {
      write_file("/sys/power/state-extended", "0");
      break;
    }
    sync();
    int slept = !write_file("/sys/power/state", "mem");
    write_file("/sys/power/state-extended", "0");
    usleep(100000);
    if (!slept) {
      say("the kernel refused to suspend; trying again");
      if (pressed_within(++refused <= 3 ? REFUSED_RETRY_MS : RETRY_MS)) break;
    } else if (power_event(RETRY_MS, &value)) {
      break;  // woken by the button (its press, or only its release)
    } else if (++unexpected > MAX_UNEXPECTED) {
      say("woke up too many times without the button; staying awake");
      power_event(-1, NULL);
      break;
    } else {
      say("woke up without the button; going back to sleep");
    }
  }
  drain();

  say("awake");
  light_on();
  kill(pid, SIGUSR2);
  if (wifi) {
    static const char *const on[] = {"./restore-wifi-async.sh", NULL};
    say("turning Wi-Fi back on");
    koreader_scripts(on, 0);
  }
}

int main(int argc, char **argv) {
  if (argc < 3 || argc > 4) {
    fprintf(stderr, "usage: kosurf-wpe-power ENGINE_ROOT POWER_DEVICE [KOREADER_DIR]\n");
    return 2;
  }
  root = argv[1];
  kodir = argc > 3 && argv[3][0] == '/' ? argv[3] : NULL;
  signal(SIGCHLD, SIG_DFL);
  pwr = open(argv[2], O_RDONLY | O_CLOEXEC);
  if (pwr < 0) { perror("kosurf-wpe-power: power button"); return 1; }
  const char *iface = getenv("INTERFACE");
  printf("power: ready, Wi-Fi interface %s\n", iface && *iface ? iface : "unknown (left alone)");
  fflush(stdout);
  for (;;) {
    int value = 0;
    while (!power_event(-1, &value) || value != 1) {}
    pid_t pid = browser();
    if (pid > 0) sleep_until_woken(pid);
    else drain();
    while (waitpid(-1, NULL, WNOHANG) > 0) {}
  }
}
