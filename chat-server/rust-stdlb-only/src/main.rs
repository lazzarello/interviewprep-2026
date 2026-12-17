use std::io::Write;
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::Sender;

use crate::RoomEvent::Joined;

enum RoomEvent {
    Joined(SocketAddr, TcpStream),
    Line(SocketAddr, String),
}

fn echo_client(
    mut stream: TcpStream,
    tx: std::sync::mpsc::Sender<RoomEvent>,
    peer_addr: SocketAddr,
) -> std::io::Result<()> {
    // each buff reader will be owned by the client
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line)?;
        // write back to the client when a new line is encountered
        if !line.contains('\n') || bytes_read == 0 {
            break;
        } else {
            // stream.write_all(line.as_bytes())?;
            if tx.send(RoomEvent::Line(peer_addr, line.clone())).is_err() {
                break;
            }
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:4000")?;
    let (tx, rx) = std::sync::mpsc::channel::<RoomEvent>();
    std::thread::spawn(move || {
        let mut clients = Vec::new();
        // room thread loops over rx
        for event in rx {
            // and matches room events
            match event {
                RoomEvent::Joined(addr, stream) => {
                    clients.push((addr, stream));
                }
                RoomEvent::Line(addr, line) => {
                    // lines are broadcast to all client's TCP streams
                    // clients.retain_mut(|client| client.1.write_all(line.as_bytes()).is_ok());
                    // filter out messages echoes to the sending client's terminal
                    clients.retain_mut(|(client_addr, stream)| {
                        if *client_addr == addr {
                            true
                        } else {
                            stream.write_all(line.as_bytes()).is_ok()
                        }
                    });
                }
            }
        }
    });
    // this outer loop keeps going and accepts connections as they arrive
    loop {
        let (stream, peer_addr) = listener.accept()?;
        // construct the client join event
        let join_event = Joined(peer_addr, stream.try_clone()?);
        // send the join event down the transmit channel
        tx.send(join_event).map_err(std::io::Error::other)?;
        let tx_msg = tx.clone();
        // this is per-client code in a thread
        // move transfers the accepted stream into the closure
        std::thread::spawn(move || {
            // then spawn runs this closure in a new thread
            if let Err(err) = echo_client(stream, tx_msg, peer_addr) {
                eprintln!("{peer_addr}: {err}");
            }
            // this frees up the main thread to accept() more connections
        });
    }
}
