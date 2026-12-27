//! The host catalogue: the table of every host name of the language slice, with its owners.

use super::host::{Item, Sig};
use super::ty::{Recv, Ty};
use crate::{ScriptKind, Unit};

const ANY_KIND: &[ScriptKind] = &[];
const OBJECT: &[ScriptKind] = &[ScriptKind::Object];
const VEHICLE: &[ScriptKind] = &[ScriptKind::Vehicle];
const PERSON: &[ScriptKind] = &[ScriptKind::Person];
const VEHICLE_OR_PERSON: &[ScriptKind] = &[ScriptKind::Vehicle, ScriptKind::Person];

/// Every host name of the language slice.
pub const ITEMS: &[Item] = &[
    Item {
        recv: Recv::Global,
        name: "print",
        owners: ANY_KIND,
        sig: Sig::Method {
            params: &[Ty::Unknown],
            ret: Ty::Nothing,
        },
    },
    Item {
        recv: Recv::Global,
        name: "world",
        owners: VEHICLE_OR_PERSON,
        sig: Sig::Field {
            ty: Ty::Handle(Recv::World),
            writable: false,
        },
    },
    Item {
        recv: Recv::World,
        name: "nearest",
        owners: VEHICLE_OR_PERSON,
        sig: Sig::Method {
            params: &[Ty::Unknown],
            ret: Ty::Unknown,
        },
    },
    Item {
        recv: Recv::Context,
        name: "step",
        owners: ANY_KIND,
        sig: Sig::Field {
            ty: Ty::Int,
            writable: false,
        },
    },
    Item {
        recv: Recv::Context,
        name: "dt",
        owners: ANY_KIND,
        sig: Sig::Field {
            ty: Ty::Quantity(Unit::Second),
            writable: false,
        },
    },
    Item {
        recv: Recv::SelfRef,
        name: "name",
        owners: OBJECT,
        sig: Sig::Field {
            ty: Ty::Str,
            writable: false,
        },
    },
    Item {
        recv: Recv::SelfRef,
        name: "lit",
        owners: OBJECT,
        sig: Sig::Field {
            ty: Ty::Bool,
            writable: true,
        },
    },
    Item {
        recv: Recv::SelfRef,
        name: "speed",
        owners: VEHICLE,
        sig: Sig::Field {
            ty: Ty::Quantity(Unit::Kmh),
            writable: false,
        },
    },
    Item {
        recv: Recv::SelfRef,
        name: "throttle",
        owners: VEHICLE,
        sig: Sig::Field {
            ty: Ty::Float,
            writable: true,
        },
    },
    Item {
        recv: Recv::SelfRef,
        name: "board_next",
        owners: VEHICLE,
        sig: Sig::Method {
            params: &[
                Ty::Quantity(Unit::Metre),
                Ty::Quantity(Unit::Second),
                Ty::Quantity(Unit::Euro),
            ],
            ret: Ty::Nothing,
        },
    },
    Item {
        recv: Recv::SelfRef,
        name: "position",
        owners: PERSON,
        sig: Sig::Field {
            ty: Ty::Unknown,
            writable: false,
        },
    },
    Item {
        recv: Recv::SelfRef,
        name: "walk_toward",
        owners: PERSON,
        sig: Sig::Method {
            params: &[Ty::Unknown, Ty::Str],
            ret: Ty::Nothing,
        },
    },
];
