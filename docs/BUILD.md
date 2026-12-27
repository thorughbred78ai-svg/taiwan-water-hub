# Build

```bash
cargo test --locked
cargo build --release --locked
PORT=8936 ./target/release/taiwan-water-hub   # or BIND_ADDR=127.0.0.1:8936
```

Requires Rust stable and system `curl` at runtime. systemd units in
`systemd/` provide socket activation on 127.0.0.1:8936 with
`IDLE_TIMEOUT_SECS=600` and mimalloc purge settings. Bind failure exits
gracefully with code 1 and a hint to set PORT/BIND_ADDR.
