# Turso's fork of prost

This repository is a fork of [prost](https://github.com/tokio-rs/prost) 0.13.5.
Turso uses it to decode the PostgreSQL parse trees of
[libpg_query](https://github.com/pganalyze/libpg_query), which nest more deeply
than the default recursion limit of 100 allows.

The changes are on the `turso-main` branch, after the `v0.13.5` release commit:

- `prost-derive/src/lib.rs`: the generated `merge` of a oneof calls a separate
  function for each variant. A large oneof then needs less stack for each
  nested message, also in debug builds.
- `prost/src/decode_options.rs`, `prost/src/message.rs`: `DecodeOptions`,
  `Message::decode_with_options`, `Message::merge_with_options` and their
  length-delimited forms set the recursion limit of one decode call.
- `prost/src/encoding.rs`, `prost/Cargo.toml`: with the `stack-check` feature,
  `DecodeOptions::stack_reserve` checks the remaining stack before each nested
  message. The `no-recursion-limit` feature turns off only the count, not
  this check.
- `.github/workflows/ci.yml`: CI runs on `turso-main` too, and tests the
  `stack-check` feature with and without `no-recursion-limit`.
- `prost/src/error.rs`: `DecodeError::is_depth_limit` tells a depth error from
  other decode errors.

Without options, decoding behaves as in prost 0.13.5. The changed files remain
under the Apache License, Version 2.0, in `LICENSE`.
