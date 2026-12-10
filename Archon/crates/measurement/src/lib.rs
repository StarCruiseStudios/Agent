//! Measurement, which measures the effect of a proposed or published change.
//!
//! Measurement replays comparable past tasks in two arms, with and without a
//! change, from each task's recorded starting state inside a container, and
//! compares metrics after publication. A measurement adds no support to any
//! claim (MSD-1), and every measurement names the changes and records it rests
//! on (MSD-2).
//!
//! Builds on Approve, Analyze, Link, and Collect. Design:
//! `ideas/dream/005-design/measurement.md`, requirements MSD-1 to MSD-4.
//! Delivered in milestone 7 for Claude Code and milestone 8 for Codex and
//! Cursor.
