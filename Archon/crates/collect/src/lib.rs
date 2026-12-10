//! Collect, the step that records facts.
//!
//! Collect records agent sessions through one adapter per platform, keeps an
//! event view that is the same for every platform, captures repository
//! snapshots and file records, captures existing knowledge from each place
//! agents load it, takes in user input from the desktop app, and checks records
//! of things that can change. A record's bytes never change once written.
//! Collect interprets nothing and makes no model calls, so this crate never
//! depends on `archon-model-access` (COL-6, MDA-1).
//!
//! Design: `ideas/dream/005-design/collect.md`, requirements CLD-1 to CLD-6.
//! Delivered in milestone 2 for Claude Code and milestone 8 for Codex and
//! Cursor.
