//! Fatal signals print the native stack first.

use std::ffi::{c_int, c_void};

unsafe extern "C" {
    fn backtrace(buffer: *mut *mut c_void, size: c_int) -> c_int;
    fn backtrace_symbols_fd(buffer: *const *mut c_void, size: c_int, fd: c_int);
}

/// Writes `text` to `fd` in one call; safe in a signal handler.
fn say(fd: c_int, text: &str) {
    unsafe { libc::write(fd, text.as_ptr().cast(), text.len()) };
}

extern "C" fn report(signal: c_int) {
    let mut frames = [std::ptr::null_mut(); ely_ipc::FRAMES];
    // One write each, so no other thread's output splits them.
    say(2, ely_ipc::STACK_BEGINS);
    unsafe {
        let count = backtrace(frames.as_mut_ptr(), frames.len() as c_int);
        backtrace_symbols_fd(frames.as_ptr(), count, 2);
    }
    say(2, ely_ipc::STACK_ENDS);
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

#[cfg(test)]
mod tests {
    use std::io::Read as _;
    use std::os::fd::FromRawFd as _;

    #[test]
    fn a_bound_stays_whole_among_other_threads_writes() {
        let mut fds = [0; 2];
        assert_eq!(unsafe { libc::pipe(fds.as_mut_ptr()) }, 0, "{}", std::io::Error::last_os_error());
        let (read, write) = (fds[0], fds[1]);
        let reader = std::thread::spawn(move || {
            let mut text = String::new();
            unsafe { std::fs::File::from_raw_fd(read) }.read_to_string(&mut text).expect("reads");
            text
        });
        // Half lines from other threads, the bounds among them.
        let writers: Vec<_> = (0..8)
            .map(|at| std::thread::spawn(move || (0..200).for_each(|_| super::say(write, if at == 0 { ely_ipc::STACK_BEGINS } else { "noise " }))))
            .collect();
        writers.into_iter().for_each(|writer| writer.join().expect("writes"));
        unsafe { libc::close(write) };
        let text = reader.join().expect("read");
        let whole = text.lines().filter(|line| *line == ely_ipc::STACK_BEGINS.trim()).count();
        assert_eq!(whole, 200, "every bound is its own line");
    }
}