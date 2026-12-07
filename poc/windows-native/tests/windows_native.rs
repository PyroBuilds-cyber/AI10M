// [TAG: WINDOWS_TESTS]
// Provenance: branch-introduced test and measurement coverage, informed by the
// Agentic Brain result "Windows port tests and measurements" (mem-b91a87a7e67613ba).
use ai10m_windows::webserver::{serve_listener, ServerConfig, ServerReport};
use ai10m_windows::{fibers, platform, scheduler};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::windows::io::AsRawSocket;
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc, Barrier};
use std::time::{Duration, Instant};

const SOL_SOCKET: i32 = 0xffff;
const SO_LINGER: i32 = 0x0080;

#[repr(C)]
struct Linger {
    onoff: u16,
    linger: u16,
}

#[link(name = "ws2_32")]
unsafe extern "system" {
    fn setsockopt(socket: usize, level: i32, option: i32, value: *const u8, length: i32) -> i32;
}

fn reset_on_close(stream: &TcpStream) {
    let linger = Linger {
        onoff: 1,
        linger: 0,
    };
    let result = unsafe {
        setsockopt(
            stream.as_raw_socket() as usize,
            SOL_SOCKET,
            SO_LINGER,
            &linger as *const Linger as *const u8,
            std::mem::size_of::<Linger>() as i32,
        )
    };
    assert_eq!(result, 0, "setsockopt(SO_LINGER)");
}

#[test]
fn reports_a_supported_windows_version() {
    let version = platform::version().expect("RtlGetVersion");
    assert!(version.is_supported(), "unsupported build: {version}");
    assert!(version.build >= 10_240);
}

#[test]
fn fibers_complete_every_round() {
    let report = fibers::run(32, 4, 64 * 1024).expect("fiber runtime");
    assert_eq!(report.fibers, 32);
    // Four work yields plus the final completion yield per fiber.
    assert_eq!(report.switches, 32 * 5);
    assert_eq!(report.total_work, 32 * 4);
    assert_eq!(report.committed_stack_bytes, 32 * 64 * 1024);
    assert_eq!(report.reserved_stack_bytes, 32 * 64 * 1024);
    assert!(!report.default_stack);
    if let Some(bytes) = report.working_set_bytes {
        assert!(bytes > 0);
    }
    if let Some(bytes) = report.peak_working_set_bytes {
        assert!(bytes >= report.working_set_bytes.unwrap_or(0));
    }
}

#[test]
fn preemptive_scheduler_runs_every_thread() {
    let report = scheduler::run(3, 150, 2).expect("scheduler");
    assert_eq!(report.threads, 3);
    assert!(report.quanta > 0);
    assert!(report.total_work > 0);
    assert!(report.min_work > 0, "a worker never ran: {report:?}");
}

#[test]
fn default_stack_is_reported_as_default() {
    let report = fibers::run(1, 0, 0).expect("default-stack fiber runtime");
    assert!(report.default_stack);
    assert_eq!(report.committed_stack_bytes, 0);
    assert_eq!(report.reserved_stack_bytes, 0);
    assert_eq!(report.switches, 1);
    assert_eq!(report.total_work, 0);
}

#[test]
fn repeated_smoke_runs_are_stable() {
    for _ in 0..3 {
        let fibers = fibers::run(8, 2, 64 * 1024).expect("repeated fiber runtime");
        assert_eq!(fibers.switches, 8 * 3);
        assert_eq!(fibers.total_work, 8 * 2);
    }
    for _ in 0..3 {
        let scheduler = scheduler::run(3, 50, 1).expect("repeated scheduler runtime");
        assert!(scheduler.quanta > 0);
        assert!(scheduler.min_work > 0, "a worker never ran: {scheduler:?}");
    }
}

