//! Development worker for an already enrolled classroom. No automatic enrollment.
use crate::{ConnectionStatus, DiscoveryBrowser, SessionManager};
use std::{
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use uuid::Uuid;

type Snapshot = Vec<(Uuid, ConnectionStatus)>;
struct Revocation(Uuid, mpsc::Sender<io::Result<()>>);

pub struct SessionWorker {
    stop: Arc<AtomicBool>,
    snapshot: Arc<Mutex<Snapshot>>,
    commands: mpsc::SyncSender<Revocation>,
    thread: Option<thread::JoinHandle<()>>,
}
impl SessionWorker {
    pub fn start(mut manager: SessionManager) -> io::Result<Self> {
        manager.track_all()?;
        let browser = DiscoveryBrowser::new()?;
        let stop = Arc::new(AtomicBool::new(false));
        let snapshot = Arc::new(Mutex::new(manager.snapshot()));
        let (commands, receiver) = mpsc::sync_channel::<Revocation>(32);
        let worker_stop = Arc::clone(&stop);
        let worker_snapshot = Arc::clone(&snapshot);
        let thread = thread::Builder::new()
            .name("edunex-sessions".into())
            .spawn(move || {
                let mut discovered = Vec::new();
                let mut next_scan = Instant::now();
                while !worker_stop.load(Ordering::Acquire) {
                    while let Ok(Revocation(id, reply)) = receiver.try_recv() {
                        let result = manager.revoke(id);
                        if let Ok(mut view) = worker_snapshot.lock() {
                            *view = manager.snapshot();
                        }
                        let _ = reply.send(result);
                        if worker_stop.load(Ordering::Acquire) {
                            break;
                        }
                    }
                    if worker_stop.load(Ordering::Acquire) {
                        break;
                    }
                    if Instant::now() >= next_scan {
                        discovered = browser
                            .scan(manager.local_id(), Duration::from_millis(500))
                            .unwrap_or_default();
                        next_scan = Instant::now() + Duration::from_secs(3);
                    }
                    if worker_stop.load(Ordering::Acquire) {
                        break;
                    }
                    manager.tick(&discovered);
                    if let Ok(mut view) = worker_snapshot.lock() {
                        *view = manager.snapshot();
                    }
                    thread::park_timeout(Duration::from_millis(50));
                }
                if let Ok(mut view) = worker_snapshot.lock() {
                    for (_, status) in view.iter_mut() {
                        if *status == ConnectionStatus::Online {
                            *status = ConnectionStatus::Offline;
                        }
                    }
                }
            })?;
        Ok(Self {
            stop,
            snapshot,
            commands,
            thread: Some(thread),
        })
    }
    pub fn snapshot(&self) -> io::Result<Snapshot> {
        self.snapshot
            .lock()
            .map(|s| s.clone())
            .map_err(|_| io::Error::other("Session snapshot unavailable"))
    }
    /// Returns a receiver for the actual persistence result, not just queue acceptance.
    pub fn revoke(&self, id: Uuid) -> io::Result<mpsc::Receiver<io::Result<()>>> {
        let (reply, result) = mpsc::channel();
        self.commands
            .try_send(Revocation(id, reply))
            .map_err(|_| io::Error::other("Session command queue unavailable"))?;
        if let Some(worker) = &self.thread {
            worker.thread().unpark();
        }
        Ok(result)
    }
    pub fn shutdown(mut self) -> io::Result<()> {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.thread.take() {
            worker.thread().unpark();
            worker
                .join()
                .map_err(|_| io::Error::other("Session worker panicked"))?;
        }
        Ok(())
    }
}
impl Drop for SessionWorker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = &self.thread {
            worker.thread().unpark();
        }
    }
}
