//! Terminal UI for TRUS MANAGER.

pub mod app;
pub mod draw;
pub mod event;
pub mod port_view;
pub mod process_view;
pub mod widgets;

pub use app::run_tui;
