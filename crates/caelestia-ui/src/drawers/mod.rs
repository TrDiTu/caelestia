//! Common drawer-shell architecture (`Visibilities`, `Exclusions`, `Panels`, `Regions`,
//! `Interactions`, and `BlobGroup`) ported from `shell/modules/drawers/`.

pub mod blob_group;
pub mod exclusions;
pub mod interactions;
pub mod panels;
pub mod regions;
pub mod visibilities;

pub use blob_group::{BlobGroupLayout, BlobInvertedRectSpec, BlobRectSpec};
pub use exclusions::{ExclusionsInput, ExclusionsState, LogicalRect};
pub use interactions::{DrawerAction, InteractionsConfig, InteractionsState};
pub use panels::{PanelRegion, PanelsLayout};
pub use regions::{InputMaskMode, RegionsInput, RegionsSolver};
pub use visibilities::{DrawerVisibilities, GlobalVisibilities};
