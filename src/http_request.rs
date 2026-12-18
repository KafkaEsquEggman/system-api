struct HttpRequest {
    method: String,
    path: String,
    pub headers: HashMap<String, String>,
}