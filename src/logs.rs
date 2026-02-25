


pub fn elog(msg: &'static str, from: &'static str) {
    eprintln!("UrlShortenerAPI [type:err] [from:{}] -- {}", from, msg);
}

pub fn log(msg: &'static str, from: &'static str) {
    println!("UrlShortenerAPI [type:log] [from:{}] -- {}", from, msg);
}

pub fn log_s(msg: String, from: &'static str) {
    println!("UrlShortenerAPI [type:log] [from:{}] -- {}", from, msg);
}