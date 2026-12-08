//! SigmaOS-serenityos-kernel — Linux kernel ABI/compat audit.
//!
//! Inspired by SerenityOS's Linux compatibility goals: parses
//! uname/osrelease, the asm/unistd_*.h syscall tables, and kernel
//! config to report which syscall ABI surface the kernel exposes.

use std::collections::BTreeMap;
use std::path::Path;

/// uname fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Uname {
    pub sysname: String,
    pub nodename: String,
    pub release: String,
    pub version: String,
    pub machine: String,
}

/// Parse `uname -a`-style or /proc/sys/kernel/{ostype,hostname,osrelease,version}.
pub fn parse_uname(text: &str) -> Option<Uname> {
    // "Linux host 7.0.0-43-generic #43-Ubuntu SMP ... x86_64 GNU/Linux"
    let t: Vec<&str> = text.split_whitespace().collect();
    if t.len() < 5 || t[0] != "Linux" {
        return None;
    }
    Some(Uname {
        sysname: t[0].to_string(),
        nodename: t[1].to_string(),
        release: t[2].to_string(),
        version: t[3].to_string(),
        machine: t
            .iter()
            .rev()
            .find(|w| {
                w.contains("x86") || w.contains("aarch") || w.contains("arm") || **w == "i686"
            })
            .unwrap_or(&"")
            .to_string(),
    })
}

/// Parse `#define __NR_name N` lines from an asm/unistd header.
pub fn parse_syscalls(text: &str) -> BTreeMap<String, i64> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("#define __NR_") {
            if let Some((name, num)) = rest.split_once(' ') {
                let n = num.trim().parse::<i64>().ok().or_else(|| {
                    // x32 ABI: (__X32_SYSCALL_BIT + N) — take N
                    num.rsplit('+')
                        .next()?
                        .trim_end_matches(')')
                        .trim()
                        .parse()
                        .ok()
                });
                if let Some(n) = n {
                    m.insert(name.trim().to_string(), n);
                }
            }
        }
    }
    m
}

/// ABI flavor from header filename.
pub fn abi_of(path: &Path) -> Option<&'static str> {
    let n = path.file_name()?.to_string_lossy();
    if n.contains("x32") {
        Some("x32")
    } else if n.contains("32") {
        Some("i386")
    } else if n.contains("64") {
        Some("x86_64")
    } else if n.contains("aarch64") {
        Some("aarch64")
    } else if n.contains("arm") {
        Some("arm")
    } else {
        None
    }
}

