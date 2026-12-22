pub const TOP: bool = cfg!(feature = "switch-side");
pub const NUT: &str = if TOP {
    "bonded M1.6 insulating sleeve"
} else {
    "insulator"
};
pub const M2: bool = cfg!(feature = "m2");
pub const THREAD: &str = if TOP {
    "M1.6"
} else if M2 {
    "M2"
} else {
    "M3"
};
pub const PART: &str = if TOP {
    "Brass ME134-016035X8"
} else if M2 {
    "BN610-1420569-M2x5"
} else {
    "SNS-M3-5-SD"
};
pub const TRAY: &str = if TOP {
    "Tray-Top"
} else if M2 {
    "Tray-M2"
} else {
    "Tray-M3"
};
pub const MAJOR: f64 = if TOP {
    1.6
} else if M2 {
    2.0
} else {
    3.0
};
pub const DRILL: f64 = MAJOR + 0.4;
pub const PILOT: f64 = if M2 { 1.6 } else { 2.5 };
pub const HEAD: f64 = if TOP {
    3.0
} else if M2 {
    3.8
} else {
    4.5
};
pub const HEIGHT: f64 = if TOP {
    1.0
} else if M2 {
    2.0
} else {
    3.0
};
pub const BASE: f64 = if TOP { 4.30 } else { -0.245 - HEIGHT };
pub const HEX_RADIUS: f64 = if M2 { 0.75 } else { 1.25 };
pub const SOCKET_DEPTH: f64 = if M2 { 1.0 } else { 1.3 };
pub const RING: f64 = if M2 { 4.0 } else { 4.5 };
pub const BORE: f64 = if TOP { MAJOR } else { MAJOR + 0.2 };
pub const FOOTPRINT: &str = if TOP {
    "M1.6_bonded_4.0"
} else if M2 {
    "M2_insulated_4.0"
} else {
    "M3_insulated_4.5"
};
