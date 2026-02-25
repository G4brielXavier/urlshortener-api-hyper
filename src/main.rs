mod model;
mod state;
mod router;
mod bodies;
mod logs;
mod handlers;
mod crypto;

use std::error::Error;
use std::net::SocketAddr;

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

use state::UrlState;
use router::router;
use logs::{elog, log};


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {

    let addr = SocketAddr::from(([127, 0, 0, 1], 3003));
    let listener = TcpListener::bind(addr).await?;

    let state : UrlState = Default::default();

    log("Server running on http://127.0.0.1:3003", "main");

    loop {
        let ( stream, _ ) = listener.accept().await?;
        let io = TokioIo::new(stream);
        
        let state = state.clone();

        tokio::task::spawn(async move {
            
            let state = state.clone();

            if let Err(e) = http1::Builder::new().serve_connection(io, service_fn(move |req| router(req, state.clone()))).await {
                elog("Serving error", "main/serve_connection");
            }
            
        });
    }

}
