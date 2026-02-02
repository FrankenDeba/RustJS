//! Event loop coordination

use std::sync::Arc;
use tokio::sync::mpsc;

/// Event loop for coordinating JavaScript execution
pub struct EventLoop {
    sender: mpsc::UnboundedSender<Event>,
}

/// Events that can be sent to the event loop
#[derive(Debug)]
pub enum Event {
    /// Execute JavaScript code
    Execute { code: String, response: mpsc::Sender<crate::error::CoreResult<rustjs_engine::JsValue>> },
    /// Run garbage collection
    GarbageCollect,
    /// Shutdown the event loop
    Shutdown,
}

impl EventLoop {
    /// Create a new event loop
    pub fn new() -> (Self, EventLoopHandle) {
        let (sender, receiver) = mpsc::unbounded_channel();
        let handle = EventLoopHandle { receiver };
        (Self { sender }, handle)
    }
    
    /// Send an event to the event loop
    pub fn send(&self, event: Event) -> crate::error::CoreResult<()> {
        self.sender.send(event)
            .map_err(|_| crate::error::CoreError::InternalError("Event loop closed".to_string()))
    }
}

/// Handle to receive events from the event loop
pub struct EventLoopHandle {
    receiver: mpsc::UnboundedReceiver<Event>,
}

impl EventLoopHandle {
    /// Run the event loop
    pub async fn run(mut self) {
        while let Some(event) = self.receiver.recv().await {
            match event {
                Event::Execute { code, response } => {
                    // Execute code and send response
                    let _ = response.send(Ok(rustjs_engine::JsValue::Undefined)).await;
                }
                Event::GarbageCollect => {
                    // Run GC
                }
                Event::Shutdown => break,
            }
        }
    }
}
