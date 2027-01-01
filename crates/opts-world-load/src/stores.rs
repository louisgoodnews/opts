//! The asset-store tuples the vehicle loading passes down (OPTS-132 glass store included).

use opts_bevy::bevy::prelude::*;

/// The glass store of a loading pass (OPTS-132): `None` where the renderer has no glass plugin.
pub(crate) type GlassStore<'a> = Option<&'a mut Assets<opts_bevy::glass::ext::GlassMaterial>>;

/// The stores a vehicle segment builds its meshes into: meshes, standard materials, images and
/// the glass store.
pub(crate) type SegmentStores<'a> = (
    &'a mut Assets<Mesh>,
    &'a mut Assets<StandardMaterial>,
    &'a mut Assets<Image>,
    GlassStore<'a>,
);

/// The stores of a vehicle: segment stores plus the skin bind poses.
pub(crate) type VehicleStores<'a> = (
    &'a mut Assets<Mesh>,
    &'a mut Assets<StandardMaterial>,
    &'a mut Assets<Image>,
    &'a mut Assets<opts_bevy::bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
    GlassStore<'a>,
);
