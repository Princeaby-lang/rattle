// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The process-level system calls that std does not offer safely: an exit status in place of an abort where memory runs out
//! ([`exit_where_memory_ran_out`]), no huge pages ([`no_huge_pages`]), an exit that runs nothing more ([`exit_now`]), two
//! questions about processes, and on macOS the load commands of the running executable (`own_load_commands`). Each unsafe block carries its safety argument; nothing here touches antt's own data.
#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

/// End this process NOW with `code`: no destructors, no atexit handlers, no flushing beyond what
/// the caller did. For a thread that must end the whole process (the watcher of what the process holds).
pub fn exit_now(code: u8) -> ! {
    // SAFETY: _exit never returns and touches no Rust state.
    unsafe { libc::_exit(i32::from(code)) }
}

/// Install `handler` for `sig` (SIG_IGN, SIG_DFL or a function), asserting in debug builds that the
/// kernel accepted it.
#[cfg(unix)]
fn set_signal(sig: libc::c_int, handler: libc::sighandler_t) {
    // SAFETY: signal(2) with a valid disposition; installing one has no memory preconditions
    // (what a HANDLER may do is argued where the handler is defined).
    let previous = unsafe { libc::signal(sig, handler) };
    debug_assert_ne!(previous, libc::SIG_ERR, "signal({sig}) refused");
}

/// From now on, a thread that aborts the process while its `errno` says "out of memory" writes `says` to standard error
/// and ends the process with status `code`, where the process would die of SIGABRT (a shell shows that as 134).
///
/// Where code that cannot go on without memory is refused it (a `Vec` that grows, a `Box`, a `String`), Rust prints
/// "memory allocation of N bytes failed" and aborts. Stable Rust offers no hook there, so the abort's signal is caught.
/// `abort(3)` raises it on the thread that calls it. What tells this abort from another is that thread's `errno`: the
/// system call that refused the allocator memory left ENOMEM there, and between the refusal and the abort Rust as a
/// rule only writes its line. To look at each allocation's result instead can be made exact, and was measured: about one
/// instruction in a hundred more, in every run.
///
/// Any other abort kills the process by the signal, as before: a bug in the program, a SIGABRT sent from outside.
///
/// The test is not exact, either way. It can miss: if Rust's line cannot be written (standard error is closed, or its
/// reader has gone), or Rust prints a backtrace after it (RUST_BACKTRACE is set), or the allocator refuses a size without asking the system, `errno` says something else, and the
/// process dies of the signal as before. And it can take too much: `errno` keeps its value until something else on the
/// thread sets it, so an abort after a refusal that the thread recovered from (a `try_reserve` that failed) is taken
/// for want of memory if nothing has set it in between. Rust's own line above `says`, or its absence, still tells the
/// two apart.
///
/// Forked children inherit the handler, and the forking thread's `errno`. Call it once; a second call changes nothing.
///
/// On Windows it does nothing: Rust aborts there with `__fastfail`, which raises no signal a handler could catch, so
/// the process ends with the fast-fail status as before.
pub fn exit_where_memory_ran_out(code: u8, says: &'static str) {
    #[cfg(unix)]
    on_unix(code, says);
    #[cfg(not(unix))]
    let _ = (code, says);
}

#[cfg(unix)]
fn on_unix(code: u8, says: &'static str) {
    static ENDS: std::sync::OnceLock<(u8, &'static str)> = std::sync::OnceLock::new();
    if ENDS.set((code, says)).is_err() {
        return;
    }
    extern "C" fn on_abort(_: libc::c_int) {
        // (it reads the calling thread's errno and allocates nothing)
        let refused = std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOMEM);
        if refused && let Some((code, says)) = ENDS.get() {
            // SAFETY: write and _exit are async-signal-safe (OnceLock::get is an acquire load of an initialized
            // cell); `says` is a static string, read for its own length; _exit never returns.
            unsafe {
                libc::write(2, says.as_ptr().cast(), says.len());
                libc::_exit(i32::from(*code));
            }
        }
        // SAFETY: signal and raise are async-signal-safe. The signal takes its default course.
        unsafe {
            libc::signal(libc::SIGABRT, libc::SIG_DFL);
            libc::raise(libc::SIGABRT);
        }
    }
    set_signal(
        libc::SIGABRT,
        on_abort as extern "C" fn(libc::c_int) as libc::sighandler_t,
    );
}

/// From now on the system gives this process no transparent huge pages, even where its allocator asks for them.
/// Children inherit this. Where the system refuses the call, or is not Linux, nothing changes.
pub fn no_huge_pages() {
    #[cfg(target_os = "linux")]
    {
        let (on, unused): (libc::c_ulong, libc::c_ulong) = (1, 0);
        // SAFETY: the call takes and returns plain numbers and touches no memory of ours.
        unsafe { libc::prctl(libc::PR_SET_THP_DISABLE, on, unused, unused, unused) };
    }
}

