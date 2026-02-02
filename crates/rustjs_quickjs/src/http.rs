//! HTTP Server support for RustJS
//!
//! Simple HTTP server that can execute JavaScript handlers

use std::net::SocketAddr;
use std::sync::Arc;

/// Simple HTTP server
pub struct HttpServer {
    addr: SocketAddr,
}

impl HttpServer {
    pub fn new(port: u16) -> Self {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        Self { addr }
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Start the server with a JavaScript handler
    /// Note: This is a placeholder - full implementation would require async runtime
    pub fn start<F>(&self, _handler: F) -> anyhow::Result<()>
    where
        F: Fn(String) -> String + Send + Sync + 'static,
    {
        println!("HTTP server would start on http://{}", self.addr);
        println!("Note: Full HTTP server requires async runtime integration");
        Ok(())
    }
}

/// HTTP response builder
pub struct Response {
    status: u16,
    body: String,
}

impl Response {
    pub fn ok(body: impl Into<String>) -> Self {
        Self {
            status: 200,
            body: body.into(),
        }
    }

    pub fn not_found() -> Self {
        Self {
            status: 404,
            body: "Not Found".to_string(),
        }
    }

    pub fn json(data: serde_json::Value) -> Self {
        Self {
            status: 200,
            body: data.to_string(),
        }
    }

    pub fn status(&self) -> u16 {
        self.status
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_creation() {
        let server = HttpServer::new(3000);
        assert_eq!(server.addr().port(), 3000);
    }

    #[test]
    fn test_response_ok() {
        let resp = Response::ok("Hello");
        assert_eq!(resp.status(), 200);
        assert_eq!(resp.body(), "Hello");
    }

    #[test]
    fn test_response_not_found() {
        let resp = Response::not_found();
        assert_eq!(resp.status(), 404);
    }

    #[test]
    fn test_response_json() {
        let resp = Response::json(serde_json::json!({"key": "value"}));
        assert_eq!(resp.status(), 200);
        assert!(resp.body().contains("key"));
    }
}
