// [TAG: WINDOWS_WEBSERVER]
//! Native Windows HTTP server over Winsock.
//!
//! This is deliberately a kernel-TCP backend, not a port of smoltcp, AF_XDP
//! or DPDK. It preserves the observable HTTP response of the upstream PoC and
//! runs without a driver or elevated privileges. It is a functional Windows
//! backend, not a 10-million-connection performance claim.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\nok";
const BAD_REQUEST: &[u8] = b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const MAX_REQUEST_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub bind: SocketAddr,
    pub workers: usize,
    pub max_requests: Option<u64>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: "127.0.0.1:8080".parse().expect("valid default address"),
            workers: 4,
            max_requests: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServerReport {
    pub backend: &'static str,
    pub bound: SocketAddr,
    pub workers: usize,
    pub connections: u64,
    pub requests: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub elapsed_ms: u128,
}

pub trait HttpServer {
    fn name(&self) -> &'static str;
    fn serve(
        &self,
        config: ServerConfig,
        stop: Arc<AtomicBool>,
    ) -> Result<ServerReport, String>;
}

pub struct WinsockThreadPool;

impl HttpServer for WinsockThreadPool {
    fn name(&self) -> &'static str {
        "winsock-threadpool"
    }

    fn serve(
        &self,
        config: ServerConfig,
        stop: Arc<AtomicBool>,
    ) -> Result<ServerReport, String> {
        let listener = TcpListener::bind(config.bind)
            .map_err(|error| format!("bind {} failed: {error}", config.bind))?;
        serve_listener(listener, config, stop)
    }
}

#[derive(Default)]
struct Counters {
    connections: AtomicU64,
    requests: AtomicU64,
    bytes_in: AtomicU64,
    bytes_out: AtomicU64,
}

/// Bind and serve until `stop` is set or `max_requests` is reached.
pub fn serve(config: ServerConfig, stop: Arc<AtomicBool>) -> Result<ServerReport, String> {
    WinsockThreadPool.serve(config, stop)
}

/// Testable entry point for an already-bound listener (including port 0).
pub fn serve_listener(
    listener: TcpListener,
    config: ServerConfig,
    stop: Arc<AtomicBool>,
) -> Result<ServerReport, String> {
    if config.workers == 0 {
        return Err("workers must be greater than zero".into());
    }
    if config.max_requests == Some(0) {
        return Err("max_requests must be greater than zero when set".into());
    }

    let started = Instant::now();
    let bound = listener
        .local_addr()
        .map_err(|error| format!("local_addr failed: {error}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("set_nonblocking failed: {error}"))?;
    let listener = Arc::new(listener);
    let counters = Arc::new(Counters::default());
    let mut handles = Vec::with_capacity(config.workers);

    for index in 0..config.workers {
        let listener = Arc::clone(&listener);
        let counters = Arc::clone(&counters);
        let stop = Arc::clone(&stop);
        let handle = std::thread::Builder::new()
            .name(format!("ai10m-http-{index}"))
            .spawn(move || worker(listener, counters, stop))
            .map_err(|error| format!("spawn HTTP worker failed: {error}"))?;
        handles.push(handle);
    }

    if let Some(max_requests) = config.max_requests {
        while counters.requests.load(Ordering::Acquire) < max_requests
            && !stop.load(Ordering::Acquire)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        stop.store(true, Ordering::Release);
    } else {
        while !stop.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    for handle in handles {
        handle
            .join()
            .map_err(|_| "an HTTP worker panicked".to_string())?;
    }

    Ok(ServerReport {
        backend: "winsock-threadpool",
        bound,
        workers: config.workers,
        connections: counters.connections.load(Ordering::Relaxed),
        requests: counters.requests.load(Ordering::Relaxed),
        bytes_in: counters.bytes_in.load(Ordering::Relaxed),
        bytes_out: counters.bytes_out.load(Ordering::Relaxed),
        elapsed_ms: started.elapsed().as_millis(),
    })
}

fn worker(listener: Arc<TcpListener>, counters: Arc<Counters>, stop: Arc<AtomicBool>) {
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                counters.connections.fetch_add(1, Ordering::Relaxed);
                match handle_connection(stream) {
                    Ok((bytes_in, bytes_out)) => {
                        counters.bytes_in.fetch_add(bytes_in, Ordering::Relaxed);
                        counters.bytes_out.fetch_add(bytes_out, Ordering::Relaxed);
                        counters.requests.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(error) => eprintln!("connection error: {error}"),
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(1));
            }
            Err(error) => {
                eprintln!("accept error: {error}");
                break;
            }
        }
    }
}

fn handle_connection(mut stream: TcpStream) -> io::Result<(u64, u64)> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut request = Vec::with_capacity(1024);
    let mut buffer = [0u8; 4096];

    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                request.extend_from_slice(&buffer[..count]);
                if request.len() > MAX_REQUEST_BYTES
                    || request.windows(4).any(|window| window == b"\r\n\r\n")
                {
                    break;
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                break;
            }
            Err(error) => return Err(error),
        }
    }

    let response = response_for(&request);
    stream.write_all(response)?;
    stream.flush()?;
    Ok((request.len() as u64, response.len() as u64))
}

fn response_for(request: &[u8]) -> &'static [u8] {
    if request.starts_with(b"GET ") || request.starts_with(b"HEAD ") {
        OK
    } else {
        BAD_REQUEST
    }
}
