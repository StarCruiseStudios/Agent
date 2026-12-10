//! Exposure, which makes published outputs available to agents.
//!
//! Exposure writes managed files where each platform loads knowledge, keeps
//! the published-outputs directory, writes approved existing knowledge back to
//! its location without overwriting a hand edit, and provides the read-only
//! tools of the MCP server that the `archon-mcp` process serves. Agents are
//! offered only current versions, and only for work that an output's applied
//! scopes cover (EXD-1, EXD-2).
//!
//! Builds on Approve, with the tags of work from Analyze and Collect. Design:
//! `ideas/dream/005-design/exposure.md`, requirements EXD-1 to EXD-6.
//! Delivered in milestone 6 for Claude Code and milestone 8 for Codex and
//! Cursor.
