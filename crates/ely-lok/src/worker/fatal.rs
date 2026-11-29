//! Fatal signals print the native stack first.

use std::ffi::{c_int, c_void};

unsafe extern "C" {
    fn backtrace(buffer: *mut *mut c_void, size: c_int) -> c_int;
    fn backtrace_symbols_fd(buffer: *const *mut c_void, size: c_int, fd: c_int);
}

/// Writes `text` to stderr; safe in a signal handler.
fn say(text: &str) {
    unsafe { libc::write(2, text.as_ptr().cast(), text.len()) };
}

extern "C" fn report(signal: c_int) {
    let mut frames = [std::ptr::null_mut(); ely_ipc::FRAMES];
    // Bounded by the relay's lines; a half line ends first.
    say("\n");
    say(ely_ipc::STACK_BEGINS);
    say("\n");
    unsafe {
        let count = backtrace(frames.as_mut_ptr(), frames.len() as c_int);
        backtrace_symbols_fd(frames.as_ptr(), count, 2);
    }
    say(ely_ipc::STACK_ENDS);
    say("\n");
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
}

/// Prints a stack for crash signals.
pub(super) fn watch() {
    for signal in [libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGABRT] {
        unsafe { libc::signal(signal, report as *const () as libc::sighandler_t) };
    }
}
