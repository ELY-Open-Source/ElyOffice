//! Fatal signals write the native stack to its own file.

use std::{
    ffi::{c_int, c_void},
    os::fd::IntoRawFd as _,
    path::Path,
    sync::atomic::{AtomicI32, Ordering},
};

unsafe extern "C" {
    fn backtrace(buffer: *mut *mut c_void, size: c_int) -> c_int;
    fn backtrace_symbols_fd(buffer: *const *mut c_void, size: c_int, fd: c_int);
}

/// The stack file, opened before any crash; -1 without one.
static STACK: AtomicI32 = AtomicI32::new(-1);

extern "C" fn report(signal: c_int) {
    let mut frames = [std::ptr::null_mut(); 64];
    // Apart from stderr: no other thread's output mixes in.
    let fd = STACK.load(Ordering::Relaxed);
    unsafe {
        if fd >= 0 {
            let count = backtrace(frames.as_mut_ptr(), frames.len() as c_int);
            backtrace_symbols_fd(frames.as_ptr(), count, fd);
        }
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
}

/// Opens the stack file in `profile` and watches crash signals.
pub(super) fn watch(profile: &Path) {
    let path = profile.join(crate::ipc::NATIVE_STACK);
    match std::fs::File::create(&path) {
        Ok(file) => STACK.store(file.into_raw_fd(), Ordering::Relaxed),
        Err(error) => log::warn!("lok-worker: no stack file, crashes lose their stack: {error}"),
    }
    for signal in [libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGABRT] {
        unsafe { libc::signal(signal, report as *const () as libc::sighandler_t) };
    }
}
