# nonpoison
![Release version][ReleaseBadge] ![No AI][NoAIBadge]

Non-poisoning synchronization primitives.

These are wrappers around standard types. If/when [`sync_nonpoison`](https://github.com/rust-lang/rust/issues/134645) is stabilized, then this crate will be deprecated and rely on those types instead.

### Features
If the `serde` feature is enabled, then `Mutex` and `RwLock` will implement [`Serialize`](https://docs.rs/serde/latest/serde/trait.Serialize.html) and [`Deserialize`](https://docs.rs/serde/latest/serde/trait.Deserialize.html).

[ReleaseBadge]: https://img.shields.io/github/v/release/Purpzie/nonpoison
[NoAIBadge]: https://img.shields.io/badge/No_AI-green.svg?logo=data:image/svg%2bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIyNzYiIGhlaWdodD0iMjc2Ij48Y2lyY2xlIGN4PSIxMzgiIGN5PSIxMzgiIHI9IjEyMCIgZmlsbD0iIzAwMCIvPjxjaXJjbGUgY3g9IjEzOCIgY3k9IjEzOCIgcj0iMTI0IiBzdHJva2U9IiNCMzAwMDAiIHN0cm9rZS13aWR0aD0iMjgiIGZpbGw9Im5vbmUiLz48cmVjdCB4PSI4MCIgeT0iMTQiIHdpZHRoPSIzMiIgaGVpZ2h0PSIyNDIiIGZpbGw9IiNGRkYiIHRyYW5zZm9ybT0ic2tld1goLTkpIi8+PHJlY3QgeD0iOTIiIHk9IjE0IiB3aWR0aD0iMzIiIGhlaWdodD0iMjQyIiBmaWxsPSIjRkZGIiB0cmFuc2Zvcm09InNrZXdYKDkpIi8+PHJlY3QgeD0iNzgiIHk9IjE3MyIgd2lkdGg9IjUwIiBoZWlnaHQ9IjMyIiBmaWxsPSIjRkZGIi8+PHJlY3QgeD0iMTgwIiB5PSIxNSIgd2lkdGg9IjM2IiBoZWlnaHQ9IjIzMCIgZmlsbD0iI0ZGRiIvPjxjaXJjbGUgY3g9IjEzOCIgY3k9IjEzOCIgcj0iMTI0IiBzdHJva2U9IiNCMzAwMDAiIHN0cm9rZS13aWR0aD0iMjgiIGZpbGw9Im5vbmUiIHN0cm9rZS1kYXNoYXJyYXk9IjM5MCIvPjxsaW5lIHgxPSI0NSIgeTE9IjQ1IiB4Mj0iMjMxIiB5Mj0iMjMxIiBzdHJva2U9IiNCMzAwMDAiIHN0cm9rZS13aWR0aD0iMjIiLz48L3N2Zz4=
