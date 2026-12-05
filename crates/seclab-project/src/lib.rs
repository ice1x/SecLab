//! `seclab-project` — project serialization for SecLab.
//!
//! A [`ProjectDoc`] is the on-disk representation of a patch: the structural graph
//! (nodes with their ports, plus edges) in a versioned, `serde`-friendly form. **RON**
//! is the source-of-truth format.
//!
//! Loading a file is three steps, each its own module: parse ([`io`]), bring the schema
//! up to date ([`migrate`]), then check it against the graph's rules ([`validate`]).
//! [`open_path`] runs all three; [`load_from_path`] stops after parsing when a tool needs
//! to inspect a file as written.

pub mod doc;
pub mod error;
pub mod io;
pub mod mapping;
pub mod migrate;
pub mod modmatrix;
pub mod prompt;
pub mod validate;

pub use doc::{
    default_widget_label, NodeEntry, ProjectDoc, FORMAT_VERSION, MIN_SUPPORTED_VERSION,
    VALID_WIDGET_LABELS,
};
pub use error::ProjectError;
pub use io::{from_ron, load_from_path, open_path, open_ron, save_to_path, to_ron};
pub use mapping::{build_mappings, ParamId, ParamMap, ParamMapping};
pub use migrate::migrate_to_current;
pub use modmatrix::{ModMatrix, ModMatrixError, ModRoute, ModSource, MODMATRIX_VERSION};
pub use validate::Issue;
