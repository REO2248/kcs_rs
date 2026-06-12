//! # kcs
//!
//! A Rust library for KCS (Korean Code System) character encoding.
//!
//! KCS is a 2-byte character encoding used by the KCG (Korean Code Generation)
//! system. This library provides:
//!
//! - `.cod` file parsing and loading
//! - KCS ↔ UTF-8 conversion
//! - Intermediate token stream for encoding-independent processing
//! - Jamo composition and decomposition
//!
//! # Quick Start
//!
//! ```no_run
//! use kcs::{load, kcs_to_utf8, utf8_to_kcs};
//!
//! // Load a .cod file
//! let cod = load("path/to/kcs11.cod").unwrap();
//!
//! // Convert UTF-8 to KCS bytes
//! let kcs_bytes = utf8_to_kcs("안녕하세요", &cod);
//!
//! // Convert KCS bytes to UTF-8
//! let utf8_string = kcs_to_utf8(&kcs_bytes, &cod);
//! ```

pub mod algorithm;
pub mod cod;
pub mod codec;
pub mod error;
pub mod jamo;
pub mod mem;
pub mod symbol_map;
pub mod tag;
pub mod unicode;

pub use cod::{load, CodData};
pub use error::{KcsError, KcsResult};
pub use unicode::{decode_to_utf8, encode_from_utf8, kcs_to_utf8, utf8_to_kcs};
pub use codec::{convert_stream, decode_stream, encode_stream};