#[test]
fn winsock_server_answers_http() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("test address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 2,
        max_requests: Some(1),
    };
    let server = std::thread::spawn(move || serve_listener(listener, config, stop));

    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .expect("connect to test server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("read timeout");
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("write request");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    assert!(response.contains("200 OK"), "response: {response:?}");
    assert!(response.ends_with("ok"), "response: {response:?}");

    let report = server
        .join()
        .expect("server thread")
        .expect("server result");
    assert_eq!(report.backend, "winsock-threadpool");
    assert_eq!(report.requests, 1);
    assert!(report.bytes_out > 0);
}

#[test]
fn head_response_has_no_body() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("test address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 1,
        max_requests: Some(1),
    };
    let server = std::thread::spawn(move || serve_listener(listener, config, stop));

    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .expect("connect to test server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("read timeout");
    stream
        .write_all(b"HEAD / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("write HEAD request");
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .expect("read HEAD response");
    let header_end = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("complete HEAD headers");
    let headers = String::from_utf8_lossy(&response[..header_end]);
    assert!(
        headers.starts_with("HTTP/1.1 200 OK"),
        "headers: {headers:?}"
    );
    assert!(
        headers.contains("Content-Length: 2"),
        "headers: {headers:?}"
    );
    assert_eq!(
        &response[header_end + 4..],
        b"",
        "HEAD must not send a body"
    );

    let report = server
        .join()
        .expect("server thread")
        .expect("server result");
    assert_eq!(report.requests, 1);
}

#[test]
fn max_requests_is_a_hard_cap_under_concurrency() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("test address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 4,
        max_requests: Some(1),
    };
    let server = std::thread::spawn(move || serve_listener(listener, config, stop));

    let barrier = Arc::new(Barrier::new(9));
    let mut clients = Vec::new();
    for _ in 0..8 {
        let barrier = Arc::clone(&barrier);
        clients.push(std::thread::spawn(move || {
            let mut stream = match TcpStream::connect_timeout(&address, Duration::from_secs(2)) {
                Ok(stream) => stream,
                Err(_) => return 0usize,
            };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            barrier.wait();
            if stream
                .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .is_err()
            {
                return 0usize;
            }
            let mut response = Vec::new();
            let _ = stream.read_to_end(&mut response);
            if response.ends_with(b"ok") {
                1
            } else {
                0
            }
        }));
    }
    barrier.wait();
    let ok_responses: usize = clients
        .into_iter()
        .map(|client| client.join().expect("client thread"))
        .sum();
    let report = server
        .join()
        .expect("server thread")
        .expect("server result");

    assert_eq!(ok_responses, 1, "max_requests must cap completed responses");
    assert_eq!(report.requests, 1);
    assert_eq!(report.failed_requests, 0);
    assert!(report.connections >= report.requests);
}

#[test]
fn oversized_request_gets_bad_request() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("test address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 1,
        max_requests: Some(1),
    };
    let server = std::thread::spawn(move || serve_listener(listener, config, stop));

    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .expect("connect to test server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("read timeout");
    let mut request = b"GET / HTTP/1.1\r\nHost: localhost\r\n".to_vec();
    request.resize(66 * 1024, b'x');
    let _ = stream.write_all(&request);
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    assert!(
        response.starts_with("HTTP/1.1 400 Bad Request"),
        "response: {response:?}"
    );

    let report = server
        .join()
        .expect("server thread")
        .expect("server result");
    assert_eq!(report.requests, 1);
    assert_eq!(report.failed_requests, 0);
}

#[test]
fn incomplete_request_gets_bad_request() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("test address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 1,
        max_requests: Some(1),
    };
    let server = std::thread::spawn(move || serve_listener(listener, config, stop));

    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .expect("connect to test server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("read timeout");
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n")
        .expect("write incomplete request");
    stream
        .shutdown(std::net::Shutdown::Write)
        .expect("shutdown write side");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    assert!(
        response.starts_with("HTTP/1.1 400 Bad Request"),
        "response: {response:?}"
    );

    let report = server
        .join()
        .expect("server thread")
        .expect("server result");
    assert_eq!(report.requests, 1);
    assert_eq!(report.failed_requests, 0);
}

