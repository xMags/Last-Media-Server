//! What the app knows, each piece with one owner. Screens read it and pass on what was clicked.

mod catalogue;
mod owned;
mod permissions;
mod picture_files;
mod pictures;
mod remote;
mod session;
mod sign_in_store;
mod unnamed;
mod updates;

pub use catalogue::Catalogue;
pub use owned::Owned;
pub use permissions::{NotAllowed, Permissions, open_folder};
pub use pictures::{PictureSize, Pictures};
pub use remote::{Remote, save};
pub use session::{Outdated, Session, SessionEvent, SessionState, SetupCode};
pub use unnamed::{Settled, Unnamed};
pub use updates::{UpdateStep, Updates};
