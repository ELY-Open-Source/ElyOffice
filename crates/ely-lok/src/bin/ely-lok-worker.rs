use std::io;

fn main() {
    if let Err(error) = ely_ipc::log_records() {
        eprintln!("lok-worker: no log: {error}");
        std::process::exit(2);
    }
    let args: Vec<String> = std::env::args().collect();
    let Some(((install, profile), endpoint)) = args.get(1).zip(args.get(2)).zip(args.get(3)) else {
        log::error!(
            "usage: ely-lok-worker <install-path> <profile-dir> <endpoint> [--idle <name>] [--dev]"
        );
        std::process::exit(2);
    };
    let idle = match args.iter().position(|arg| arg == "--idle") {
        Some(at) => match args.get(at + 1) {
            Some(name) => Some(name.as_str()),
            None => {
                log::error!("lok-worker: --idle needs a name");
                std::process::exit(2);
            }
        },
        None => None,
    };
    let ran =
        ely_lok::worker_endpoint(install, profile, endpoint, idle).and_then(|(input, output)| {
            ely_lok::worker_run(install, profile, input, io::BufWriter::new(output))
        });
    if let Err(error) = ran {
        // A record, so the app's relay passes it on.
        log::error!("lok-worker: {error}");
        ely_lok::drain_log();
        std::process::exit(ely_lok::exit_code(&error));
    }
}
