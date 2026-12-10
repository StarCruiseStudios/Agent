//! Analyze, the step that derives knowledge from the associated record.
//!
//! Analyze keeps a dependency index, derives rule-based facts, traces claims to
//! their sources, runs opportunity detectors, investigates promising
//! opportunities with model judgment, decides sameness, applies the fixed
//! holds-up check, forms questions, judges what is worth proposing, and drafts
//! proposals. It is the only component that forms questions (AZD-7).
//!
//! Builds on Link and Collect. Design: `ideas/dream/005-design/analyze.md`,
//! requirements AZD-1 to AZD-7. Delivered in milestone 4.
