use std::collections::HashMap;
use crate::http_parser::HttpRequest;
mod get_system_name;





pub fn route_request(request: &HttpRequest) -> (u16, &str, String) {
    match (request.method.as_str(), request.path.as_str()) {

        ("GET", "/system") => get_system_name::get_name(),

        ("POST", "/echo") => (200, "OK", "<p>Echo endpoint received POST</p>".to_string()),

        _ => (404, "Not Found", "<h1>404 - Page Not Found</h1>".to_string()),
    }
}