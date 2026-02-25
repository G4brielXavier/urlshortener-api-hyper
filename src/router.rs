
use std::convert::Infallible;

use hyper::{Method, Request, Response, StatusCode};
use http_body_util::{Full};
use hyper::body::{Bytes, Incoming};



use crate::state::UrlState;

use crate::bodies::{
    build_response_from_string, 
    get_id_from_path
};

use crate::handlers::{
    get_all_links,
    new_link,
    encode_link,
    remove_link
};

use crate::logs::{log_s};



pub async fn router(req: Request<Incoming>, state: UrlState) -> Result<Response<Full<Bytes>>, Infallible> {

    let method = req.method();
    let path = req.uri().path().to_string();

    log_s(format!("Client has called {} {}", method, path), "router");

    match (method, path.as_str()) {

        (&Method::GET, "/") => get_all_links(state).await,
        (&Method::POST, "/") => new_link(req, state).await,

        _ => {

            
            if method == Method::GET {
                
                // GET /:id -> Return and encode the link
                if let Some(id) = get_id_from_path(&path).await {
                    return encode_link(state, id).await
                }

            }

            if method == Method::DELETE {

                if let Some(id) = get_id_from_path(&path).await {
                    return remove_link(state, id).await
                }

            }





            const RESPONSE_NOT_FOUND : &'static str = "UrlShortenerAPI [type:err] [from:router] -- Not found";
            let mut res = build_response_from_string(RESPONSE_NOT_FOUND).await;
            *res.status_mut() = StatusCode::NOT_FOUND;
            Ok(res)
        }

    }

}