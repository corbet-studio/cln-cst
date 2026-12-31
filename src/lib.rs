//! `cst`, the studio family's root.
//!
//! The root holds the shape every studio piece follows (`docs/SHAPE.md`) and
//! the links between the studio pieces and the rest (`links.toml`). This crate
//! reads and checks that file; it connects nothing and calls nothing.

#![forbid(unsafe_code)]

pub mod links;
