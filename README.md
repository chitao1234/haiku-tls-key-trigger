# Haiku TLS Key Trigger

This is a minimal synthetic reproducer for Rust's pthread-key based TLS backend
on Haiku hosts.

The `tls_bomb_macro` proc macro touches many distinct `thread_local!` statics
during macro expansion. Because proc macros execute inside the host `rustc`
process, those TLS keys are allocated from rustc's process-wide pthread key
table.

On stock Haiku Rust, where `target_thread_local` is not enabled and
`PTHREAD_KEYS_MAX` is 256, this should abort with:

```text
fatal runtime error: out of TLS keys
```

Run on Haiku:

```sh
cd tls-key-trigger
TLS_BOMB_KEYS=300 cargo run -p trigger
```

To find the boundary:

```sh
TLS_BOMB_KEYS=240 cargo clean
TLS_BOMB_KEYS=240 cargo run -p trigger
```

The environment variable is consumed by the proc-macro crate's build script, so
use `cargo clean -p tls_bomb_macro` or `cargo clean` when changing it.

Observed on Haiku `hrev57937+129` with stock `rustc 1.96.1`:

```text
TLS_BOMB_KEYS=233 cargo run -p trigger  # succeeds
TLS_BOMB_KEYS=234 cargo run -p trigger  # fatal runtime error: out of TLS keys
TLS_BOMB_KEYS=300 cargo run -p trigger  # fatal runtime error: out of TLS keys
```
