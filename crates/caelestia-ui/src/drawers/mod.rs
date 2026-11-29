//! Common drawer-shell architecture (`DrawerRegistry` + `ExclusionsState`).

pub mod exclusions;
pub mod registry;

pub use exclusions::{ExclusionsInput, ExclusionsState, LogicalRect};
pub use registry::{
    BlobInvertedRectSpec, DrawerDescriptor, DrawerEdge, DrawerId, DrawerOwnership, DrawerRegistry,
    DrawerRuntimeState, InputMaskMode, PanelRegion, RegistryScreenContext,
};
