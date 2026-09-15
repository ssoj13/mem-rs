//! Typed, scoped memory for agents.
//!
//! What an agent learns in one session is worth nothing if the next one cannot
//! find it. This crate is the store behind that: records with a type
//! (`fact`, `decision`, `episode`, `task`, `artifact`, `summary`), a visibility
//! level (`session`, `topic`, `workspace`), relations between them, and search.
//!
//! It deliberately knows nothing about MCP, HTTP or any transport. Each
//! consumer puts its own surface on top - filesystem-mcp-rs exposes the `mem_*`
//! tools, oh-my-harness injects workspace-level records at session start - and
//! they share this one definition of what a memory is.
//!
//! Extracted from `filesystem-mcp-rs/src/tools/memory_v2`, where it grew and
//! was proven first.
//!
//! ```no_run
//! use std::path::PathBuf;
//! use mem_rs::{MemoryAccessMode, SqliteMemoryStore};
//!
//! # fn main() -> anyhow::Result<()> {
//! // The access mode decides what a caller may see beyond its own records.
//! let store = SqliteMemoryStore::new(
//!     PathBuf::from("memory.db"),
//!     MemoryAccessMode::EnforcePrivateOnly,
//! )?;
//! # Ok(())
//! # }
//! ```
//!
//! Every call is `async` and offloads the blocking SQLite work with
//! `spawn_blocking`, so it never stalls a caller's reactor:
//! [`SqliteMemoryStore::put`], [`get`](SqliteMemoryStore::get),
//! [`search`](SqliteMemoryStore::search), [`update`](SqliteMemoryStore::update),
//! [`link`](SqliteMemoryStore::link) and
//! [`get_summary`](SqliteMemoryStore::get_summary).

pub mod sqlite;
pub mod types;

pub use sqlite::SqliteMemoryStore;
pub use types::{
    DeleteRequest, DeleteResponse,
    ActorContext, ActorType, GetRequest, GetResponse, GetSummaryRequest, GetSummaryResponse,
    LinkRequest, LinkResponse, MemoryAccessMode, MemoryItem, MemoryItemInput, MemoryItemType,
    MemoryRelation, MemoryRelationInput, PutRequest, PutResponse, ScopeRef, SearchRequest,
    SearchResponse, SummaryRef, UpdateRequest, UpdateResponse, Visibility,
};
