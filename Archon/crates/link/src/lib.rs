//! Link, the step that relates records to one another.
//!
//! Link runs linkers that derive associations between records, each naming the
//! facts it rests on and the method that found it (LKD-1, LKD-4), keeps a
//! content index of record chunks for full-text and similarity search, and ends
//! the associations that rest on records flagged as outdated. Link judges
//! nothing, forms no question, and changes no record (LKD-6).
//!
//! Builds on Collect. Design: `ideas/dream/005-design/link.md`, requirements
//! LKD-1 to LKD-6. Delivered in milestone 3.
