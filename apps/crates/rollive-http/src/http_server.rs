use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto;
use hyper_util::service::TowerToHyperService;
use rustls::ServerConfig;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use tokio_rustls::TlsAcceptor;

/// Serves `app` on its own runtime; the server stops when dropped.
#[derive(Debug)]
pub struct HttpServer {
    addr: SocketAddr,
    runtime: Option<Runtime>,
}

impl HttpServer {
    pub fn start(addr: SocketAddr, app: Router) -> std::io::Result<Self> {
        Self::spawn(addr, |listener| async move {
            let _ = axum::serve(listener, app).await;
        })
    }

    /// Serves `app` over HTTPS with `tls`.
    pub fn start_tls(
        addr: SocketAddr,
        app: Router,
        tls: Arc<ServerConfig>,
    ) -> std::io::Result<Self> {
        Self::spawn(addr, |listener| async move {
            let acceptor = TlsAcceptor::from(tls);
            while let Ok((stream, _)) = listener.accept().await {
                let (acceptor, app) = (acceptor.clone(), app.clone());
                tokio::spawn(async move {
                    let Ok(stream) = acceptor.accept(stream).await else {
                        return;
                    };
                    let _ = auto::Builder::new(TokioExecutor::new())
                        .serve_connection_with_upgrades(
                            TokioIo::new(stream),
                            TowerToHyperService::new(app),
                        )
                        .await;
                });
            }
        })
    }

    fn spawn<F, Fut>(addr: SocketAddr, serve: F) -> std::io::Result<Self>
    where
        F: FnOnce(TcpListener) -> Fut,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let runtime = Runtime::new()?;
        // Bound without the runtime so starting works inside another one, as async commands do.
        let listener = std::net::TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let listener = {
            let _entered = runtime.enter();
            TcpListener::from_std(listener)?
        };
        runtime.spawn(serve(listener));
        Ok(Self {
            addr,
            runtime: Some(runtime),
        })
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }
}

impl Drop for HttpServer {
    fn drop(&mut self) {
        // A blocking shutdown would panic when the last handle drops inside an async task.
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}
