use http_body_util::Full;
use hyper::Response;
use hyper::body::Bytes;



pub async fn get_id_from_path(path: &String) -> Option<u64> {

    if let Some(id_string) = path.strip_prefix("/") {
        if let Ok(id) = id_string.parse::<u64>() {
            Some(id)
        } else { None }
    } else { None }

}



pub async fn build_response_from_byte(bytes: Bytes) -> Response<Full<Bytes>> {

    let res = Response::new(Full::new(bytes));
    res

}

pub async fn build_response_from_byte_headers(bytes: Bytes) -> Response<Full<Bytes>> {

    let mut res = Response::new(Full::new(bytes));
    res.headers_mut().insert(hyper::header::CONTENT_TYPE, "application/json".parse().unwrap());
    res

}

pub async fn build_response_from_string(string: &'static str) -> Response<Full<Bytes>> {

    let res = Response::new(Full::new(Bytes::from(string)));
    res

}

pub async fn build_full_from_string(string: &'static str) -> Full<Bytes> {

    let res = Full::new(Bytes::from(string));
    res

}


pub async fn build_response_for_error(status: u16, body: Full<Bytes>) -> Response<Full<Bytes>> {

    let res = Response::builder()
        .status(status)
        .body(body)
        .unwrap();

    res

}