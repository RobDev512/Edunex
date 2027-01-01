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
    pub fn start(manager: SessionManager) -> io::Result<Self> {
        Self::launch(manager, None)
    }
    #[cfg(debug_assertions)]
    pub fn start_loopback(
        manager: SessionManager,
        identity: edunex_protocol::DeviceIdentity,
        port: u16,
    ) -> io::Result<Self> {
        if port == 0
            || identity.role != edunex_protocol::DeviceRole::Student
            || !identity.is_valid()
        {
            return Err(io::Error::other("Invalid laboratory endpoint"));
        }
        Self::launch(
            manager,
            Some(crate::DiscoveredDevice {
                identity,
                addresses: vec![([127, 0, 0, 1], port).into()],
                service_name: "local-lab".into(),
            }),
        )
    }
    fn launch(
        mut manager: SessionManager,
        local: Option<crate::DiscoveredDevice>,
    ) -> io::Result<Self> {
        manager.track_all()?;
        let browser = if local.is_some() {
            None
        } else {
            Some(DiscoveryBrowser::new()?)
        };
        let stop = Arc::new(AtomicBool::new(false));
        let snapshot = Arc::new(Mutex::new(manager.snapshot()));
        let (commands, receiver) = mpsc::sync_channel::<Revocation>(32);
        let worker_stop = Arc::clone(&stop);
        let worker_snapshot = Arc::clone(&snapshot);
        let thread = thread::Builder::new()
            .name("edunex-sessions".into())
            .spawn(move || {
                let mut discovered: Vec<_> = local.into_iter().collect();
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
                    if let Some(browser) = &browser
                        && Instant::now() >= next_scan
                    {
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

#[cfg(all(test, debug_assertions))]
mod local_tests {
    use super::*;
    use crate::{CertificateAuthority, EnrolledListener, TrustRegistry};
    use edunex_protocol::{DeviceIdentity, DeviceRole};
    #[test]
    fn loopback_worker_authenticates_and_revokes() {
        let identity = |role| DeviceIdentity {
            installation_id: Uuid::new_v4(),
            role,
            device_name: "Edunex".into(),
        };
        let t = identity(DeviceRole::Teacher);
        let s = identity(DeviceRole::Student);
        let id = s.installation_id;
        let ca = CertificateAuthority::generate().unwrap();
        let tc = ca.issue(&t).unwrap();
        let sc = ca.issue(&s).unwrap();
        let mut tr = TrustRegistry::new(t.clone()).unwrap();
        let mut sr = TrustRegistry::new(s.clone()).unwrap();
        tr.enroll(s.clone(), sc.certificate().to_vec()).unwrap();
        sr.enroll(t, tc.certificate().to_vec()).unwrap();
        let listener = EnrolledListener::bind(([127, 0, 0, 1], 0).into(), &sc, &sr).unwrap();
        let port = listener.local_address().unwrap().port();
        let server = thread::spawn(move || {
            let mut session = listener.accept(&sr).unwrap();
            while session.respond_to_ping(&sr).is_ok() {}
        });
        let manager = SessionManager::new(tc, tr).unwrap();
        let worker = SessionWorker::start_loopback(manager, s, port).unwrap();
        let until = Instant::now() + Duration::from_secs(8);
        while !worker
            .snapshot()
            .unwrap()
            .contains(&(id, ConnectionStatus::Online))
        {
            assert!(Instant::now() < until, "No authenticated heartbeat");
            thread::sleep(Duration::from_millis(30));
        }
        worker
            .revoke(id)
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert!(
            worker
                .snapshot()
                .unwrap()
                .contains(&(id, ConnectionStatus::Revoked))
        );
        worker.shutdown().unwrap();
        server.join().unwrap();
    }
}
