//! Modelos de domínio e classificação automática de tags de desenvolvimento.

pub mod model;
pub mod tags;

pub use model::{PortEntry, PortState, ProcessInfo, Protocol};
pub use tags::infer_dev_tag;
