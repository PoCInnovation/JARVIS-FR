use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use crate::config::CoreConfig;
use crate::http::handle_connection;

const MAX_CONCURRENT_CONNECTIONS: usize = 64;
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);
const ACCEPT_ERROR_BACKOFF: Duration = Duration::from_millis(50);

pub struct ConnectionPermit {
    active: Arc<AtomicUsize>,
}

impl ConnectionPermit {
    pub fn try_acquire(active: &Arc<AtomicUsize>, limit: usize) -> Option<Self> {
        let mut current = active.load(Ordering::Relaxed);
        loop {
            if current >= limit {
                return None;
            }
            match active.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    return Some(Self {
                        active: Arc::clone(active),
                    });
                }
                Err(actual) => current = actual,
            }
        }
    }
}

impl Drop for ConnectionPermit {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::AcqRel);
    }
}

pub(crate) fn configure_stream(stream: &TcpStream, timeout: Duration) -> io::Result<()> {
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))
}

pub struct CoreServer {
    listener: TcpListener,
}

impl CoreServer {
    pub fn bind(config: &CoreConfig) -> io::Result<Self> {
        let listener = TcpListener::bind(config.bind_addr())?;
        Ok(Self { listener })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn serve_one(&self) -> io::Result<()> {
        let (stream, _) = self.listener.accept()?;
        configure_stream(&stream, CONNECTION_TIMEOUT)?;
        handle_connection(stream)
    }

    pub fn run(&self) -> io::Result<()> {
        let active = Arc::new(AtomicUsize::new(0));
        for incoming in self.listener.incoming() {
            match incoming {
                Ok(stream) => {
                    let Some(permit) =
                        ConnectionPermit::try_acquire(&active, MAX_CONCURRENT_CONNECTIONS)
                    else {
                        eprintln!("connection limit reached ({MAX_CONCURRENT_CONNECTIONS})");
                        continue;
                    };
                    if let Err(err) = configure_stream(&stream, CONNECTION_TIMEOUT) {
                        eprintln!("stream configuration error: {err}");
                        continue;
                    }
                    let spawn_result = thread::Builder::new().spawn(move || {
                        let _permit = permit;
                        if let Err(err) = handle_connection(stream)
                            && !matches!(
                                err.kind(),
                                io::ErrorKind::BrokenPipe
                                    | io::ErrorKind::ConnectionReset
                                    | io::ErrorKind::TimedOut
                                    | io::ErrorKind::WouldBlock
                            )
                        {
                            eprintln!("connection error: {err}");
                        }
                    });
                    if let Err(err) = spawn_result {
                        eprintln!("thread spawn error: {err}");
                    }
                }
                Err(err) => {
                    eprintln!("accept error: {err}");
                    thread::sleep(ACCEPT_ERROR_BACKOFF);
                }
            }
        }
        Ok(())
    }
}
