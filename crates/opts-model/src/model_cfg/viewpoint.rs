//! Viewpoint visibility flags of a mesh (the `viewpoint` camera bitmask of `model.cfg`).

/// Viewpoint visibility bitmask: in which camera views a mesh is drawn.
///
/// Bit values, as OMSI defines them: `0` always visible, `1` outside views, `2` inside cab and
/// passenger views, `4` when the vehicle is an AI bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ViewpointFlags(pub u32);

impl ViewpointFlags {
    /// Always visible in every camera viewpoint.
    pub const ALWAYS: Self = Self(0);
    /// Visible from outside viewpoints.
    pub const OUTSIDE: Self = Self(1);
    /// Visible from interior cab and passenger viewpoints.
    pub const INSIDE: Self = Self(2);
    /// Visible when the vehicle is an AI-controlled bus.
    pub const AI_BUS: Self = Self(4);

    /// Creates a viewpoint mask from its raw bits.
    #[must_use]
    pub const fn new(mask: u32) -> Self {
        Self(mask)
    }

    /// Returns the raw bitmask value.
    #[must_use]
    pub const fn raw(&self) -> u32 {
        self.0
    }

    /// Whether the mesh is unconditionally visible.
    #[must_use]
    pub const fn is_always(&self) -> bool {
        self.0 == 0
    }

    /// Whether the mesh is visible from external camera views.
    #[must_use]
    pub const fn is_outside(&self) -> bool {
        self.is_always() || (self.0 & 1) != 0
    }

    /// Whether the mesh is visible from interior driver and passenger views.
    #[must_use]
    pub const fn is_inside(&self) -> bool {
        self.is_always() || (self.0 & 2) != 0
    }

    /// Whether the mesh is visible when the vehicle is controlled by AI.
    #[must_use]
    pub const fn is_ai(&self) -> bool {
        self.is_always() || (self.0 & 4) != 0
    }
}
