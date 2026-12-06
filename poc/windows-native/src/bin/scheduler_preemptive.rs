// [TAG: WINDOWS_SCHEDULER_BIN]
use ai10m_windows::{platform, scheduler};

fn value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == flag)
        .map(|pair| pair[1].clone())
}

fn number<T: std::str::FromStr>(args: &[String], flag: &str, default: T) -> Result<T, String> {
    match value(args, flag) {
        Some(raw) => raw
            .parse()
            .map_err(|_| format!("invalid value for {flag}: {raw}")),
        None => Ok(default),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("usage: scheduler-preemptive [--threads N] [--duration-ms N] [--quantum-ms N]");
        return;
    }
    let version = platform::version().unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let threads = number(&args, "--threads", 5usize).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let duration_ms = number(&args, "--duration-ms", 250u64).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let quantum_ms = number(&args, "--quantum-ms", 2u64).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });

    let report = scheduler::run(threads, duration_ms, quantum_ms).unwrap_or_else(|error| {
        eprintln!("scheduler failed: {error}");
        std::process::exit(1);
    });
    println!(
        "backend=windows-preemptive os=\"{version}\" threads={} quantum_ms={} switches={} total_work={} min_work={} elapsed_ms={}",
        report.threads,
        report.quantum_ms,
        report.context_switches,
        report.total_work,
        report.min_work,
        report.elapsed_ms
    );
}
