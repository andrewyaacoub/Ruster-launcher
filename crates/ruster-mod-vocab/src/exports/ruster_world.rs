/// The structure box a piece's `bounding_box` answers, in world blocks.
pub use ruster_core::bounding_box::BoundingBox;
pub use ruster_core::equipment_slot::EquipmentSlot;
pub use ruster_core::identifier::Identifier;
/// A level's key (`LevelDimension::Custom`).
pub use ruster_core::level_key::LevelKey;
pub use ruster_core::nbt::Compound;
pub use ruster_core::nbt::Tag;
pub use ruster_core::use_animation::UseAnimation;
pub use {
    ruster_core::{
        connection_kind::ConnectionKind, dimension::Dimension as LevelDimension,
        neighbour_update::NeighbourUpdate,
    },
    ruster_mod_runtime::attachments::{
        AttachmentCodec, AttachmentError, AttachmentForm, AttachmentPolicy, AttachmentStore,
        AttachmentType, AttachmentValue, AttachmentWrite, Holder,
    },
};
// hidden: the game's maps behind the store, not part of the mod surface
#[doc(hidden)]
pub use ruster_mod_runtime::attachments::{AttachmentAccess, AttachmentHost, Attachments};
