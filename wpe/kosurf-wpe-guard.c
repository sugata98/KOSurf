// Copyright (C) 2026 Sugata Roy
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Static launcher for KOSurf's WebKit engine. Started as root by kosurf.sh
// once the engine image is mounted at ROOT:
//
//   kosurf-wpe-guard ROOT [address | --resume | --ui-test [address]]
//   kosurf-wpe-guard --copy-handoff FROM TO
//
// Confines the browser to ROOT (chroot), drops to KOSurf's own user with the
// internet group as its only extra group, blocks system calls a browser has
// no use for, and runs /opt/kosurf/kosurf-wpe with a clean environment.
// No setuid bit, no daemon, no firmware change. WebKit's own per-process
// sandbox needs user namespaces, which the Kobo kernel lacks, so this
// process-wide confinement is the boundary.
#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <grp.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>

#if defined(__arm__)
#define ABI AUDIT_ARCH_ARM
#elif defined(__aarch64__)
#define ABI AUDIT_ARCH_AARCH64
#else
#error Build for ARM Linux
#endif

#define ID 64723      // KOSurf's user and group, as in kobo/guard.c
#define INET 3003     // AID_INET: Kobo kernels allow internet sockets only to it

#define DENY(name) BPF_JUMP(BPF_JMP|BPF_JEQ|BPF_K, SYS_##name, 0, 1), \
                   BPF_STMT(BPF_RET|BPF_K, SECCOMP_RET_ERRNO | EPERM)
// Calls that only some kernels and headers have.
#ifdef SYS_clock_settime64
#define DENY_CLOCK_SETTIME64 DENY(clock_settime64),
#else
#define DENY_CLOCK_SETTIME64
#endif
#ifdef SYS_clock_adjtime64
#define DENY_CLOCK_ADJTIME64 DENY(clock_adjtime64),
#else
#define DENY_CLOCK_ADJTIME64
#endif
static int restrict_calls(void) {
  struct sock_filter code[] = {
    BPF_STMT(BPF_LD|BPF_W|BPF_ABS, offsetof(struct seccomp_data, arch)),
    BPF_JUMP(BPF_JMP|BPF_JEQ|BPF_K, ABI, 1, 0),
    BPF_STMT(BPF_RET|BPF_K, SECCOMP_RET_KILL),
    BPF_STMT(BPF_LD|BPF_W|BPF_ABS, offsetof(struct seccomp_data, nr)),
    DENY(mount), DENY(umount2), DENY(pivot_root), DENY(chroot),
    DENY(reboot), DENY(swapon), DENY(swapoff), DENY(kexec_load),
    DENY(init_module), DENY(finit_module), DENY(delete_module),
    DENY(ptrace), DENY(process_vm_readv), DENY(process_vm_writev),
    DENY(bpf), DENY(perf_event_open), DENY(userfaultfd),
    DENY(add_key), DENY(request_key), DENY(keyctl),
    DENY(setns), DENY(unshare), DENY(open_by_handle_at),
    DENY(sethostname), DENY(setdomainname),
    // The clock, accounting, the kernel log and execution domains.
    DENY(settimeofday), DENY(clock_settime), DENY(clock_adjtime), DENY(adjtimex),
    DENY_CLOCK_SETTIME64 DENY_CLOCK_ADJTIME64
    DENY(acct), DENY(syslog), DENY(personality), DENY(quotactl), DENY(vhangup),
    DENY(name_to_handle_at), DENY(fanotify_init), DENY(lookup_dcookie),
    BPF_STMT(BPF_RET|BPF_K, SECCOMP_RET_ALLOW)
  };
  struct sock_fprog prog = {sizeof(code)/sizeof(code[0]), code};
  return prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog);
}

static int failure(const char *step) {
  fprintf(stderr, "guard: %s failed errno=%d\n", step, errno);
  return 125;
}

// The browser's note for KOReader (data/handoff), copied out of its profile
// by root after the session. The browser's user owns that folder, so the
// file is opened once, never through a link, checked on the open descriptor
// and read only from it: nothing swapped in after the check can be read.
#define HANDOFF_MAX 8192

