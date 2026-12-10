#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! CPUI adapter: `Link`, render glue and the version-compatibility layer.
//!
//! All CPUI calls live in [`compat`]; no other module calls a CPUI API
//! directly. Differences between CPUI versions are absorbed by
//! inherent-method shadowing before version-gated configuration is
//! considered.

pub mod compat;
pub mod hooks;
pub mod link;
pub mod windows;

pub use compat::{Ui, poll_back_forward, restore_scroll, scroll_offset, set_title};
pub use hooks::{
    RouterHandle, use_is_navigating, use_layout_state, use_params, use_pathname, use_route_state,
    use_router, use_search_params, use_selected_layout_segment, use_selected_layout_segments,
    with_scope,
};
pub use link::Link;
pub use windows::WindowRouters;
