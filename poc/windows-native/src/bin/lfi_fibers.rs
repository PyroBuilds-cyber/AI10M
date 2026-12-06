// [TAG: WINDOWS_LFI_BIN]
use ai10m_windows::{fibers, platform};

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
        println!("usage: lfi-fibers [--fibers N] [--rounds N] [--stack-bytes N]");
        return;
    }
    let version = platform::version().unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let fibers = number(&args, "--fibers", 10_000usize).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let rounds = number(&args, "--rounds", 4u64).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let stack_bytes = number(&args, "--stack-bytes", 64 * 1024usize).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });

    let report = fibers::run(fibers, rounds, stack_bytes).unwrap_or_else(|error| {
        eprintln!("fiber runtime failed: {error}");
        std::process::exit(1);
    });
    println!(
        "backend=windows-fibers os=\"{version}\" fibers={} rounds={} switches={} work={} reserved_stack_mib={:.1} elapsed_ms={}",
        report.fibers,
        report.rounds,
        report.switches,
        report.total_work,
        report.reserved_stack_bytes as f64 / (1024.0 * 1024.0),
        report.elapsed_ms
    );
}