#[test]
fn slow_request_has_an_absolute_deadline() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("test address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 1,
        max_requests: Some(1),
    };
    let server = std::thread::spawn(move || serve_listener(listener, config, stop));

    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .expect("connect to test server");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("read timeout");
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n")
        .expect("write slow request");

    // Do not send the terminating blank line. The server must stop reading at
    // its absolute five-second request deadline and still resolve the finite
    // request budget; per-read timeouts alone would let a trickle client keep
    // a worker occupied indefinitely.
    let started = Instant::now();
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("read slow-request response");
    assert!(
        response.starts_with("HTTP/1.1 400 Bad Request"),
        "response: {response:?}"
    );
    let report = server
        .join()
        .expect("server thread")
        .expect("server result");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "slow request outlived the deadline: {:?}",
        started.elapsed()
    );
    assert_eq!(report.requests, 1);
    assert_eq!(report.failed_requests, 0);
}

#[test]
fn client_reset_resolves_finite_request_budget() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
    let address = listener.local_addr().expect("test address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 1,
        max_requests: Some(1),
    };
    let (tx, rx) = mpsc::channel();
    let server_stop = Arc::clone(&stop);
    let server = std::thread::spawn(move || {
        let result = serve_listener(listener, config, server_stop);
        let _ = tx.send(result);
    });

    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .expect("connect to test server");
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n")
        .expect("write partial request");
    std::thread::sleep(Duration::from_millis(100));
    reset_on_close(&stream);
    drop(stream);

    let report = match rx.recv_timeout(Duration::from_secs(2)) {
        Ok(result) => result.expect("server result"),
        Err(error) => {
            stop.store(true, std::sync::atomic::Ordering::Release);
            let _ = server.join();
            panic!("finite request budget did not resolve after reset: {error}");
        }
    };
    let _ = server.join();
    assert_eq!(report.requests + report.failed_requests, 1);
    assert!(report.failed_requests <= 1);
}

const SOAK_GET: &[u8] = b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
const SOAK_HEAD: &[u8] = b"HEAD / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
const SOAK_PARTIAL: &[u8] = b"GET / HTTP/1.1\r\nHost: localhost\r\n";

fn read_soak_response(mut stream: TcpStream) -> Result<Vec<u8>, String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| format!("set_read_timeout: {error}"))?;
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .map_err(|error| format!("read response: {error}"))?;
    Ok(response)
}

