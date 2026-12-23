// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Sugata Roy. ARMv7 Linux port, adapted with C2Rust.
#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![allow(
    static_mut_refs,
    unused_variables,
    unused_parens,
    non_upper_case_globals,
    unused_unsafe,
    unnecessary_transmutes
)]
pub enum __dirstream {}
pub enum _IO_wide_data {}
pub enum _IO_codecvt {}
pub enum _IO_marker {}

extern "C" {
    fn closedir(__dirp: *mut DIR) -> i32;
    fn opendir(__name: *const std::ffi::c_char) -> *mut DIR;
    fn readdir(__dirp: *mut DIR) -> *mut dirent;
    fn dirfd(__dirp: *mut DIR) -> i32;
    fn __errno_location() -> *mut i32;
    fn open(__file: *const std::ffi::c_char, __oflag: i32, ...) -> i32;
    fn setgroups(__n: size_t, __groups: *const __gid_t) -> i32;
    static mut stderr: *mut FILE;
    fn rename(__old: *const std::ffi::c_char, __new: *const std::ffi::c_char) -> i32;
    fn fprintf(__stream: *mut FILE, __format: *const std::ffi::c_char, ...) -> i32;
    fn sprintf(__s: *mut std::ffi::c_char, __format: *const std::ffi::c_char, ...) -> i32;
    fn snprintf(
        __s: *mut std::ffi::c_char,
        __maxlen: size_t,
        __format: *const std::ffi::c_char,
        ...
    ) -> i32;
    fn atoi(__nptr: *const std::ffi::c_char) -> i32;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn getenv(__name: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    fn putenv(__string: *mut std::ffi::c_char) -> i32;
    fn clearenv() -> i32;
    fn strcmp(__s1: *const std::ffi::c_char, __s2: *const std::ffi::c_char) -> i32;
    fn strchr(__s: *const std::ffi::c_char, __c: i32) -> *mut std::ffi::c_char;
    fn strlen(__s: *const std::ffi::c_char) -> size_t;
    fn prctl(__option: i32, ...) -> i32;
    fn setrlimit(__resource: __rlimit_resource_t, __rlimits: *const rlimit) -> i32;
    fn fstat(__fd: i32, __buf: *mut stat) -> i32;
    fn mkdir(__path: *const std::ffi::c_char, __mode: __mode_t) -> i32;
    fn close(__fd: i32) -> i32;
    fn read(__fd: i32, __buf: *mut ::core::ffi::c_void, __nbytes: size_t) -> ssize_t;
    fn write(__fd: i32, __buf: *const ::core::ffi::c_void, __n: size_t) -> ssize_t;
    fn chdir(__path: *const std::ffi::c_char) -> i32;
    fn execl(__path: *const std::ffi::c_char, __arg: *const std::ffi::c_char, ...) -> i32;
    fn getuid() -> __uid_t;
    fn geteuid() -> __uid_t;
    fn getgid() -> __gid_t;
    fn getegid() -> __gid_t;
    fn getgroups(__size: i32, __list: *mut __gid_t) -> i32;
    fn setuid(__uid: __uid_t) -> i32;
    fn setresuid(__ruid: __uid_t, __euid: __uid_t, __suid: __uid_t) -> i32;
    fn setresgid(__rgid: __gid_t, __egid: __gid_t, __sgid: __gid_t) -> i32;
    fn unlink(__name: *const std::ffi::c_char) -> i32;
    fn chroot(__path: *const std::ffi::c_char) -> i32;
    fn syscall(__sysno: ::core::ffi::c_long, ...) -> ::core::ffi::c_long;
}
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = __uint64_t;
pub type __uid_t = u32;
pub type __gid_t = u32;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = u32;
pub type __nlink_t = u32;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = __int64_t;
pub type __rlim_t = ::core::ffi::c_ulong;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __ssize_t = i32;
pub type __syscall_slong_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [std::ffi::c_char; 256],
}
pub type DIR = __dirstream;
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub __pad1: ::core::ffi::c_ushort,
    pub st_ino: __ino_t,
    pub st_mode: __mode_t,
    pub st_nlink: __nlink_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub st_rdev: __dev_t,
    pub __pad2: ::core::ffi::c_ushort,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved4: ::core::ffi::c_ulong,
    pub __glibc_reserved5: ::core::ffi::c_ulong,
}
pub type gid_t = __gid_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: i32,
    pub _IO_read_ptr: *mut std::ffi::c_char,
    pub _IO_read_end: *mut std::ffi::c_char,
    pub _IO_read_base: *mut std::ffi::c_char,
    pub _IO_write_base: *mut std::ffi::c_char,
    pub _IO_write_ptr: *mut std::ffi::c_char,
    pub _IO_write_end: *mut std::ffi::c_char,
    pub _IO_buf_base: *mut std::ffi::c_char,
    pub _IO_buf_end: *mut std::ffi::c_char,
    pub _IO_save_base: *mut std::ffi::c_char,
    pub _IO_backup_base: *mut std::ffi::c_char,
    pub _IO_save_end: *mut std::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: i32,
    pub _flags2: [u8; 3],
    pub _short_backupbuf: [std::ffi::c_char; 1],
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [std::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub _prevchain: *mut *mut _IO_FILE,
    pub _mode: i32,
    pub _unused2: [std::ffi::c_char; 40],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type __u8 = ::core::ffi::c_uchar;
pub type __u16 = ::core::ffi::c_ushort;
pub type __u32 = u32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sock_filter {
    pub code: __u16,
    pub jt: __u8,
    pub jf: __u8,
    pub k: __u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sock_fprog {
    pub len: ::core::ffi::c_ushort,
    pub filter: *mut sock_filter,
}
pub type ssize_t = isize;
pub type __rlimit_resource = u32;
pub const __RLIM_NLIMITS: __rlimit_resource = 16;
pub const __RLIMIT_NLIMITS: __rlimit_resource = 16;
pub const __RLIMIT_RTTIME: __rlimit_resource = 15;
pub const __RLIMIT_RTPRIO: __rlimit_resource = 14;
pub const __RLIMIT_NICE: __rlimit_resource = 13;
pub const __RLIMIT_MSGQUEUE: __rlimit_resource = 12;
pub const __RLIMIT_SIGPENDING: __rlimit_resource = 11;
pub const __RLIMIT_LOCKS: __rlimit_resource = 10;
pub const __RLIMIT_MEMLOCK: __rlimit_resource = 8;
pub const __RLIMIT_NPROC: __rlimit_resource = 6;
pub const RLIMIT_AS: __rlimit_resource = 9;
pub const __RLIMIT_OFILE: __rlimit_resource = 7;
pub const RLIMIT_NOFILE: __rlimit_resource = 7;
pub const __RLIMIT_RSS: __rlimit_resource = 5;
pub const RLIMIT_CORE: __rlimit_resource = 4;
pub const RLIMIT_STACK: __rlimit_resource = 3;
pub const RLIMIT_DATA: __rlimit_resource = 2;
pub const RLIMIT_FSIZE: __rlimit_resource = 1;
pub const RLIMIT_CPU: __rlimit_resource = 0;
pub type rlim_t = __rlim_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rlimit {
    pub rlim_cur: rlim_t,
    pub rlim_max: rlim_t,
}
pub type __rlimit_resource_t = __rlimit_resource;
pub const EPERM: i32 = 1i32;
pub const ENOENT: i32 = 2i32;
pub const EINTR: i32 = 4i32;
pub const EEXIST: i32 = 17i32;
pub const __O_NOFOLLOW: i32 = 0o100000 as i32;
pub const O_RDONLY: i32 = 0i32;
pub const O_WRONLY: i32 = 0o1 as i32;
pub const O_CREAT: i32 = 0o100 as i32;
pub const O_EXCL: i32 = 0o200 as i32;
pub const O_NOCTTY: i32 = 0o400 as i32;
pub const O_NONBLOCK: i32 = 0o4000 as i32;
pub const __O_CLOEXEC: i32 = 0o2000000 as i32;
pub const O_NOFOLLOW: i32 = __O_NOFOLLOW;
pub const O_CLOEXEC: i32 = __O_CLOEXEC;
pub const __S_IFMT: i32 = 0o170000 as i32;
pub const SECCOMP_MODE_FILTER: i32 = 2i32;
pub const PR_GET_SECCOMP: i32 = 21i32;
pub const PR_SET_SECCOMP: i32 = 22i32;
pub const PR_SET_NO_NEW_PRIVS: i32 = 38i32;
pub const PR_GET_NO_NEW_PRIVS: i32 = 39i32;
pub const __NR_SYSCALL_BASE: i32 = 0i32;
pub const __NR_unshare: i32 = __NR_SYSCALL_BASE + 337i32;
pub const SYS_unshare: i32 = __NR_unshare;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ID: i32 = 64723i32;
pub const INET: i32 = 3003i32;
unsafe extern "C" fn restrict_calls() -> i32 {
    let mut code: [sock_filter; 83] = [
        sock_filter {
            code: (0i32 | 0i32 | 0x20 as i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 4 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 1 as __u8,
            jf: 0 as __u8,
            k: (40i32 | 0x40000000 as i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0 as __u32,
        },
        sock_filter {
            code: (0i32 | 0i32 | 0x20 as i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 21i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 52i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 218i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 61i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 88i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 87i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 115i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 347i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 128i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 379i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 129i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 26i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 376i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 377i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 386i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 364i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 388i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 309i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 310i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 311i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 375i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 337i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 371i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 74i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 121i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 79i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 262i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 372i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 124i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 404i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 405i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 51i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 103i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 136i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 131i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 111i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 370i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 367i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x5 as i32 | 0x10 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 1 as __u8,
            k: (0i32 + 249i32) as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x50000 as __u32 | 1 as __u32,
        },
        sock_filter {
            code: (0x6 as i32 | 0i32) as __u16,
            jt: 0 as __u8,
            jf: 0 as __u8,
            k: 0x7fff0000 as __u32,
        },
    ];
    let mut prog: sock_fprog = sock_fprog {
        len: (::core::mem::size_of::<[sock_filter; 83]>() as usize)
            .wrapping_div(::core::mem::size_of::<sock_filter>() as usize)
            as ::core::ffi::c_ushort,
        filter: &raw mut code as *mut sock_filter,
    };
    return prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &raw mut prog);
}
unsafe extern "C" fn failure(mut step: *const std::ffi::c_char) -> i32 {
    fprintf(
        stderr,
        b"guard: %s failed errno=%d\n\0" as *const u8 as *const std::ffi::c_char,
        step,
        *__errno_location(),
    );
    return 125i32;
}
pub const HANDOFF_MAX: i32 = 8192i32;
unsafe extern "C" fn copy_handoff(
    mut from: *const std::ffi::c_char,
    mut to: *const std::ffi::c_char,
) -> i32 {
    let mut in_0: i32 = open(
        from,
        O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_NOCTTY | O_CLOEXEC,
    );
    if in_0 < 0i32 {
        return if *__errno_location() == ENOENT {
            0i32
        } else {
            failure(b"open handoff\0" as *const u8 as *const std::ffi::c_char)
        };
    }
    let mut st: stat = stat {
        st_dev: 0,
        __pad1: 0,
        st_ino: 0,
        st_mode: 0,
        st_nlink: 0,
        st_uid: 0,
        st_gid: 0,
        st_rdev: 0,
        __pad2: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved4: 0,
        __glibc_reserved5: 0,
    };
    if fstat(in_0, &raw mut st) != 0
        || !(st.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t)
        || st.st_size > HANDOFF_MAX as __off_t
    {
        close(in_0);
        return failure(
            b"handoff is not a small regular file\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    let mut buf: [std::ffi::c_char; 8192] = [0; 8192];
    let mut n: size_t = 0 as size_t;
    loop {
        let mut r: ssize_t = read(
            in_0,
            (&raw mut buf as *mut std::ffi::c_char).offset(n as isize) as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<[std::ffi::c_char; 8192]>() as size_t).wrapping_sub(n),
        );
        if r < 0isize && *__errno_location() == EINTR {
            continue;
        }
        if r < 0isize {
            close(in_0);
            return failure(b"read handoff\0" as *const u8 as *const std::ffi::c_char);
        }
        if r == 0isize || {
            n = n.wrapping_add(r as size_t);
            n == ::core::mem::size_of::<[std::ffi::c_char; 8192]>() as usize
        } {
            break;
        }
    }
    close(in_0);
    let mut tmp: [std::ffi::c_char; 4096] = [0; 4096];
    if snprintf(
        &raw mut tmp as *mut std::ffi::c_char,
        ::core::mem::size_of::<[std::ffi::c_char; 4096]>() as size_t,
        b"%s.new\0" as *const u8 as *const std::ffi::c_char,
        to,
    ) >= ::core::mem::size_of::<[std::ffi::c_char; 4096]>() as i32
    {
        return failure(b"handoff path\0" as *const u8 as *const std::ffi::c_char);
    }
    unlink(&raw mut tmp as *mut std::ffi::c_char);
    let mut out: i32 = open(
        &raw mut tmp as *mut std::ffi::c_char,
        O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC,
        0o644 as i32,
    );
    if out < 0i32 {
        return failure(b"create handoff copy\0" as *const u8 as *const std::ffi::c_char);
    }
    let mut ok: i32 = (write(
        out,
        &raw mut buf as *mut std::ffi::c_char as *const ::core::ffi::c_void,
        n,
    ) == n as ssize_t) as i32;
    ok = (close(out) == 0 && ok != 0) as i32;
    if ok == 0 || rename(&raw mut tmp as *mut std::ffi::c_char, to) != 0 {
        unlink(&raw mut tmp as *mut std::ffi::c_char);
        return failure(b"write handoff copy\0" as *const u8 as *const std::ffi::c_char);
    }
    return 0i32;
}
#[export_name = "main"]
pub unsafe extern "C" fn main_0(mut argc: i32, mut argv: *mut *mut std::ffi::c_char) -> i32 {
    if argc == 4i32
        && strcmp(
            *argv.offset(1i32 as isize),
            b"--copy-handoff\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        return copy_handoff(*argv.offset(2i32 as isize), *argv.offset(3i32 as isize));
    }
    let mut uitest: i32 = (argc == 4i32
        && strcmp(
            *argv.offset(2i32 as isize),
            b"--ui-test\0" as *const u8 as *const std::ffi::c_char,
        ) == 0) as i32;
    if argc < 2i32 || argc > 4i32 || argc == 4i32 && uitest == 0 {
        return failure(b"usage\0" as *const u8 as *const std::ffi::c_char);
    }
    if getuid() != 0 as __uid_t {
        return failure(b"supervisor uid\0" as *const u8 as *const std::ffi::c_char);
    }
    static mut keep: [*const std::ffi::c_char; 14] = [
        b"KOSURF_TEMPORARY\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_ROTATION\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_TOUCH\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_FLASH_AREA\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_FAST\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_QUALITY\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_SETTLE_MS\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_FULL_EVERY\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_CLEAN\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_FULL\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_FAST_DITHER\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_FRAME_MS\0" as *const u8 as *const std::ffi::c_char,
        b"KOSURF_EINK_DEBUG\0" as *const u8 as *const std::ffi::c_char,
        ::core::ptr::null::<std::ffi::c_char>(),
    ];
    let mut kept: [*mut std::ffi::c_char; 16] = [::core::ptr::null_mut::<std::ffi::c_char>(); 16];
    let mut nkept: i32 = 0i32;
    let mut i: i32 = 0i32;
    while !keep[i as usize].is_null() {
        let mut v: *const std::ffi::c_char = getenv(keep[i as usize]);
        if !v.is_null() && strlen(v) < 64 as size_t && strchr(v, '\n' as i32).is_null() {
            let mut kv: *mut std::ffi::c_char = malloc(
                strlen(keep[i as usize])
                    .wrapping_add(strlen(v))
                    .wrapping_add(2 as size_t),
            ) as *mut std::ffi::c_char;
            if kv.is_null() {
                return failure(b"memory\0" as *const u8 as *const std::ffi::c_char);
            }
            sprintf(
                kv,
                b"%s=%s\0" as *const u8 as *const std::ffi::c_char,
                keep[i as usize],
                v,
            );
            let fresh0 = nkept;
            nkept = nkept + 1;
            kept[fresh0 as usize] = kv;
        }
        i += 1;
    }
    let mut dir: *mut DIR = opendir(b"/proc/self/fd\0" as *const u8 as *const std::ffi::c_char);
    if dir.is_null() {
        return failure(b"fd list\0" as *const u8 as *const std::ffi::c_char);
    }
    let mut ent: *mut dirent = ::core::ptr::null_mut::<dirent>();
    loop {
        ent = readdir(dir);
        if ent.is_null() {
            break;
        }
        let mut fd: i32 = atoi(&raw mut (*ent).d_name as *mut std::ffi::c_char);
        if fd > 2i32 && fd != dirfd(dir) {
            close(fd);
        }
    }
    closedir(dir);
    let inet: gid_t = INET as gid_t;
    let mut zero: rlimit = rlimit {
        rlim_cur: 0 as rlim_t,
        rlim_max: 0 as rlim_t,
    };
    if chroot(*argv.offset(1i32 as isize)) != 0
        || chdir(b"/\0" as *const u8 as *const std::ffi::c_char) != 0
    {
        return failure(b"chroot\0" as *const u8 as *const std::ffi::c_char);
    }
    if setrlimit(RLIMIT_CORE, &raw mut zero) != 0 {
        return failure(b"core limit\0" as *const u8 as *const std::ffi::c_char);
    }
    if prctl(PR_SET_NO_NEW_PRIVS, 1i32, 0i32, 0i32, 0i32) != 0 {
        return failure(b"no_new_privs\0" as *const u8 as *const std::ffi::c_char);
    }
    if setgroups(1 as size_t, &raw const inet) != 0
        || setresgid(ID as __gid_t, ID as __gid_t, ID as __gid_t) != 0
        || setresuid(ID as __uid_t, ID as __uid_t, ID as __uid_t) != 0
    {
        return failure(b"drop\0" as *const u8 as *const std::ffi::c_char);
    }
    let mut groups: [gid_t; 2] = [0; 2];
    if getuid() != ID as __uid_t
        || geteuid() != ID as __uid_t
        || getgid() != ID as __gid_t
        || getegid() != ID as __gid_t
        || getgroups(2i32, &raw mut groups as *mut __gid_t) != 1i32
        || groups[0i32 as usize] != INET as gid_t
        || setuid(0 as __uid_t) != -(1i32)
    {
        return failure(b"identity\0" as *const u8 as *const std::ffi::c_char);
    }
    if restrict_calls() != 0 {
        return failure(b"seccomp\0" as *const u8 as *const std::ffi::c_char);
    }
    if prctl(PR_GET_NO_NEW_PRIVS, 0i32, 0i32, 0i32, 0i32) != 1i32
        || prctl(PR_GET_SECCOMP) != 2i32
        || syscall(SYS_unshare as ::core::ffi::c_long, 0i32) != -(1i32) as ::core::ffi::c_long
        || *__errno_location() != EPERM
    {
        return failure(b"verify\0" as *const u8 as *const std::ffi::c_char);
    }
    clearenv();
    putenv(b"HOME=/home/kosurf\0" as *const u8 as *const std::ffi::c_char as *mut std::ffi::c_char);
    putenv(
        b"KOSURF_HOME=/home/kosurf\0" as *const u8 as *const std::ffi::c_char
            as *mut std::ffi::c_char,
    );
    putenv(
        b"XDG_RUNTIME_DIR=/tmp/run\0" as *const u8 as *const std::ffi::c_char
            as *mut std::ffi::c_char,
    );
    putenv(
        b"XDG_CACHE_HOME=/home/kosurf/cache\0" as *const u8 as *const std::ffi::c_char
            as *mut std::ffi::c_char,
    );
    putenv(
        b"XDG_DATA_HOME=/home/kosurf/data\0" as *const u8 as *const std::ffi::c_char
            as *mut std::ffi::c_char,
    );
    putenv(b"TMPDIR=/tmp\0" as *const u8 as *const std::ffi::c_char as *mut std::ffi::c_char);
    putenv(b"PATH=/usr/bin\0" as *const u8 as *const std::ffi::c_char as *mut std::ffi::c_char);
    putenv(b"LANG=C.UTF-8\0" as *const u8 as *const std::ffi::c_char as *mut std::ffi::c_char);
    putenv(
        b"GSETTINGS_BACKEND=memory\0" as *const u8 as *const std::ffi::c_char
            as *mut std::ffi::c_char,
    );
    let mut i_0: i32 = 0i32;
    while i_0 < nkept {
        putenv(kept[i_0 as usize]);
        i_0 += 1;
    }
    if mkdir(
        b"/tmp/run\0" as *const u8 as *const std::ffi::c_char,
        0o700 as __mode_t,
    ) != 0
        && *__errno_location() != EEXIST
    {
        return failure(b"runtime dir\0" as *const u8 as *const std::ffi::c_char);
    }
    fprintf(
        stderr,
        b"guard: uid=%u gid=%u groups=%u nnp=1 filter=verified\n\0" as *const u8
            as *const std::ffi::c_char,
        getuid(),
        getgid(),
        groups[0i32 as usize],
    );
    execl(
        b"/opt/kosurf/kosurf-wpe\0" as *const u8 as *const std::ffi::c_char,
        b"kosurf-wpe\0" as *const u8 as *const std::ffi::c_char,
        if argc > 2i32 {
            *argv.offset(2i32 as isize)
        } else {
            ::core::ptr::null_mut::<std::ffi::c_char>()
        },
        if argc > 3i32 {
            *argv.offset(3i32 as isize)
        } else {
            ::core::ptr::null_mut::<std::ffi::c_char>()
        },
        NULL,
    );
    return failure(b"exec\0" as *const u8 as *const std::ffi::c_char);
}
