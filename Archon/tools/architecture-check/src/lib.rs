//! Checks the workspace's crate dependencies against the rules in
//! `docs/architecture.md`, which guard principle 19, STO-9, COL-6, and MDA-1.
//!
//! The crate holds only tests and ships nothing. `cargo test --workspace` runs
//! the check against the manifests of every workspace member.
//!
//! The check sees the dependencies a manifest declares, of every kind and for
//! every target. It cannot see a process or a network connection opened through
//! the standard library or through a feature of a general crate such as tokio.

#[cfg(test)]
mod check;
#[cfg(test)]
mod dependency_graph;
#[cfg(test)]
mod rules;
#[cfg(test)]
mod violation;
