// [TAG: WINDOWS_WEBSERVER]
// Provenance: branch-introduced Winsock HTTP backend, informed by the Agentic
// Brain decision "Windows native port architecture" (mem-6bd854899703933e).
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
const HEAD_OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n";
const BAD_REQUEST: &[u8] =
    b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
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
    pub failed_requests: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub elapsed_ms: u128,
}

#[derive(Default)]
struct Counters {
    connections: AtomicU64,
    admitted: AtomicU64,
    finished: AtomicU64,
    requests: AtomicU64,
    failed_requests: AtomicU64,
    worker_errors: AtomicU64,
    panics: AtomicU64,
    bytes_in: AtomicU64,
    bytes_out: AtomicU64,
}

impl Counters {
    /// Reserve a request slot before reading a socket. This is the admission
    /// point that makes `max_requests` a hard cap even with several workers.
    fn admit(&self, max_requests: Option<u64>) -> bool {
        let Some(limit) = max_requests else {
            self.admitted.fetch_add(1, Ordering::Relaxed);
            return true;
        };
        let mut current = self.admitted.load(Ordering::Acquire);
        loop {
            if current >= limit {
                return false;
            }
            match self.admitted.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(observed) => current = observed,
            }
        }
    }
}

/// Bind and serve until `stop` is set or `max_requests` is reached.
pub fn serve(config: ServerConfig, stop: Arc<AtomicBool>) -> Result<ServerReport, String> {
    let listener = TcpListener::bind(config.bind)
        .map_err(|error| format!("bind {} failed: {error}", config.bind))?;
    serve_listener(listener, config, stop)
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
    if config.bind.port() != 0 && config.bind != bound {
        return Err(format!(
            "listener is bound to {bound}, but config.bind is {}",
            config.bind
        ));
    }
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("set_nonblocking failed: {error}"))?;
    let listener = Arc::new(listener);
    let counters = Arc::new(Counters::default());
    let mut handles: Vec<std::thread::JoinHandle<()>> = Vec::with_capacity(config.workers);

    for index in 0..config.workers {
        let listener = Arc::clone(&listener);
        let counters = Arc::clone(&counters);
        let worker_stop = Arc::clone(&stop);
        let handle = match std::thread::Builder::new()
            .name(format!("ai10m-http-{index}"))
            .spawn(move || worker(listener, counters, worker_stop, config.max_requests))
        {
            Ok(handle) => handle,
            Err(error) => {
                stop.store(true, Ordering::Release);
                for handle in handles {
                    let _ = handle.join();
                }
                return Err(format!("spawn HTTP worker failed: {error}"));
            }
        };
        handles.push(handle);
    }

    if let Some(max_requests) = config.max_requests {
        // `finished`, not `requests`, because an admitted connection that
        // resets before a response must still resolve its budget slot.
        while counters.finished.load(Ordering::Acquire) < max_requests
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

    let mut thread_failed = false;
    for handle in handles {
        if handle.join().is_err() {
            // Defensive: the guarded worker should catch a normal panic. If a
            // thread still terminates abnormally, do not report a clean run.
            stop.store(true, Ordering::Release);
            thread_failed = true;
        }
    }
    if thread_failed {
        return Err("an HTTP worker thread terminated unexpectedly".to_string());
    }
    let worker_errors = counters.worker_errors.load(Ordering::Acquire);
    if worker_errors != 0 {
        return Err(format!(
            "{worker_errors} HTTP worker(s) stopped on accept errors"
        ));
    }
    let panics = counters.panics.load(Ordering::Acquire);
    if panics != 0 {
        return Err(format!("{panics} HTTP worker(s) panicked"));
    }

    Ok(ServerReport {
        backend: "winsock-threadpool",
        bound,
        workers: config.workers,
        connections: counters.connections.load(Ordering::Relaxed),
        requests: counters.requests.load(Ordering::Relaxed),
        failed_requests: counters.failed_requests.load(Ordering::Relaxed),
        bytes_in: counters.bytes_in.load(Ordering::Relaxed),
        bytes_out: counters.bytes_out.load(Ordering::Relaxed),
        elapsed_ms: started.elapsed().as_millis(),
    })
}

/// Resolve one admitted request slot even if `handle_connection` unwinds.
/// This is the finite-run liveness guard: `finished` must advance on every
/// path, not only after a successful `handle_connection` return.
struct AdmissionGuard<'a> {
    counters: &'a Counters,
}

impl Drop for AdmissionGuard<'_> {
    fn drop(&mut self) {
        self.counters.finished.fetch_add(1, Ordering::Relaxed);
    }
}

