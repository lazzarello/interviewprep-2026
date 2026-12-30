use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::{collections::HashMap, net::TcpListener};

fn base62_digit(number: usize) -> char {
    let alphabet = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    alphabet[number] as char
}

fn encode_base62(mut number: usize) -> String {
    let mut output = String::from("");
    // "peel off" digits until there are no more digits left, then break.
    loop {
        let quotient = number / 62;
        let rightmost = number % 62;
        output.push(base62_digit(rightmost));
        number = quotient;
        if number == 0 {
            break;
        }
    }
    output.chars().rev().collect::<String>()
}

fn handle_connection(stream: TcpStream, peer_addr: SocketAddr, links: &HashMap<String, String>) {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::from("");
    reader
        .read_line(&mut request_line)
        .expect("can't read line");
    println!("Connected: {peer_addr}");
    println!("{request_line}");

    let request_path = match request_line.split_whitespace().nth(1) {
        Some(path) => path,
        None => {
            println!("Invalid Path");
            return;
        }
    };

    let link = match request_path.strip_prefix('/') {
        Some(code) => links.get(code),
        None => {
            println!("Invalid Path");
            return;
        }
    };

    match link {
        Some(url) => {
            // how do I build an HTTP response with format!
            let response = format!(
                "HTTP/1.1 302 Found\r\nLocation: {url}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            reader
                .get_mut()
                .write_all(response.as_bytes())
                .expect("could not send HTTP response");
        }
        None => println!("URL not found"),
    }
}

fn main() {
    assert_eq!(encode_base62(0), "0");
    assert_eq!(encode_base62(72), "1a");
    assert_eq!(encode_base62(3844), "100");
    let mut links: HashMap<String, String> = HashMap::new();
    // let short = String::from("abc");
    let long_urls: Vec<String> = vec![
        String::from("https://example.com/articles/rust-basics"),
        String::from("https://example.com/articles/rust-concepts"),
    ];
    for i in 0..long_urls.len() {
        let key = i + 61;
        links.insert(encode_base62(key), long_urls[i].clone());
    }

    let listener = TcpListener::bind("127.0.0.1:8081").expect("can't bind to port 8080");
    loop {
        let (stream, peer_addr) = listener.accept().expect("count not accept connection");
        handle_connection(stream, peer_addr, &links);
    }
}