/// One client in a soak cycle. Returns whether it observed a valid response.
/// A reset client intentionally returns false without an error: the server
/// must count its admitted slot as failed, not leave the finite run waiting.
fn soak_http_client(address: SocketAddr, kind: usize) -> Result<bool, String> {
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .map_err(|error| format!("connect: {error}"))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| format!("set_write_timeout: {error}"))?;
    match kind {
        0..=2 => {
            stream
                .write_all(SOAK_GET)
                .map_err(|error| format!("write GET: {error}"))?;
            stream
                .shutdown(std::net::Shutdown::Write)
                .map_err(|error| format!("shutdown GET: {error}"))?;
            let response = read_soak_response(stream)?;
            if !response.starts_with(b"HTTP/1.1 200 OK") || !response.ends_with(b"ok") {
                return Err(format!(
                    "bad GET response: {:?}",
                    String::from_utf8_lossy(&response)
                ));
            }
            Ok(true)
        }
        3..=4 => {
            stream
                .write_all(SOAK_HEAD)
                .map_err(|error| format!("write HEAD: {error}"))?;
            stream
                .shutdown(std::net::Shutdown::Write)
                .map_err(|error| format!("shutdown HEAD: {error}"))?;
            let response = read_soak_response(stream)?;
            let header_end = response
                .windows(4)
                .position(|window| window == b"\r\n\r\n")
                .ok_or_else(|| "HEAD response has no complete headers".to_string())?;
            if !response.starts_with(b"HTTP/1.1 200 OK")
                || !response[..header_end]
                    .windows(17)
                    .any(|window| window == b"Content-Length: 2")
                || !response[header_end + 4..].is_empty()
            {
                return Err(format!(
                    "bad HEAD response: {:?}",
                    String::from_utf8_lossy(&response)
                ));
            }
            Ok(true)
        }
        5 => {
            stream
                .write_all(SOAK_PARTIAL)
                .map_err(|error| format!("write incomplete: {error}"))?;
            stream
                .shutdown(std::net::Shutdown::Write)
                .map_err(|error| format!("shutdown incomplete: {error}"))?;
            let response = read_soak_response(stream)?;
            if !response.starts_with(b"HTTP/1.1 400 Bad Request") {
                return Err(format!(
                    "bad incomplete response: {:?}",
                    String::from_utf8_lossy(&response)
                ));
            }
            Ok(true)
        }
        6 | 7 => {
            stream
                .write_all(SOAK_PARTIAL)
                .map_err(|error| format!("write reset: {error}"))?;
            std::thread::sleep(Duration::from_millis(20));
            reset_on_close(&stream);
            drop(stream);
            Ok(false)
        }
        8 => {
            let mut request = SOAK_PARTIAL.to_vec();
            request.resize(66 * 1024, b'x');
            // The server can reject this while the client is still writing,
            // so a write error is not itself a failure. What matters is that
            // the server resolves the admitted slot and returns 400 if it can.
            let _ = stream.write_all(&request);
            let _ = stream.shutdown(std::net::Shutdown::Write);
            match read_soak_response(stream) {
                Ok(response) if response.starts_with(b"HTTP/1.1 400 Bad Request") => Ok(true),
                Ok(_) => Ok(false),
                Err(_) => Ok(false),
            }
        }
        _ => Err("unknown soak client kind".into()),
    }
}

fn run_http_soak_cycle() -> (ServerReport, usize) {
    const CLIENTS: usize = 9;
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind soak listener");
    let address = listener.local_addr().expect("soak address");
    let stop = Arc::new(AtomicBool::new(false));
    let config = ServerConfig {
        bind: address,
        workers: 4,
        max_requests: Some(CLIENTS as u64),
    };
    let (tx, rx) = mpsc::channel();
    let server_stop = Arc::clone(&stop);
    let server = std::thread::spawn(move || {
        let result = serve_listener(listener, config, server_stop);
        let _ = tx.send(result);
    });

    let barrier = Arc::new(Barrier::new(CLIENTS + 1));
    let mut clients = Vec::with_capacity(CLIENTS);
    for kind in 0..CLIENTS {
        let barrier = Arc::clone(&barrier);
        clients.push(std::thread::spawn(move || {
            barrier.wait();
            soak_http_client(address, kind)
        }));
    }
    barrier.wait();

    let mut successful_clients = 0usize;
    let mut client_errors = Vec::new();
    for client in clients {
        match client.join() {
            Ok(Ok(true)) => successful_clients += 1,
            Ok(Ok(false)) => {}
            Ok(Err(error)) => client_errors.push(error),
            Err(_) => client_errors.push("client thread panicked".into()),
        }
    }

    let report = match rx.recv_timeout(Duration::from_secs(15)) {
        Ok(Ok(report)) => report,
        Ok(Err(error)) => {
            stop.store(true, std::sync::atomic::Ordering::Release);
            let _ = server.join();
            panic!("HTTP soak server failed: {error}; clients={client_errors:?}");
        }
        Err(error) => {
            stop.store(true, std::sync::atomic::Ordering::Release);
            let _ = server.join();
            panic!("HTTP soak cycle hung: {error}; clients={client_errors:?}");
        }
    };
    let _ = server.join();

    assert!(
        client_errors.is_empty(),
        "HTTP soak client errors: {client_errors:?}; report={report:?}"
    );
    assert_eq!(report.connections, CLIENTS as u64, "report: {report:?}");
    assert_eq!(
        report.requests + report.failed_requests,
        CLIENTS as u64,
        "report: {report:?}"
    );
    // Two clients intentionally reset after admission. GET/HEAD, the
    // incomplete request and the oversized request still produce responses;
    // the two resets are counted as failed requests, not lost slots.
    assert!(
        report.requests >= (CLIENTS - 2) as u64,
        "report: {report:?}"
    );
    assert!(report.failed_requests <= 2, "report: {report:?}");
    assert!(report.bytes_out > 0, "report: {report:?}");
    (report, successful_clients)
}