fn worker(
    listener: Arc<TcpListener>,
    counters: Arc<Counters>,
    stop: Arc<AtomicBool>,
    max_requests: Option<u64>,
) {
    let worker_counters = Arc::clone(&counters);
    let worker_stop = Arc::clone(&stop);
    run_guarded_worker(counters, stop, move || {
        worker_loop(listener, worker_counters, worker_stop, max_requests)
    });
}

/// Run a worker body behind a panic boundary. The profile uses unwinding, so
/// this branch is reachable in release builds as well as tests. A panic must
/// signal the pool and be reported, not leave a finite run waiting forever.
fn run_guarded_worker<F>(counters: Arc<Counters>, stop: Arc<AtomicBool>, body: F)
where
    F: FnOnce(),
{
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    if result.is_err() {
        counters.panics.fetch_add(1, Ordering::Relaxed);
        stop.store(true, Ordering::Release);
        eprintln!("HTTP worker panicked");
    }
}

fn worker_loop(
    listener: Arc<TcpListener>,
    counters: Arc<Counters>,
    stop: Arc<AtomicBool>,
    max_requests: Option<u64>,
) {
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                counters.connections.fetch_add(1, Ordering::Relaxed);
                if !counters.admit(max_requests) {
                    // The finite budget is exhausted; close without serving.
                    continue;
                }
                let _admission = AdmissionGuard {
                    counters: &counters,
                };
                match handle_connection(stream, &stop) {
                    Ok((bytes_in, bytes_out)) => {
                        counters.bytes_in.fetch_add(bytes_in, Ordering::Relaxed);
                        counters.bytes_out.fetch_add(bytes_out, Ordering::Relaxed);
                        counters.requests.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(error) => {
                        counters.failed_requests.fetch_add(1, Ordering::Relaxed);
                        // A client that resets is an intentional failure case,
                        // not a server diagnostic; keep soak output readable.
                        if !matches!(
                            error.kind(),
                            io::ErrorKind::ConnectionReset
                                | io::ErrorKind::ConnectionAborted
                                | io::ErrorKind::BrokenPipe
                                | io::ErrorKind::UnexpectedEof
                        ) {
                            eprintln!("connection error: {error}");
                        }
                    }
                }
                // `AdmissionGuard` drops here, or during unwinding above.
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(1));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                // Without this signal a finite/max_requests server could wait
                // forever for a worker that has permanently left its accept
                // loop. The caller gets an error instead of a silent hang.
                eprintln!("accept error: {error}");
                counters.worker_errors.fetch_add(1, Ordering::Relaxed);
                stop.store(true, Ordering::Release);
                break;
            }
        }
    }
}

fn handle_connection(mut stream: TcpStream, stop: &AtomicBool) -> io::Result<(u64, u64)> {
    // On Windows an accepted socket can inherit the listener's nonblocking
    // mode. Clear it before setting timeouts so a partial request is read
    // instead of being mistaken for an empty one.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut request = Vec::with_capacity(1024);
    let mut buffer = [0u8; 4096];
    let mut too_large = false;
    let request_started = Instant::now();

    loop {
        // Bound one admitted request end-to-end, including a slow client that
        // sends a byte just before every idle timeout. The worker can then
        // stop and the pool can join it; per-read timeouts alone are not a
        // total request deadline.
        if stop.load(Ordering::Acquire) || request_started.elapsed() >= Duration::from_secs(5) {
            break;
        }
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                request.extend_from_slice(&buffer[..count]);
                if request.len() > MAX_REQUEST_BYTES {
                    too_large = true;
                    break;
                }
                if request.windows(4).any(|window| window == b"\r\n\r\n") {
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

    let header_complete = request.windows(4).any(|window| window == b"\r\n\r\n");
    let response = if too_large || !header_complete {
        BAD_REQUEST
    } else {
        response_for(&request)
    };
    stream.write_all(response)?;
    stream.flush()?;
    Ok((request.len() as u64, response.len() as u64))
}

fn response_for(request: &[u8]) -> &'static [u8] {
    if request.starts_with(b"HEAD ") {
        HEAD_OK
    } else if request.starts_with(b"GET ") {
        OK
    } else {
        BAD_REQUEST
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admission_guard_resolves_slot_on_unwind() {
        let counters = Arc::new(Counters::default());
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = AdmissionGuard {
                counters: &counters,
            };
            panic!("simulated worker panic");
        }));
        assert!(result.is_err());
        assert_eq!(counters.finished.load(Ordering::Acquire), 1);
    }

    #[test]
    fn worker_panic_is_caught_and_signals_stop() {
        let counters = Arc::new(Counters::default());
        let stop = Arc::new(AtomicBool::new(false));
        run_guarded_worker(Arc::clone(&counters), Arc::clone(&stop), || {
            panic!("simulated worker panic")
        });
        assert!(stop.load(Ordering::Acquire));
        assert_eq!(counters.panics.load(Ordering::Acquire), 1);
    }
}
