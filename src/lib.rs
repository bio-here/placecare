//! # placecare
//!
//! Query the bundled PLACE metadata offline. Lookups are exact and preserve
//! input order. A missing key gives `None`, not an I/O error.
//!
//! ```
//! use placecare::place_search::Search;
//!
//! let rows = Search::query_elements_by_id(&["-300CORE", "not-a-key"]);
//! assert_eq!(rows[0].as_ref().unwrap().ac, "S000001");
//! assert!(rows[1].is_none());
//! let rows = Search::query_elements_by_ac(&["S000001"]);
//! assert_eq!(rows[0].as_ref().unwrap().id, "-300CORE");
//! ```
//!
//! For recoverable record input errors use [`io::RecordDesc::try_from_file`]
//! or its stream, records and text counterparts. The legacy `from_*` wrappers
//! panic on errors. See [`io::SearchedDesc`] for detail row coordinates.
//!
//! Code: MIT. Bundled PLACE data: CC BY-SA 2.1 Japan. Run `placecare --data-info`
//! for attribution, snapshot identity and licensing information.

/// Description structure of PLACE database.
pub mod place_desc;

/// I/O Format
pub mod io;

/// Ways to search PLACE database.
pub mod place_search;

/// Maintains the PLACE database.
pub mod db;

// Run the examples from both READMEs without duplicating them in the public docs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

#[cfg(doctest)]
#[doc = include_str!("../README-zh.md")]
mod readme_zh {}
