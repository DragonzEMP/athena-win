use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use futures_util::StreamExt;
use parking_lot::RwLock;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::accept_async;

use super::{MediaProvider, MediaSource, NowPlaying};
use crate::media::runtime;
use crate::media::smtc::now_ms;

const BRIDGE_PORT: u16 = 4181;

pub struct BridgeServer {
    snapshot: RwLock<NowPlaying>,
    clients: AtomicUsize,
}

impl BridgeServer {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            snapshot: RwLock::new(NowPlaying::default()),
            clients: AtomicUsize::new(0),
        })
    }

    pub fn client_count(&self) -> usize {
        self.clients.load(Ordering::Relaxed)
    }

    pub fn start(self: &Arc<Self>) {
        let this = self.clone();
        runtime::spawn(async move {
            let addr: SocketAddr = format!("127.0.0.1:{BRIDGE_PORT}")
                .parse()
                .expect("bridge addr");
            let listener = match TcpListener::bind(addr).await {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("bridge bind failed: {e}");
                    return;
                }
            };
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    continue;
                };
                let server = this.clone();
                runtime::spawn(async move {
                    server.clients.fetch_add(1, Ordering::Relaxed);
                    handle_client(stream, server.clone()).await;
                    server.clients.fetch_sub(1, Ordering::Relaxed);
                });
            }
        });
    }
}

impl MediaProvider for Arc<BridgeServer> {
    fn id(&self) -> MediaSource {
        MediaSource::Youtube
    }

    fn snapshot(&self) -> NowPlaying {
        self.snapshot.read().clone()
    }

    fn play_pause(&self) {}

    fn next(&self) {}

    fn previous(&self) {}
}

async fn handle_client(stream: TcpStream, server: Arc<BridgeServer>) {
    let ws = match accept_async(stream).await {
        Ok(w) => w,
        Err(_) => return,
    };
    let (_write, mut read) = ws.split();
    while let Some(msg) = read.next().await {
        let msg = match msg {
            Ok(m) => m,
            Err(_) => break,
        };
        if msg.is_text() {
            if let Ok(mut np) = serde_json::from_str::<NowPlaying>(msg.to_text().unwrap_or("")) {
                np.updated_at = now_ms();
                if np.source == MediaSource::None {
                    np.source = MediaSource::Youtube;
                }
                *server.snapshot.write() = np;
            }
        }
    }
}