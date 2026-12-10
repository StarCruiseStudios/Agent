//! The Archon desktop app, the user surface.
//!
//! The user reviews and decides on changes, answers questions, gives notes,
//! rolls back outputs, and starts measurements here. The back end opens only
//! read handles (USD-3) and sends everything the user states to the service
//! over the desktop app's own IPC channel, the only channel on which the
//! service accepts user input (USD-2).
//!
//! Design: `ideas/dream/005-design/user-surface.md`, requirements USD-1 to
//! USD-4. Delivered in milestone 5.

// Keeps a console window from opening next to the app in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("the Tauri application failed to start");
}
