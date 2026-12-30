use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    for how in [Shutdown::Both, Shutdown::Write, Shutdown::Read] {
        for reads_too in [false, true] {
            try_it(how, reads_too);
        }
    }
}

fn try_it(how: Shutdown, reads_too: bool) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let own = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut other, _) = listener.accept().unwrap();
    own.set_write_timeout(Some(Duration::from_secs(60))).unwrap();
    own.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let begun = Instant::now();
    let mut writes = own.try_clone().unwrap();
    let (tells, told) = channel();
    let writer = thread::spawn(move || {
        for piece in 0..25 {
            let result = writes.write_all(&[7; 16_384]);
            tells
                .send(format!("piece {piece} {result:?} at {:?}", begun.elapsed()))
                .unwrap();
            if result.is_err() {
                return;
            }
        }
    });
    let reader = own.try_clone().unwrap();
    if reads_too {
        thread::spawn(move || {
            for _ in 0..8 {
                reader.peek(&mut [0]).unwrap_or(0);
            }
        });
    }
    thread::sleep(Duration::from_secs(2));
    let asked = begun.elapsed();
    let result = own.shutdown(how);
    println!(
        "{how:?} reads_too={reads_too}: asked at {asked:?}, {result:?} at {:?}",
        begun.elapsed()
    );
    thread::sleep(Duration::from_secs(2));
    println!("  before the other end reads: {:?}", told.try_iter().last());
    other
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut came = Vec::new();
    let end = other.read_to_end(&mut came);
    println!("  came {} {end:?} at {:?}", came.len(), begun.elapsed());
    println!("  at last: {:?}", told.try_iter().last());
    drop(own);
    writer.join().unwrap();
}
