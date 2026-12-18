pub fn build_response(status_code: u16, status_text: &str, body: &str, keep_alive: bool) -> String {
    let connection = if keep_alive { "keep-alive" } else { "close" };
    format!(
        "HTTP/1.1 {} {}\r\n\
         Content-Type: text/html\r\n\
         Content-Length: {}\r\n\
         Connection: {}\r\n\r\n\
         {}",
        status_code,
        status_text,
        body.len(),
        connection,
        body
    )
}