/// Whether another process group is in the foreground of standard error's terminal. Windows has
/// no process groups in a terminal's foreground: there it is always `false`.
#[cfg(unix)]
pub fn is_a_background_job() -> bool {
    // SAFETY: both calls take and return plain numbers and touch no memory of ours.
    let (in_front, own) = unsafe { (libc::tcgetpgrp(libc::STDERR_FILENO), libc::getpgrp()) };
    in_front != -1 && in_front != own
}

/// See the unix one: Windows has no foreground process group.
#[cfg(not(unix))]
pub fn is_a_background_job() -> bool {
    false
}

/// Whether a process with this id exists right now (`kill(pid, 0)`: no signal is sent). A process
/// of another user's counts as existing (EPERM).
#[cfg(unix)]
pub fn pid_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    // SAFETY: kill with signal 0 performs only the existence and permission check.
    let r = unsafe { libc::kill(pid, 0) };
    r == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Whether a process with this id exists and has not exited. A process the caller may not open
/// counts as existing (ERROR_ACCESS_DENIED), as EPERM does on unix.
#[cfg(windows)]
pub fn pid_alive(pid: u32) -> bool {
    use std::ffi::c_void;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const ERROR_ACCESS_DENIED: i32 = 5;
    const STILL_ACTIVE: u32 = 259;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn GetExitCodeProcess(process: *mut c_void, code: *mut u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    if pid == 0 {
        return false;
    }
    // SAFETY: OpenProcess takes plain numbers and returns a handle we own, or null.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return std::io::Error::last_os_error().raw_os_error() == Some(ERROR_ACCESS_DENIED);
    }
    let mut code = 0u32;
    // SAFETY: `process` is the open handle above, `code` a valid place for the exit code; the
    // handle is closed once, here.
    unsafe {
        let ok = GetExitCodeProcess(process, &mut code) != 0;
        CloseHandle(process);
        ok && code == STILL_ACTIVE
    }
}

/// The load commands of the running executable, as the loader mapped them into this process: the
/// bytes after the 64-bit Mach-O header, `sizeofcmds` long. They are the ones of the file that was
/// started, even if a rebuild has since put another file at its path. `None` where the loader gives
/// no header, or one that is not a 64-bit program's.
#[cfg(target_os = "macos")]
pub fn own_load_commands() -> Option<&'static [u8]> {
    // (libc's binding of this call is deprecated in favor of the crate mach2; one declaration
    // here costs less than a dependency)
    unsafe extern "C" {
        /// dyld's header of loaded image `index`, or null: `<mach-o/dyld.h>`.
        fn _dyld_get_image_header(index: u32) -> *const u8;
    }
    // MH_MAGIC_64: a 64-bit header, in this machine's byte order; MH_EXECUTE: a program, not a
    // library; and the 64-bit header's length
    const MAGIC_64: u32 = 0xfeed_facf;
    const EXECUTE: u32 = 2;
    const HEADER_64: usize = 32;
    // SAFETY: the call takes a number and returns a pointer that the loader owns, or null. Image 0
    // is the main executable.
    let header = unsafe { _dyld_get_image_header(0) };
    if header.is_null() {
        return None;
    }
    // SAFETY: a non-null result points at a mapped Mach-O header, at least 28 bytes, aligned to
    // 4. Its first field is `magic`, `filetype` is at byte 12 and `sizeofcmds` at byte 20, in the
    // 32-bit and the 64-bit header alike.
    let (magic, kind, size) = unsafe {
        (
            header.cast::<u32>().read(),
            header.add(12).cast::<u32>().read(),
            header.add(20).cast::<u32>().read(),
        )
    };
    // (image 0 is the main executable in every dyld; this makes it a check, not an assumption)
    if magic != MAGIC_64 || kind != EXECUTE {
        return None;
    }
    // SAFETY: in a 64-bit image the load commands follow the 32-byte header directly, `sizeofcmds`
    // bytes in all, and the linker maps them with the header in the first segment. The main
    // executable is never unloaded, and nothing writes to that segment, so the bytes are there,
    // unchanged, for the rest of the process.
    Some(unsafe { std::slice::from_raw_parts(header.add(HEADER_64), size as usize) })
}

/// `len` bytes of the running executable, `at` bytes from where the loader mapped it into this process. They are the ones
/// of the file that was started, even if a rebuild has since put another file at its path. `None` if not all of them are there.
#[cfg(windows)]
pub fn own_image(at: u32, len: usize) -> Option<Vec<u8>> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *const c_void;
        fn GetCurrentProcess() -> *mut c_void;
        fn ReadProcessMemory(
            process: *mut c_void,
            from: *const c_void,
            to: *mut c_void,
            len: usize,
            read: *mut usize,
        ) -> i32;
    }
    // SAFETY: with no name it gives the address of the program's own image, and counts no use of it.
    let base = unsafe { GetModuleHandleW(std::ptr::null()) };
    if base.is_null() {
        return None;
    }
    let (mut bytes, mut read) = (vec![0; len], 0);
    // SAFETY: the system copies `len` bytes into `bytes`, which has so many, and fails where the source cannot be read.
    let done = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            base.wrapping_byte_add(at as usize),
            bytes.as_mut_ptr().cast(),
            len,
            &mut read,
        )
    };
    (done != 0 && read == len).then_some(bytes)
}
