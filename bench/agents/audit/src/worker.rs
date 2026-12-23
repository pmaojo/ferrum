use std::collections::VecDeque;
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;

/// Outgoing notifications.
#[derive(Default)]
pub struct Outbox {
    queue: Mutex<VecDeque<String>>,
}

impl Outbox {
    pub fn push(&self, message: String) {
        self.queue.lock().unwrap_or_else(|e| e.into_inner()).push_back(message);
    }

    /// Send the next message, if there is one.
    pub async fn send_next<F, Fut>(&self, send: F) -> bool
    where
        F: Fn(String) -> Fut,
        Fut: Future<Output = ()>,
    {
        let next = {
            let mut queue = self.queue.lock().unwrap_or_else(|e| e.into_inner());
            queue.pop_front()
        };
        match next {
            Some(message) => {
                send(message).await;
                true
            }
            None => false,
        }
    }

    /// Send everything that is queued.
    pub async fn drain<F, Fut>(&self, send: F)
    where
        F: Fn(String) -> Fut,
        Fut: Future<Output = ()>,
    {
        let mut queue = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        while let Some(message) = queue.pop_front() {
            send(message).await;
        }
    }
}

/// Call `attempt` until it succeeds, at most `tries` times.
pub async fn retry<F, Fut>(tries: u32, attempt: F) -> bool
where
    F: Fn() -> Fut,
    Fut: Future<Output = bool>,
{
    for _ in 0..tries {
        if attempt().await {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}
