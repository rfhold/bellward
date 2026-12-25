use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

const CALLS: u32 = 60;
/// Spars of one character that run or wait in line.
pub const SPARS: usize = 4;
const WINDOW: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Long {
    Stream,
    Listen,
    Wait,
    Spar,
}

impl Long {
    fn most(self) -> usize {
        match self {
            Long::Stream => 64,
            Long::Listen => 16,
            Long::Wait => 8,
            Long::Spar => SPARS,
        }
    }
}

struct Window {
    since: Instant,
    calls: u32,
}

/// Keeps one character's clients from taking the server for themselves.
#[derive(Default)]
pub struct Load {
    running: Mutex<HashMap<(String, Long), usize>>,
    windows: Mutex<HashMap<String, Window>>,
    lines: Mutex<HashMap<String, Arc<Semaphore>>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Load {
    /// Counts a tool call; `Err` holds the seconds to wait.
    pub fn call(&self, who: &str) -> Result<(), u64> {
        let mut all = lock(&self.windows);
        let now = Instant::now();
        let w = all.entry(who.into()).or_insert(Window {
            since: now,
            calls: 0,
        });
        if now - w.since >= WINDOW {
            (w.since, w.calls) = (now, 0);
        }
        if w.calls >= CALLS {
            return Err((WINDOW - (now - w.since)).as_secs() + 1);
        }
        w.calls += 1;
        Ok(())
    }

    /// `None` when too many are running already.
    pub fn start(self: &Arc<Self>, who: &str, what: Long) -> Option<Running> {
        let key = (who.to_string(), what);
        let mut all = lock(&self.running);
        let n = all.entry(key.clone()).or_default();
        if *n >= what.most() {
            return None;
        }
        *n += 1;
        drop(all);
        Some(Running(self.clone(), key))
    }

    pub fn any(&self, who: &str, what: Long) -> bool {
        lock(&self.running).contains_key(&(who.to_string(), what))
    }

    /// Waits until it is this one's turn, first come, first served.
    pub async fn turn(&self, who: &str) -> Option<OwnedSemaphorePermit> {
        let line = lock(&self.lines)
            .entry(who.into())
            .or_insert_with(|| Arc::new(Semaphore::new(1)))
            .clone();
        line.acquire_owned().await.ok()
    }
}

pub struct Running(Arc<Load>, (String, Long));

impl Drop for Running {
    fn drop(&mut self) {
        let mut all = lock(&self.0.running);
        if let Some(n) = all.get_mut(&self.1) {
            *n -= 1;
            if *n == 0 {
                all.remove(&self.1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_character_alone() {
        let load = Arc::new(Load::default());
        for _ in 0..CALLS {
            assert!(load.call("Ash").is_ok());
        }
        assert!(load.call("Ash").is_err_and(|s| (1..=10).contains(&s)));
        assert!(load.call("Wren").is_ok());
        let mut all: Vec<_> = (0..SPARS).map(|_| load.start("Ash", Long::Spar)).collect();
        assert!(all.iter().all(Option::is_some) && load.start("Ash", Long::Spar).is_none());
        assert!(load.start("Wren", Long::Spar).is_some());
        all.pop();
        assert!(load.start("Ash", Long::Spar).is_some());
    }
}
