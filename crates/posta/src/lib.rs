mod error;
mod letter;
mod model;
mod store;

pub use error::Error;
pub use letter::{Accept, Accepted, Kind, Letter, Post, Replied, Reply, Staged};
pub use store::Store;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn graph() -> keel::Graph {
    model::graph()
}
