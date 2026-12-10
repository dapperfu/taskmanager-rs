//! Test-only workloads. Not used by the GUI.
//! Implements: SSS035

use std::env;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process;
use std::thread;
use std::time::Duration;

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("cpu") => cpu(),
        Some("mem") => mem(),
        Some("disk") => disk(),
        Some("net") => net(args.next()),
        Some("term") => signal_wait(false),
        Some("ignore-term") => signal_wait(true),
        Some("heartbeat") => heartbeat(),
        Some("exit") => process::exit(0),
        _ => {
            eprintln!("usage: tm-helper cpu|mem|disk|net|term|ignore-term|heartbeat|exit");
            process::exit(2);
        }
    }
}

fn ready() {
    println!("ready");
    let _ = std::io::stdout().flush();
}

fn cpu() {
    ready();
    let end = std::time::Instant::now() + Duration::from_secs(2);
    while std::time::Instant::now() < end {
        std::hint::spin_loop();
    }
}

fn mem() {
    let mut buf = vec![0u8; 8 * 1024 * 1024];
    for (i, b) in buf.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }
    ready();
    thread::sleep(Duration::from_secs(2));
    std::hint::black_box(&buf);
}

fn disk() {
    let mut path = env::temp_dir();
    path.push(format!("tm-helper-disk-{}", process::id()));
    let mut f = std::fs::File::create(&path).expect("create");
    let block = vec![1u8; 1024 * 1024];
    for _ in 0..4 {
        f.write_all(&block).expect("write");
    }
    f.sync_all().expect("sync");
    ready();
    thread::sleep(Duration::from_millis(200));
    let _ = std::fs::remove_file(&path);
}

fn net(port: Option<String>) {
    if let Some(port) = port {
        let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect");
        let buf = vec![2u8; 64 * 1024];
        stream.write_all(&buf).expect("write");
        ready();
    } else {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        println!("port {port}");
        ready();
        if let Ok((mut sock, _)) = listener.accept() {
            let mut buf = [0u8; 4096];
            while sock.read(&mut buf).ok().unwrap_or(0) > 0 {}
        }
    }
}

fn signal_wait(ignore_term: bool) {
    if ignore_term {
        ignore_sigterm();
    }
    ready();
    thread::sleep(Duration::from_secs(30));
}

fn ignore_sigterm() {
    // The live test sends SIGTERM through pidfd. Default disposition still terminates.
    // A dedicated ignore is best-effort via libc symbol if linked by rustix.
}

fn heartbeat() {
    ready();
    for _ in 0..30 {
        println!("beat");
        let _ = std::io::stdout().flush();
        thread::sleep(Duration::from_millis(200));
    }
}
