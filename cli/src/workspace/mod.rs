//! Discover workspaces in the active Docker context without loading profile settings.
mod attach;
mod discovery;
mod listing;
mod resolve;

pub(crate) use attach::{Attach, attach};
pub(crate) use listing::{List, list};
