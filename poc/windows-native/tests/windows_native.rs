// [TAG: WINDOWS_TESTS]
use ai10m_windows::webserver::{serve_listener, ServerConfig};
use ai10m_windows::{fibers, platform, scheduler};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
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
    assert_eq!(report.reserved_stack_bytes, 32 * 64 * 1024);
}

#[test]
fn preemptive_scheduler_runs_every_thread() {
    let report = scheduler::run(3, 150, 2).expect("scheduler");
    assert_eq!(report.threads, 3);
    assert!(report.context_switches > 0);
    assert!(report.total_work > 0);
    assert!(report.min_work > 0, "a worker never ran: {report:?}");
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

    let report = server.join().expect("server thread").expect("server result");
    assert_eq!(report.backend, "winsock-threadpool");
    assert_eq!(report.requests, 1);
    assert!(report.bytes_out > 0);
}
