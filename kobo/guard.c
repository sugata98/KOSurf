// SPDX-License-Identifier: GPL-3.0-or-later
// Static launcher. No setuid bit, no helper daemon and no firmware changes.
// A process-wide deny list is defense in depth, not renderer isolation.
#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <grp.h>
#include <fcntl.h>
#include <signal.h>
#include <sys/wait.h>
#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <unistd.h>

#if defined(__arm__)
#define ABI AUDIT_ARCH_ARM
#elif defined(__aarch64__)
#define ABI AUDIT_ARCH_AARCH64
#else
#error Build for ARM Linux
#endif

#define DENY(name) BPF_JUMP(BPF_JMP|BPF_JEQ|BPF_K, SYS_##name, 0, 1), \
                   BPF_STMT(BPF_RET|BPF_K, SECCOMP_RET_ERRNO | EPERM)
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
    // A distinctive error for a denied accounting call with an empty path.
    BPF_JUMP(BPF_JMP|BPF_JEQ|BPF_K, SYS_acct, 0, 1),
    BPF_STMT(BPF_RET|BPF_K, SECCOMP_RET_ERRNO | EACCES),
    BPF_STMT(BPF_RET|BPF_K, SECCOMP_RET_ALLOW)
  };
  struct sock_fprog prog = {sizeof(code)/sizeof(code[0]), code};
  return prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog);
}

static int failure(const char *step) {
  fprintf(stderr, "guard: %s failed errno=%d\n", step, errno);
  return 125;
}

static int check(const char *path, int mode) {
  struct stat st;
  if (stat(path, &st)) return failure(path);
  int ok = access(path, mode) == 0;
  fprintf(stderr, "guard: %s uid=%u gid=%u mode=%03o access=%s\n",
          path, st.st_uid, st.st_gid, st.st_mode & 0777, ok ? "ok" : "denied");
  return !ok;
}

static int launch(char **argv) {
  const unsigned id = 64723;

  // KOReader may have inherited open input and network descriptors.
  DIR *dir = opendir("/proc/self/fd");
  if (!dir) return failure("fd list");
  struct dirent *ent;
  while ((ent = readdir(dir))) {
    int fd = atoi(ent->d_name);
    if (fd > 2 && fd != dirfd(dir)) close(fd);
  }
  closedir(dir);
  if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0)) return failure("no_new_privs");
  // Kobo kernels come from Android and allow internet sockets only to this
  // group (AID_INET). It is the one supplementary group the browser keeps.
  const gid_t inet = 3003;
  if (setgroups(1, &inet) || setresgid(id,id,id) || setresuid(id,id,id))
    return failure("drop");
  gid_t groups[2];
  if (getuid()!=id || geteuid()!=id || getgid()!=id || getegid()!=id ||
      getgroups(2,groups)!=1 || groups[0]!=inet || setuid(0)!=-1)
    return failure("identity");
  if (restrict_calls()) return failure("seccomp");
  if (prctl(PR_GET_NO_NEW_PRIVS,0,0,0,0)!=1 || prctl(PR_GET_SECCOMP)!=2 ||
      syscall(SYS_acct,"")!=-1 || errno!=EACCES) return failure("verify");
  fprintf(stderr,"guard: uid=%u gid=%u groups=%u nnp=1 filter=verified\n",
          getuid(),getgid(),groups[0]);
  if (!strcmp(argv[1], "--self-test")) return 0;
  int error = check("/dev/fb0", R_OK|W_OK);
  error |= check("./kosurf", X_OK);
  error |= check(getenv("HOME"), R_OK|W_OK|X_OK);
  error |= check(getenv("TMPDIR"), R_OK|W_OK|X_OK);
  error |= check("./ui", R_OK|X_OK);
  dir = opendir("/dev/input");
  if (!dir) return failure("input list");
  int count = 0;
  while ((ent = readdir(dir))) {
    if (strncmp(ent->d_name, "event", 5) || strlen(ent->d_name)!=6 ||
        ent->d_name[5]<'0' || ent->d_name[5]>'3') continue;
    char path[300];
    snprintf(path,sizeof(path),"/dev/input/%s",ent->d_name);
    count++;
    // Chromium evdev requests read-write even for touch-only devices.
    error |= check(path, R_OK|W_OK);
    int probe = open(path, O_RDWR|O_NONBLOCK|O_CLOEXEC);
    if (probe < 0) error = failure("evdev open");
    else close(probe);
  }
  closedir(dir);
  if (count!=4 || error) return failure("device access");
  // Test socket creation only. No DNS query or external connection. Without
  // it KOSurf still opens local pages, so report it and carry on.
  int tcp = socket(AF_INET,SOCK_STREAM|SOCK_CLOEXEC,0);
  if (tcp < 0) failure("internet socket");
  else { close(tcp); fprintf(stderr,"guard: internet socket ok\n"); }
  argv[0] = "./kosurf";
  execv(argv[0],argv);
  return failure("exec");
}

