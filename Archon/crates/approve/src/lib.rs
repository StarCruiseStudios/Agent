//! Approve, the step that holds decisions on proposed changes.
//!
//! Approve takes in changes from Analyze, applies each decision that the user
//! gives as user input recorded by Collect, keeps outputs and their versions,
//! tracks which version of each output is current, and handles rollback. Every
//! decision traces to a user-input record (APD-1), and a change as proposed is
//! never altered (APD-5).
//!
//! Builds on Analyze and Collect. Design: `ideas/dream/005-design/approve.md`,
//! requirements APD-1 to APD-5. Delivered in milestone 5.
