//! Discover workspaces in the active Docker context without loading profile settings.
mod discovery;
mod listing;

pub(crate) use listing::{List, list};
