//! FIT profile metadata: enum types, message numbers, and per-field schema.
//!
//! Hand-written runtime types live here directly; the profile message and type
//! definitions under [`generated`] are maintained directly in-repo and synced
//! from official Garmin FIT SDK releases.

mod field_info;

pub use field_info::{Component, FieldInfo, MesgInfo, SubField};

pub mod generated;

// Re-export the most commonly used pieces at module root.
pub use generated::mesg_num::MesgNum;

/// Look up the static [`MesgInfo`] for a global message number.
///
/// O(1): a single `match global_mesg_num { ... }` backed by the FIT Profile
/// `mesg_num` enum. Encoder hot path.
pub use generated::messages::mesg_info_by_num;
