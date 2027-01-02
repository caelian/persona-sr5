//! The server for the characters open in the app, over HTTP on this computer only.

use std::fmt::Write;
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use hyper::header::AUTHORIZATION;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{HeaderMap, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::sync::oneshot;

use crate::{Call, Server};

/// How much of a refused request is still read, and for how long.
const REST_BYTES: u64 = 4 * 1024 * 1024;
const REST_TIME: Duration = Duration::from_secs(5);

/// Serves on a thread of its own until it is dropped, which frees the port.
pub struct Listener {
    /// Dropping it ends the thread.
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop = None;
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

/// Serves whoever has the `token`; the calls come out of the receiver.
pub fn listen(port: u16, token: &str) -> io::Result<(Listener, UnboundedReceiver<Call>)> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    listener.set_nonblocking(true)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (calls, received) = unbounded_channel();
    let (stop, stopped) = oneshot::channel();
    let token: Arc<str> = token.into();
    let thread = std::thread::Builder::new()
        .name("agents".into())
        .spawn(move || {
            runtime.block_on(async {
                tokio::select! {
                    _ = stopped => (),
                    _ = serve(listener, token, Server::docked(calls)) => (),
                }
            })
        })?;
    let listener = Listener {
        stop: Some(stop),
        thread: Some(thread),
    };
    Ok((listener, received))
}

async fn serve(listener: TcpListener, token: Arc<str>, server: Server) -> io::Result<()> {
    let listener = tokio::net::TcpListener::from_std(listener)?;
    // By default it only takes requests addressed to this computer; web pages name their
    // origin, agents don't.
    let config = StreamableHttpServerConfig::default()
        .enforce_origin_validation()
        .with_legacy_session_mode(false)
        .with_json_response(true);
    let sessions = Arc::new(NeverSessionManager::default());
    let mcp = StreamableHttpService::new(move || Ok(server.clone()), sessions, config);
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            // Such as too many open connections.
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let (mcp, token) = (mcp.clone(), token.clone());
        let service = service_fn(move |request| {
            let (mcp, token) = (mcp.clone(), token.clone());
            async move {
                if !has_token(request.headers(), &token) {
                    let mut refused = Response::default();
                    *refused.status_mut() = StatusCode::UNAUTHORIZED;
                    return Ok::<_, std::convert::Infallible>(refused);
                }
                Ok(mcp.handle(request).await)
            }
        });
        tokio::spawn(async move {
            // It ends with an error when the agent just goes away.
            let served = http1::Builder::new()
                .timer(TokioTimer::new())
                .serve_connection(TokioIo::new(stream), service)
                .without_shutdown()
                .await;
            if let Ok(served) = served {
                close(served.io.into_inner()).await;
            }
        });
    }
}

/// Reads what is left of a request that was refused by its head: closing a connection with
/// unread data resets it, and the agent never sees the answer.
async fn close(mut stream: TcpStream) {
    stream.shutdown().await.ok();
    let mut rest = stream.take(REST_BYTES);
    let mut nowhere = tokio::io::sink();
    let read = tokio::io::copy(&mut rest, &mut nowhere);
    tokio::time::timeout(REST_TIME, read).await.ok();
}

fn has_token(headers: &HeaderMap, token: &str) -> bool {
    let given = headers.get(AUTHORIZATION).map(|v| v.as_bytes());
    let Some(given) = given.and_then(|v| v.strip_prefix(b"Bearer ")) else {
        return false;
    };
    // Takes as long however much of it is right.
    let differ = given.iter().zip(token.as_bytes());
    let differ = differ.fold(0, |differ, (a, b)| differ | (a ^ b));
    !token.is_empty() && given.len() == token.len() && differ == 0
}

/// A secret nobody can guess.
pub fn new_token() -> Result<String, String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.iter().fold(String::new(), |mut token, byte| {
        write!(token, "{byte:02x}").ok();
        token
    }))
}