#[test]
fn bounded_soak_suite() {
    // Warm up Winsock, the timer path and the fiber/thread allocators before
    // measuring, so first-use lazy handles are not mistaken for a leak.
    let _ = run_http_soak_cycle();
    scheduler::run(1, 20, 1).expect("scheduler warm-up");
    fibers::run(8, 1, 64 * 1024).expect("fiber warm-up");
    let baseline = platform::memory_snapshot();
    let baseline_handles = platform::handle_count();
    let mut scheduler_quanta = 0u64;
    let mut scheduler_work = 0u64;
    let mut scheduler_min = u64::MAX;
    for cycle in 0..10 {
        let report = scheduler::run(4, 100, 1)
            .unwrap_or_else(|error| panic!("scheduler soak cycle {cycle} failed: {error}"));
        assert_eq!(report.threads, 4);
        assert!(report.quanta > 0, "cycle {cycle}: {report:?}");
        assert!(report.min_work > 0, "cycle {cycle}: {report:?}");
        scheduler_quanta = scheduler_quanta.saturating_add(report.quanta);
        scheduler_work = scheduler_work.saturating_add(report.total_work);
        scheduler_min = scheduler_min.min(report.min_work);
    }

    let mut fiber_switches = 0u64;
    let mut fiber_work = 0u64;
    for cycle in 0..10 {
        let report = fibers::run(256, 2, 64 * 1024)
            .unwrap_or_else(|error| panic!("fiber soak cycle {cycle} failed: {error}"));
        assert_eq!(report.fibers, 256);
        assert_eq!(report.switches, 256 * 3);
        assert_eq!(report.total_work, 256 * 2);
        fiber_switches = fiber_switches.saturating_add(report.switches);
        fiber_work = fiber_work.saturating_add(report.total_work);
    }

    let mut http_requests = 0u64;
    let mut http_clients = 0usize;
    for cycle in 0..10 {
        let (report, successful_clients) = run_http_soak_cycle();
        assert_eq!(
            report.requests + report.failed_requests,
            9,
            "cycle {cycle}: {report:?}"
        );
        http_requests = http_requests.saturating_add(report.requests + report.failed_requests);
        http_clients += successful_clients;
    }
    assert!(
        http_clients >= 60,
        "HTTP soak observed only {http_clients} responses"
    );

    let final_memory = platform::memory_snapshot();
    let final_handles = platform::handle_count();
    if let (Some(before), Some(after)) = (baseline, final_memory) {
        println!(
            "soak_memory baseline_working_set_mib={:.1} final_working_set_mib={:.1} peak_working_set_mib={:.1} baseline_handles={baseline_handles:?} final_handles={final_handles:?}",
            before.working_set_bytes as f64 / (1024.0 * 1024.0),
            after.working_set_bytes as f64 / (1024.0 * 1024.0),
            after.peak_working_set_bytes as f64 / (1024.0 * 1024.0)
        );
        assert!(
            after.working_set_bytes <= before.working_set_bytes + 64 * 1024 * 1024,
            "working set grew unexpectedly: {before:?} -> {after:?}"
        );
    }
    if let (Some(before), Some(after)) = (baseline_handles, final_handles) {
        assert!(
            after <= before + 16,
            "process handle count leaked: {before} -> {after}"
        );
    }
    println!(
        "soak_suite=PASS scheduler_runs=10 fiber_runs=10 http_cycles=10 scheduler_quanta={scheduler_quanta} scheduler_work={scheduler_work} scheduler_min_work={scheduler_min} fiber_switches={fiber_switches} fiber_work={fiber_work} http_requests={http_requests} http_client_successes={http_clients}"
    );
}

