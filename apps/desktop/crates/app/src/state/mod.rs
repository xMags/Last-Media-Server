//! What the app knows, each piece with one owner. Screens read it and pass on what was clicked.

mod catalogue;
mod picture_files;
mod pictures;
mod session;
mod sign_in_store;
mod unnamed;

pub use catalogue::Catalogue;
pub use pictures::{PictureSize, Pictures};
pub use session::{Outdated, Session, SessionEvent, SessionState};
pub use unnamed::{Settled, Unnamed};
