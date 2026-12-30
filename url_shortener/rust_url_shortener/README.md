# Rust URL shortener exercise

A local HTTP redirect server built with the Rust standard library and no external crates. It generates short codes for two URLs at startup and serves redirects one connection at a time. [`reference_url_shortener.rs`](../reference_url_shortener.rs) was a reference for the in-memory mapping and Base62 encoding, not part of this implementation.

## Run the demo

From the repository root:

```sh
devenv shell -- cargo run --manifest-path url_shortener/rust_url_shortener/Cargo.toml
```

Visit `http://127.0.0.1:8081/Z` and then `http://127.0.0.1:8081/10` without restarting the server. The browser should navigate to two different destinations. To inspect the `302` and `Location` header without following the redirect, run `curl -i http://127.0.0.1:8081/Z` in another terminal. Stop the server with Ctrl+C.

## What we built and learned

1. **In-memory lookup.** A `HashMap<String, String>` maps a short code to its full destination URL. `insert` returns the *previous* value, so `None` is normal for a new key. `get` returns the *current* value, if any. Inserting an existing key replaces its destination.
2. **Base62 codes.** Encode a numeric ID by taking the remainder modulo 62 for the rightmost digit and carrying the quotient into the next pass. Reverse the collected digits at the end. For example, `61` becomes `Z` and `62` becomes `10`. The map uses those strings directly; lookup doesn't need to decode them.
3. **HTTP over TCP.** `TcpListener` accepts a connection, and `BufReader` reads the first request line, such as `GET /Z HTTP/1.1`. The handler extracts `/Z`, strips the slash, and looks up `Z`. On a hit, `format!` builds a `302 Found` response with a `Location` header, and `write_all` sends it. The browser follows the redirect; the server doesn't fetch the destination.
4. **Connection handling and control flow.** `main` owns the map and listener. Each call to `handle_connection` owns one stream and borrows the map. A `return` inside the handler ends that call, not the accept loop, so `main` can take the next connection. I/O methods return a `Result`; the current demo uses `expect`, so an I/O error can still stop the server.

The current demo only parses the request line, doesn't send a `404` for unknown codes, and doesn't let clients create links. Those are deliberate limits of this exercise, not production behavior.

## Possible next steps and production architecture

- **Concurrency.** For the std-only follow-up, use `std::thread::spawn` per connection and share the read-only map with `Arc<HashMap<...>>`. No `Mutex` is needed while the map is immutable. This removes the demo's one-client-at-a-time bottleneck. For production, use an HTTP server library or framework with bounded concurrency, request size limits, timeouts, and per-connection error handling. Don't let an unlimited number of clients spawn threads.
- **Link creation and persistence.** Add an endpoint to create links and validate destinations before putting them in a `Location` header. Store code-to-URL mappings in a durable database with a unique constraint on the code. If multiple instances can create links, allocate IDs through the shared database instead of using a separate counter in each process. Add backups and test restores so existing short links survive failures, not just restarts.
- **Custom aliases.** Keep Base62 for automatically generated codes. If a user picks an alias like `rust-basics`, skip encoding and store the alias directly as the lookup key for `/rust-basics`. Require a non-empty single path segment made of ASCII letters, digits, hyphens, or underscores. Custom and generated codes share the same namespace: reject an alias that's already taken, or try the next ID if a generated code collides. Never overwrite an existing link.
- **Deployability.** Make the bind address, port, public base URL, and database connection configurable. Run behind a TLS-terminating proxy or managed load balancer, and add health checks, graceful shutdown, and logs and metrics for redirect traffic and errors. With mappings in shared storage, multiple app instances can serve the same links without each keeping its own copy as the source of truth.