static int copy_handoff(const char *from, const char *to) {
  int in = open(from, O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_NOCTTY | O_CLOEXEC);
  if (in < 0) return errno == ENOENT ? 0 : failure("open handoff");
  struct stat st;
  if (fstat(in, &st) || !S_ISREG(st.st_mode) || st.st_size > HANDOFF_MAX) {
    close(in);
    return failure("handoff is not a small regular file");
  }
  char buf[HANDOFF_MAX];
  size_t n = 0;
  for (;;) {
    ssize_t r = read(in, buf + n, sizeof buf - n);
    if (r < 0 && errno == EINTR) continue;
    if (r < 0) { close(in); return failure("read handoff"); }
    if (r == 0 || (n += (size_t)r) == sizeof buf) break;
  }
  close(in);
  char tmp[4096];
  if (snprintf(tmp, sizeof tmp, "%s.new", to) >= (int)sizeof tmp) return failure("handoff path");
  unlink(tmp);
  int out = open(tmp, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0644);
  if (out < 0) return failure("create handoff copy");
  int ok = write(out, buf, n) == (ssize_t)n;
  ok = !close(out) && ok;
  if (!ok || rename(tmp, to)) {
    unlink(tmp);
    return failure("write handoff copy");
  }
  return 0;
}

int main(int argc, char **argv) {
  if (argc == 4 && !strcmp(argv[1], "--copy-handoff")) return copy_handoff(argv[2], argv[3]);
  // ROOT, then nothing, an address, --resume, or --ui-test with an address.
  int uitest = argc == 4 && !strcmp(argv[2], "--ui-test");
  if (argc < 2 || argc > 4 || (argc == 4 && !uitest)) return failure("usage");
  if (getuid() != 0) return failure("supervisor uid");
  // Settings the launcher passes on; nothing else crosses into the sandbox.
  static const char *keep[] = {"KOSURF_ROTATION", "KOSURF_TOUCH",
      "KOSURF_EINK_FLASH_AREA", "KOSURF_EINK_FAST", "KOSURF_EINK_QUALITY",
      "KOSURF_EINK_SETTLE_MS", "KOSURF_EINK_FULL_EVERY", "KOSURF_EINK_CLEAN",
      "KOSURF_EINK_FULL", "KOSURF_EINK_FAST_DITHER", "KOSURF_EINK_FRAME_MS",
      "KOSURF_EINK_DEBUG", NULL};
  char *kept[16];
  int nkept = 0;
  for (int i = 0; keep[i]; i++) {
    const char *v = getenv(keep[i]);
    if (v && strlen(v) < 64 && !strchr(v, '\n')) {
      char *kv = malloc(strlen(keep[i]) + strlen(v) + 2);
      if (!kv) return failure("memory");
      sprintf(kv, "%s=%s", keep[i], v);
      kept[nkept++] = kv;
    }
  }
  // KOReader may have left descriptors open without close-on-exec: none
  // crosses into the sandbox but standard input, output and error.
  DIR *dir = opendir("/proc/self/fd");
  if (!dir) return failure("fd list");
  struct dirent *ent;
  while ((ent = readdir(dir))) {
    int fd = atoi(ent->d_name);
    if (fd > 2 && fd != dirfd(dir)) close(fd);
  }
  closedir(dir);
  const gid_t inet = INET;
  struct rlimit zero = {0, 0};
  if (chroot(argv[1]) || chdir("/")) return failure("chroot");
  if (setrlimit(RLIMIT_CORE, &zero)) return failure("core limit");
  if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0)) return failure("no_new_privs");
  if (setgroups(1, &inet) || setresgid(ID, ID, ID) || setresuid(ID, ID, ID))
    return failure("drop");
  gid_t groups[2];
  if (getuid() != ID || geteuid() != ID || getgid() != ID || getegid() != ID ||
      getgroups(2, groups) != 1 || groups[0] != INET || setuid(0) != -1)
    return failure("identity");
  if (restrict_calls()) return failure("seccomp");
  if (prctl(PR_GET_NO_NEW_PRIVS, 0, 0, 0, 0) != 1 || prctl(PR_GET_SECCOMP) != 2 ||
      syscall(SYS_unshare, 0) != -1 || errno != EPERM)
    return failure("verify");
  clearenv();
  putenv("HOME=/home/kosurf");
  putenv("KOSURF_HOME=/home/kosurf");
  putenv("XDG_RUNTIME_DIR=/tmp/run");
  putenv("XDG_CACHE_HOME=/home/kosurf/cache");
  putenv("XDG_DATA_HOME=/home/kosurf/data");
  putenv("TMPDIR=/tmp");
  putenv("PATH=/usr/bin");
  putenv("LANG=C.UTF-8");
  putenv("GSETTINGS_BACKEND=memory");
  for (int i = 0; i < nkept; i++) putenv(kept[i]);
  if (mkdir("/tmp/run", 0700) && errno != EEXIST) return failure("runtime dir");
  fprintf(stderr, "guard: uid=%u gid=%u groups=%u nnp=1 filter=verified\n",
          getuid(), getgid(), groups[0]);
  execl("/opt/kosurf/kosurf-wpe", "kosurf-wpe", argc > 2 ? argv[2] : NULL,
        argc > 3 ? argv[3] : NULL, NULL);
  return failure("exec");
}
