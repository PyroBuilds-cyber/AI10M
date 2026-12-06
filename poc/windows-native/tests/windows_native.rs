// [TAG: WINDOWS_TESTS]
use ai10m_windows::webserver::{serve_listener, ServerConfig};
use ai10m_windows::{fibers, platform, scheduler};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Barrier};
use std::time::Duration;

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
    assert!(report.connections >= report.requests);
}
