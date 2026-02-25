use std::convert::Infallible;

use hyper::{Request, Response};
use hyper::body::{Bytes, Incoming};

use http_body_util::{Full, BodyExt};

use crate::model::URL;
use crate::state::UrlState;

use crate::bodies::{
    build_response_from_byte_headers,
    build_full_from_string,
    build_response_for_error
};

use crate::crypto::gen_url_code;




pub async fn get_all_links(state: UrlState) -> Result<Response<Full<Bytes>>, Infallible> {

    let links = state.read().await;

    let json_string = match serde_json::to_string(&*links) {
        Ok(j) => j,
        Err(_) => return Ok(
            build_response_for_error(
                404,
                build_full_from_string("Invalid JSON").await
            ).await
        )
    };

    let bytes_slice = Bytes::from(json_string);

    let res = build_response_from_byte_headers(bytes_slice).await;

    Ok(res)

}



pub async fn new_link(req: Request<Incoming>, state: UrlState) -> Result<Response<Full<Bytes>>, Infallible> {

    let body_bytes = match req.into_body().collect().await {
        Ok(c) => c.to_bytes(),
        Err(_) => return Ok(
            build_response_for_error(
                404,
                build_full_from_string("Invalid Body").await
            ).await
        ),
    };

    // new link to add
    let new_link: URL = match serde_json::from_slice(&body_bytes) {
        Ok(l) => l,
        Err(_) => return Ok(
            build_response_for_error(
                404,
                build_full_from_string("Invalid JSON").await
            ).await
        )    
    };

    // crypto code generated with RING
    let urlcode: String = gen_url_code();
    {
        let mut links = state.write().await;
        links.insert(urlcode.clone(), new_link.clone());
    }

    let res_json = serde_json::json!({
        "status": "created",
        "received": {
            "code": urlcode,
            "link": new_link
        }
    });

    let bytes_slices = Bytes::from(res_json.to_string());
    let res = build_response_from_byte_headers(bytes_slices).await;
    
    Ok(res)

}



pub async fn encode_link(state: UrlState, id: u64) -> Result<Response<Full<Bytes>>, Infallible> {

    let links = state.read().await;

    let link = match links.get_key_value(&id.to_string()) {
        Some(l) => l,
        None => return Ok(
            build_response_for_error(
                404,
                build_full_from_string("Link not found!").await
            ).await
        )   
    };

    let res_json = serde_json::json!({
        "status": "encoded",
        "result": link.1.link
    });

    let bytes_slice = Bytes::from(res_json.to_string());
    let res = build_response_from_byte_headers(bytes_slice).await;
    Ok(res)

}



pub async fn remove_link(state: UrlState, id: u64) -> Result<Response<Full<Bytes>>, Infallible> {

    let mut links = state.write().await;

    if let Some(url) = links.remove(&id.to_string()) {

        let res_json = serde_json::json!({
            "status": "removed",
            "object": url
        });

        let bytes_slice = Bytes::from(res_json.to_string());
        let res = build_response_from_byte_headers(bytes_slice).await;
        Ok(res)

    } else {
        return Ok(
            build_response_for_error(
                404,
                build_full_from_string("Link not found!").await
            ).await
        )   
    }
}