/// Required-for-compat syscall groups (SerenityOS Linux-compat needs).
pub const REQUIRED: &[&str] = &[
    "read",
    "write",
    "open",
    "close",
    "stat",
    "fstat",
    "lstat",
    "poll",
    "lseek",
    "mmap",
    "mprotect",
    "munmap",
    "brk",
    "rt_sigaction",
    "rt_sigprocmask",
    "ioctl",
    "pread64",
    "pwrite64",
    "readv",
    "writev",
    "access",
    "pipe",
    "select",
    "sched_yield",
    "mremap",
    "msync",
    "mincore",
    "madvise",
    "shmget",
    "dup",
    "dup2",
    "pause",
    "nanosleep",
    "getitimer",
    "alarm",
    "setitimer",
    "getpid",
    "sendfile",
    "socket",
    "connect",
    "accept",
    "sendto",
    "recvfrom",
    "sendmsg",
    "recvmsg",
    "shutdown",
    "bind",
    "listen",
    "getsockname",
    "getpeername",
    "socketpair",
    "setsockopt",
    "getsockopt",
    "clone",
    "fork",
    "vfork",
    "execve",
    "exit",
    "wait4",
    "kill",
    "uname",
    "fcntl",
    "flock",
    "fsync",
    "fdatasync",
    "truncate",
    "ftruncate",
    "getdents",
    "getcwd",
    "chdir",
    "fchdir",
    "rename",
    "mkdir",
    "rmdir",
    "creat",
    "link",
    "unlink",
    "symlink",
    "readlink",
    "chmod",
    "fchmod",
    "chown",
    "fchown",
    "lchown",
    "umask",
    "gettimeofday",
    "getrlimit",
    "getrusage",
    "sysinfo",
    "times",
    "ptrace",
    "getuid",
    "syslog",
    "getgid",
    "setuid",
    "setgid",
    "geteuid",
    "getegid",
    "setpgid",
    "getppid",
    "getpgrp",
    "setsid",
    "setreuid",
    "setregid",
    "getgroups",
    "setgroups",
    "setresuid",
    "getresuid",
    "setresgid",
    "getresgid",
    "getpgid",
    "setfsuid",
    "setfsgid",
    "getsid",
    "capget",
    "capset",
    "rt_sigpending",
    "rt_sigtimedwait",
    "rt_sigqueueinfo",
    "rt_sigsuspend",
    "sigaltstack",
    "utime",
    "mknod",
    "uselib",
    "personality",
    "ustat",
    "statfs",
    "fstatfs",
    "sysfs",
    "getpriority",
    "setpriority",
    "sched_setparam",
    "sched_getparam",
    "sched_setscheduler",
    "sched_getscheduler",
    "sched_get_priority_max",
    "sched_get_priority_min",
    "sched_rr_get_interval",
    "mlock",
    "munlock",
    "mlockall",
    "munlockall",
    "vhangup",
    "modify_ldt",
    "pivot_root",
    "_sysctl",
    "prctl",
    "arch_prctl",
    "adjtimex",
    "setrlimit",
    "chroot",
    "sync",
    "acct",
    "settimeofday",
    "mount",
    "umount2",
    "swapon",
    "swapoff",
    "reboot",
    "sethostname",
    "setdomainname",
    "iopl",
    "ioperm",
    "create_module",
    "init_module",
    "delete_module",
    "get_kernel_syms",
    "query_module",
    "quotactl",
    "nfsservctl",
    "getpmsg",
    "putpmsg",
    "afs_syscall",
    "tuxcall",
    "security",
    "gettid",
    "readahead",
    "setxattr",
    "lsetxattr",
    "fsetxattr",
    "getxattr",
    "lgetxattr",
    "fgetxattr",
    "listxattr",
    "llistxattr",
    "flistxattr",
    "removexattr",
    "lremovexattr",
    "fremovexattr",
    "tkill",
    "time",
    "futex",
    "sched_setaffinity",
    "sched_getaffinity",
    "set_thread_area",
    "io_setup",
    "io_destroy",
    "io_getevents",
    "io_submit",
    "io_cancel",
    "get_thread_area",
    "lookup_dcookie",
    "epoll_create",
    "epoll_ctl_old",
    "epoll_wait_old",
    "remap_file_pages",
    "getdents64",
    "set_tid_address",
    "restart_syscall",
    "semtimedop",
    "fadvise64",
    "timer_create",
    "timer_settime",
    "timer_gettime",
    "timer_getoverrun",
    "timer_delete",
    "clock_settime",
    "clock_gettime",
    "clock_getres",
    "clock_nanosleep",
    "exit_group",
    "epoll_wait",
    "epoll_ctl",
    "tgkill",
    "utimes",
    "vserver",
    "mbind",
    "set_mempolicy",
    "get_mempolicy",
    "mq_open",
    "mq_unlink",
    "mq_timedsend",
    "mq_timedreceive",
    "mq_notify",
    "mq_getsetattr",
    "kexec_load",
    "waitid",
    "add_key",
    "request_key",
    "keyctl",
    "ioprio_set",
    "ioprio_get",
    "inotify_init",
    "inotify_add_watch",
    "inotify_rm_watch",
    "migrate_pages",
    "openat",
    "mkdirat",
    "mknodat",
    "fchownat",
    "futimesat",
    "newfstatat",
    "unlinkat",
    "renameat",
    "linkat",
    "symlinkat",
    "readlinkat",
    "fchmodat",
    "faccessat",
    "pselect6",
    "ppoll",
    "unshare",
    "set_robust_list",
    "get_robust_list",
    "splice",
    "tee",
    "sync_file_range",
    "vmsplice",
    "move_pages",
    "utimensat",
    "epoll_pwait",
    "signalfd",
    "timerfd_create",
    "eventfd",
    "fallocate",
    "timerfd_settime",
    "timerfd_gettime",
    "accept4",
    "signalfd4",
    "eventfd2",
    "epoll_create1",
    "dup3",
    "pipe2",
    "inotify_init1",
    "preadv",
    "pwritev",
    "rt_tgsigqueueinfo",
    "perf_event_open",
    "recvmmsg",
    "fanotify_init",
    "fanotify_mark",
    "prlimit64",
    "name_to_handle_at",
    "open_by_handle_at",
    "clock_adjtime",
    "syncfs",
    "sendmmsg",
    "setns",
    "getcpu",
    "process_vm_readv",
    "process_vm_writev",
    "kcmp",
    "finit_module",
    "sched_setattr",
    "sched_getattr",
    "renameat2",
    "seccomp",
    "getrandom",
    "memfd_create",
    "kexec_file_load",
    "bpf",
    "execveat",
    "userfaultfd",
    "membarrier",
    "mlock2",
    "copy_file_range",
    "preadv2",
    "pwritev2",
    "pkey_mprotect",
    "pkey_alloc",
    "pkey_free",
    "statx",
    "io_pgetevents",
    "rseq",
];