// The root-owned session parent prevents replacing the browser directory.
// Import only regular, bounded files. Never copy the browser profile.
static void save_state(const char *name, size_t limit) {
  int dir=open(getenv("HOME"),O_DIRECTORY|O_NOFOLLOW|O_RDONLY);
  if (dir<0) return;
  int in=openat(dir,name,O_NOFOLLOW|O_NONBLOCK|O_RDONLY);
  close(dir);
  if (in<0) return;
  struct stat st;
  if (fstat(in,&st) || !S_ISREG(st.st_mode) || st.st_uid!=64723 ||
      st.st_nlink!=1 || st.st_size<=0 || (size_t)st.st_size>limit) {
    close(in);
    return;
  }
  char dest[80], tmp[96];
  snprintf(dest,sizeof(dest),"./data/%s",name);
  snprintf(tmp,sizeof(tmp),"%s.XXXXXX",dest);
  int out=mkstemp(tmp);
  if (out>=0) {
    char buf[8192];
    off_t left=st.st_size;
    while (left>0) {
      ssize_t n=read(in,buf,left<(off_t)sizeof(buf)?(size_t)left:sizeof(buf));
      if (n<=0 || write(out,buf,n)!=n) break;
      left-=n;
    }
    int rc=close(out);
    if (left || rc || rename(tmp,dest)) {
      unlink(tmp);
      failure("save state");
    }
  }
  close(in);
}

// Only the supervisor holds root. Temporarily delegate the five stock Libra
// Colour nodes to a private group without ever making them world accessible.
static const char *nodes[] = {"/dev/fb0","/dev/input/event0","/dev/input/event1",
                              "/dev/input/event2","/dev/input/event3"};
static int supervise(char **argv) {
  int status = 125, granted = 0;
  int fds[sizeof(nodes)/sizeof(nodes[0])];
  sigset_t set, old;
  sigemptyset(&set);
  sigaddset(&set,SIGHUP);
  sigaddset(&set,SIGINT);
  sigaddset(&set,SIGTERM);
  if (sigprocmask(SIG_BLOCK,&set,&old)) return failure("signals");
  for (size_t i=0; i<sizeof(nodes)/sizeof(nodes[0]); ++i) {
    struct stat st;
    int fd=open(nodes[i],O_RDONLY|O_NONBLOCK|O_NOFOLLOW|O_CLOEXEC);
    if (fd<0 || fstat(fd,&st) || !S_ISCHR(st.st_mode) || st.st_uid || st.st_gid ||
        (st.st_mode & 0777) != (i ? 0640 : 0660) || fchown(fd,-1,64723)) {
      failure(nodes[i]);
      goto restore;
    }
    fds[granted++] = fd;
    if (i && fchmod(fd,0660)) {
      failure("input group mode");
      goto restore;
    }
  }
  pid_t child=fork();
  if (child<0) { failure("fork"); goto restore; }
  if (child==0) {
    if (setpgid(0,0)) _exit(failure("process group"));
    sigprocmask(SIG_SETMASK,&old,NULL);
    _exit(launch(argv));
  }
  int result;
  pid_t got;
  do { got=waitpid(child,&result,0); } while (got<0 && errno==EINTR);
  // End helper processes the browser left behind, so nothing still holds
  // the screen, the input devices or the saved profile.
  kill(-child,SIGKILL);
  if (got==child && WIFEXITED(result)) status=WEXITSTATUS(result);
  // A browser that crashed is reported as the shell would (128 + signal),
  // not as 125, which means this guard itself refused to start it.
  else if (got==child && WIFSIGNALED(result)) status=128+WTERMSIG(result);
restore:
  while (granted) {
    int fd=fds[--granted];
    struct stat st;
    mode_t mode = granted ? 0640 : 0660;
    int rc=fchown(fd,-1,0);
    if (granted && fchmod(fd,mode)) rc=-1;
    if (rc || fstat(fd,&st) || st.st_gid || (st.st_mode & 0777)!=mode) {
      status=failure("restore group");
    } else fprintf(stderr,"guard: restored %s gid=0\n",nodes[granted]);
    close(fd);
  }
  if (status==0) {
    save_state("article-mode",16);
    save_state("orientation",32);
    save_state("positions.json",4194304);
    save_state("handoff",8192);
  }
  return status;
}

int main(int argc,char **argv) {
  if (argc<2) return 125;
  if (!strcmp(argv[1],"--self-test")) return launch(argv);
  if (getuid()!=0) return failure("supervisor uid");
  return supervise(argv);
}
