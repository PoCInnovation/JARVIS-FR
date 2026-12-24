use std::io;
use std::thread;

use jarvis_core::{CoreConfig, CoreServer};

pub fn start_ephemeral_server() -> (String, thread::JoinHandle<io::Result<()>>) {
    let server = CoreServer::bind(&CoreConfig::new("127.0.0.1", 0)).expect("bind server");
    let addr = server.local_addr().expect("local addr").to_string();
    let handle = thread::spawn(move || server.serve_one());
    (addr, handle)
}