/// Coverage of REQUIRED syscalls present in a parsed table.
pub fn coverage(table: &BTreeMap<String, i64>) -> (usize, Vec<String>) {
    let mut missing = Vec::new();
    for r in REQUIRED {
        if !table.contains_key(*r) {
            missing.push((*r).to_string());
        }
    }
    (REQUIRED.len() - missing.len(), missing)
}

/// Scan a root for unistd headers and build per-ABI coverage.
pub fn audit(root: &Path) -> Vec<(String, usize, usize, Vec<String>)> {
    let mut out = Vec::new();
    for dir in [
        "usr/include/x86_64-linux-gnu/asm",
        "usr/include/asm-generic",
    ] {
        let d = root.join(dir);
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !(n.starts_with("unistd") && n.ends_with(".h")) {
                continue;
            }
            let Some(abi) = abi_of(&e.path()) else {
                continue;
            };
            if let Ok(t) = std::fs::read_to_string(e.path()) {
                let tbl = parse_syscalls(&t);
                let (have, missing) = coverage(&tbl);
                out.push((format!("{abi} ({n})"), have, REQUIRED.len(), missing));
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uname_parse() {
        let u = parse_uname("Linux host 6.1.0 #1 SMP PREEMPT x86_64 GNU/Linux").unwrap();
        assert_eq!(u.release, "6.1.0");
        assert_eq!(u.machine, "x86_64");
    }

    #[test]
    fn syscall_parse() {
        let t = parse_syscalls(
            "#define __NR_read 0\n#define __NR_write 1\n// comment\n#define __NR_open 2\n",
        );
        assert_eq!(t["read"], 0);
        assert_eq!(t["open"], 2);
        assert_eq!(t.len(), 3);
    }

    #[test]
    fn abi_detect() {
        assert_eq!(abi_of(Path::new("unistd_64.h")), Some("x86_64"));
        assert_eq!(abi_of(Path::new("unistd_32.h")), Some("i386"));
        assert_eq!(abi_of(Path::new("unistd_x32.h")), Some("x32"));
    }

    #[test]
    fn coverage_partial() {
        let mut t = BTreeMap::new();
        t.insert("read".into(), 0);
        t.insert("write".into(), 1);
        let (have, missing) = coverage(&t);
        assert_eq!(have, 2);
        assert!(missing.contains(&"open".to_string()));
    }
}
