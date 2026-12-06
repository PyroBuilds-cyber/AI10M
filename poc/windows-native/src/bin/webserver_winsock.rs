// [TAG: WINDOWS_WEBSERVER_BIN]
use ai10m_windows::platform;
use ai10m_windows::webserver::{serve_listener, ServerConfig};
use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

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
        println!("usage: webserver-winsock [--bind ADDR] [--workers N] [--requests N]");
        return;
    }
    let version = platform::version().unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let bind = value(&args, "--bind").unwrap_or_else(|| "127.0.0.1:8080".to_string());
    let bind: SocketAddr = bind.parse().unwrap_or_else(|error| {
        eprintln!("invalid --bind address: {error}");
        std::process::exit(2);
    });
    let workers = number(&args, "--workers", 4usize).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let max_requests = number(&args, "--requests", 0u64).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let max_requests = (max_requests > 0).then_some(max_requests);

    let listener = TcpListener::bind(bind).unwrap_or_else(|error| {
        eprintln!("bind {bind} failed: {error}");
        std::process::exit(1);
    });
    let bound = listener.local_addr().unwrap_or(bind);
    println!("backend=winsock-threadpool os=\"{version}\" bound={bound} workers={workers}");

    let config = ServerConfig {
        bind,
        workers,
        max_requests,
    };
    let report = serve_listener(listener, config, Arc::new(AtomicBool::new(false))).unwrap_or_else(
        |error| {
            eprintln!("webserver failed: {error}");
            std::process::exit(1);
        },
    );
    println!(
        "requests={} failed_requests={} connections={} bytes_in={} bytes_out={} elapsed_ms={}",
        report.requests,
        report.failed_requests,
        report.connections,
        report.bytes_in,
        report.bytes_out,
        report.elapsed_ms
    );
}
