use std::io::{Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;
mod http_parser;
mod http_response;
mod router;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server running at http://127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || handle_connection(stream));
            }
            Err(e) => eprintln!("Error: {}", e),
        }
    }
}


fn handle_connection(mut stream: TcpStream) {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();

    loop {
        let request = match http_parser::parse_request(&mut stream) {
            Some(req) => req,
            None => break,
        };

        let keep_alive = request.headers
            .get("connection")
            .map(|v| v.to_lowercase() != "close")
            .unwrap_or(true);

        let (status, text, body) = router::route_request(&request);
        let response = http_response::build_response(status, text, &body, keep_alive);

        if stream.write_all(response.as_bytes()).is_err() {
            break;
        }

        if !keep_alive {
            break;
        }
    }
}