/// A longer controlled run, kept ignored so the normal test suite stays fast.
/// Execute explicitly with `--ignored --nocapture --test-threads=1` when
/// producing soak evidence for an iteration.
#[test]
#[ignore = "bounded long soak; run explicitly for iteration evidence"]
fn extended_soak_suite() {
    let started = Instant::now();
    let _ = run_http_soak_cycle();
    scheduler::run(1, 20, 1).expect("scheduler warm-up");
    fibers::run(8, 1, 64 * 1024).expect("fiber warm-up");
    let baseline = platform::memory_snapshot();
    let baseline_handles = platform::handle_count();
    let mut scheduler_quanta = 0u64;
    let mut scheduler_work = 0u64;
    let mut scheduler_min = u64::MAX;
    for cycle in 0..20 {
        let report = scheduler::run(4, 250, 1)
            .unwrap_or_else(|error| panic!("extended scheduler cycle {cycle} failed: {error}"));
        assert!(report.quanta > 0, "cycle {cycle}: {report:?}");
        assert!(report.min_work > 0, "cycle {cycle}: {report:?}");
        scheduler_quanta = scheduler_quanta.saturating_add(report.quanta);
        scheduler_work = scheduler_work.saturating_add(report.total_work);
        scheduler_min = scheduler_min.min(report.min_work);
    }

    let mut fiber_switches = 0u64;
    for cycle in 0..20 {
        let report = fibers::run(512, 2, 64 * 1024)
            .unwrap_or_else(|error| panic!("extended fiber cycle {cycle} failed: {error}"));
        assert_eq!(report.switches, 512 * 3);
        fiber_switches = fiber_switches.saturating_add(report.switches);
    }

    let mut http_requests = 0u64;
    let mut http_clients = 0usize;
    for cycle in 0..20 {
        let (report, successful_clients) = run_http_soak_cycle();
        assert_eq!(
            report.requests + report.failed_requests,
            9,
            "cycle {cycle}: {report:?}"
        );
        http_requests = http_requests.saturating_add(report.requests + report.failed_requests);
        http_clients += successful_clients;
    }
    assert!(
        http_clients >= 120,
        "extended HTTP client successes: {http_clients}"
    );

    let final_memory = platform::memory_snapshot();
    let final_handles = platform::handle_count();
    if let (Some(before), Some(after)) = (baseline, final_memory) {
        println!(
            "extended_soak_memory baseline_working_set_mib={:.1} final_working_set_mib={:.1} peak_working_set_mib={:.1} baseline_handles={baseline_handles:?} final_handles={final_handles:?}",
            before.working_set_bytes as f64 / (1024.0 * 1024.0),
            after.working_set_bytes as f64 / (1024.0 * 1024.0),
            after.peak_working_set_bytes as f64 / (1024.0 * 1024.0)
        );
        assert!(
            after.working_set_bytes <= before.working_set_bytes + 64 * 1024 * 1024,
            "working set grew unexpectedly: {before:?} -> {after:?}"
        );
    }
    if let (Some(before), Some(after)) = (baseline_handles, final_handles) {
        assert!(
            after <= before + 16,
            "process handle count leaked: {before} -> {after}"
        );
    }
    println!(
        "extended_soak_suite=PASS scheduler_runs=20 fiber_runs=20 http_cycles=20 scheduler_quanta={scheduler_quanta} scheduler_work={scheduler_work} scheduler_min_work={scheduler_min} fiber_switches={fiber_switches} http_requests={http_requests} http_client_successes={http_clients} elapsed_ms={}",
        started.elapsed().as_millis()
    );
}
