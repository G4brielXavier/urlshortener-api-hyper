# UrlShortenerAPI - An API for short urls with Hyper

*IT JUST FOR MY STUDIES AND LEARNINGS WITH RUST.*

An RESTfull API designed in Rust, using **Hyper**, **Tokio** and **serde_json**.

Simple, fast and perfect for who want learn how works the basic flow of GET, POST and DELETE using sharing state with `Arc<RwLock<>>`.

### Stacks used
- Rust
- Tokio (async runtime)
- Hyper (HTTP Server)
- serde / serde_json (JSON serialization)
- Ring (cryptograph and UUID)
- Arc + RwLock (safe shard state between threads)

### Project's Structure

```
src/
 └── bodies.rs
 ├── handlers.rs
 ├── main.rs
 ├── model.rs
 ├── router.rs
 ├── logs.rs
 ├── state.rs
```

- `bodies.rs` -> Functions to build responses `Response<Full<Bytes>>`
- `handlers.rs` -> API Functions that are called `router`, each function is to each method (GET, POST, ...)
- `model.rs` -> Struct `URL`
- `router.rs` -> Function that match methods like GET, POST and DELETE and execute function from `handlers.rs`
- `logs.rs` -> Functions to log/println informations
- `state.rs` -> `UrlState` using `Arc<RwLock<HashMap<String, URL>>>`
- `main.rs` -> Server `#[tokio::main]` with `tokio::task::spawn` and listener


### URL model

```rust
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct URL {
    pub link: String
}
```

### Routes

| Método | Rota    | Descrição                   |
| ------ | ------- | --------------------------- |
| GET    | `/`     | Return all links            |
| GET    | `/{id}` | Return and encode an link   |
| POST   | `/`     | Create a new link           |
| DELETE | `/{id}` | Remove a link               |


### How to run

1. Install Rust (nightly or stable)
2. Run:
   ```bash
   > cargo run
   UrlShortenerAPI [type:log] [from:main] -- Server running on http://127.0.0.1:3003
   ```

The API rises in:

```bash
http://127.0.0.1:3003/
```

Response (if you already used POST):

```json
[
    {
        "292817": {
            "link": "https://urs_short.com"
        }
    }
]
```


### POST /

```code
POST http://127.0.0.1:3003/
Content-Type: application/json

{
    "092912": {
        "link": "https://link.com"
    }
}
```


### GET /092912

```
GET http://127.0.0.1:3003/092912

{
    "status": "encoded",
    "result": {
        "link": "https://link.com"
    }
}
```


### DELETE /092912

```
DELETE http://127.0.0.1:3003/092912

{
    "status": "removed",
    "link": {
        "object": {
            "link": "https://link.com"
        }
    }
}
```


### Main learnings
- How uses `Arc<RwLock<T>>` with Hyper.
- How to deal with futures async without block a thread.
- How to parser a dynamic endpoint (ex: `/123`).
- How to assembly JSON responses with Hyper.