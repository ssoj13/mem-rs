# mem-rs

Typed, scoped memory for agents, on SQLite.

What an agent learns in one session is worth nothing if the next one cannot find
it. This is the store behind that - and only the store: it knows nothing about
MCP, HTTP or any transport, so each consumer puts its own surface on top and
they share one definition of what a memory is.

## Model

| Concept | Values |
|---|---|
| Record type | `fact`, `decision`, `episode`, `task`, `artifact`, `summary` |
| Visibility | `session` -> `topic` -> `workspace` |
| Relations | typed links between records, so memory is a graph rather than a list |
| Access mode | `allow_all`, `enforce_private_only`, `enforce_visibility` |

A record carries its scope, the actor that wrote it, content and metadata.
Search and per-level summaries come with it.

## Use

```toml
[dependencies]
mem-rs = { git = "https://github.com/ssoj13/mem-rs" }
```

```rust,no_run
use std::path::PathBuf;
use mem_rs::{MemoryAccessMode, SqliteMemoryStore};

# async fn example() -> anyhow::Result<()> {
let store = SqliteMemoryStore::new(
    PathBuf::from("memory.db"),
    MemoryAccessMode::EnforcePrivateOnly,
)?;
# Ok(())
# }
```

Every call is `async` and offloads its blocking SQLite work with
`spawn_blocking`, so it never stalls a caller's reactor: `put`, `get`, `search`,
`update`, `link`, `get_summary`.

An **empty query lists rather than searches** - every record the scope, type,
tag and visibility filters allow, newest first. That is how a caller asks "what
is remembered here"; a surface that would rather not offer an unfiltered list
can refuse an empty query before calling.

## Notes

- `rusqlite` is built with `bundled`, so SQLite compiles from source: nothing to
  install, but a C compiler is needed to build.
- `r2d2_sqlite` is deliberately absent. It pins `rusqlite` to ^0.39; the pool
  manager here is this crate's own `SqliteManager`.

## Provenance

Extracted from [`filesystem-mcp-rs`](https://github.com/ssoj13/filesystem-mcp-rs)
(`src/tools/memory_v2`), where it grew and was proven first, so that
`oh-my-harness` and anything else could reuse it rather than copy it. The MCP
argument structs and tool wrappers stay with each consumer; this crate is the
types and the store.

## License

MIT
