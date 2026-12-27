//! PLATO rooms: knowledge tiles with dependencies, failure-first
//! queries, and a spectral conservation ratio. See the crate README
//! for the textbook treatment, including why the ratio can exceed 1.

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

/// Jacobi eigensolver for symmetric matrices.
pub mod jacobi;
/// Several rooms together: global ratio, alignment, missing bridges.
pub mod knowledge_base;
/// A room of tiles and its queries.
pub mod room;
/// The tile type and its Markdown front-matter format.
pub mod tile;
