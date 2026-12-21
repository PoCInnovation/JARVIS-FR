use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

use jarvis_core::{ConnectionPermit, CoreConfig, CoreServer, check_health};

#[test]
fn connection_permit_enforces_limit_and_releases_on_drop() {
    let active = Arc::new(AtomicUsize::new(0));
    let p1 = ConnectionPermit::try_acquire(&active, 2).expect("first permit");
    let p2 = ConnectionPermit::try_acquire(&active, 2).expect("second permit");
    assert!(ConnectionPermit::try_acquire(&active, 2).is_none());

    drop(p1);
    let p3 = ConnectionPermit::try_acquire(&active, 2).expect("third permit after drop");
    assert_eq!(active.load(Ordering::Acquire), 2);
    drop(p2);
    drop(p3);
    assert_eq!(active.load(Ordering::Acquire), 0);
}

#[test]
fn run_serves_concurrent_health_requests() {
    let server = CoreServer::bind(&CoreConfig::new("127.0.0.1", 0)).expect("bind server");
    let addr = server.local_addr().expect("local addr").to_string();
    thread::spawn(move || {
        let _ = server.run();
    });

    let barrier = Arc::new(Barrier::new(4));
    let clients: Vec<_> = (0..4)
        .map(|_| {
            let target = addr.clone();
            let start = Arc::clone(&barrier);
            thread::spawn(move || {
                start.wait();
                check_health(&target)
            })
        })
        .collect();

    for client in clients {
        assert!(client.join().expect("client thread").is_ok());
    }
}
