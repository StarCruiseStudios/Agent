//! The model gateway, the only way any Archon code uses a model.
//!
//! Embeddings run locally on ONNX models. Judgment and replay run through the
//! agent platforms' command line tools in non-interactive mode. Every call names
//! a use registered in code (MDA-2), returns a call record (MDA-4), has secrets
//! removed from its input before it leaves the machine (MDA-3), and counts
//! against configured limits. No other crate starts a platform command line
//! tool or opens a network connection (MDA-1).
//!
//! Design: `ideas/dream/005-design/model-access.md`, requirements MDA-1 to
//! MDA-5. Delivered in milestone 1.
