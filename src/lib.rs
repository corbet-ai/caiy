// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
//! caiy: yard of the `cai` family — decided reasons, conventions and open plans.
//! The [`store`] module is the yard document store: governed Markdown documents
//! with strict frontmatter parsing and a SHA-256 inventory.

/// The crate name.
pub const CRATE_NAME: &str = "caiy";

pub mod store;
