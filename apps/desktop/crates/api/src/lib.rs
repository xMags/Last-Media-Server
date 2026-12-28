//! Talks to a Last Media Server for the signed-in person. No interface, and nothing here knows
//! which screen asks.

mod address;
mod answers;
mod client;
mod error;
mod owner;

pub use address::{AddressProblem, ServerAddress};
pub use answers::*;
pub use client::{Client, EpisodeNumber, FileName, Fresh, SignedIn, Token};
pub use error::Error;
pub use owner::*;

/// The version of this app, as the server is told.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The oldest server that gives the answers this app reads.
pub const OLDEST_SERVER: &str = "0.2.0";
