//! DRV2605L evaluation profile only. Match voltage, clamp and calibration to the mounted LRA.
//! Internal trigger while programming, LRA feedback, ROM 6, strong click #1, rising-edge trigger last.
pub const PROFILE: [[u8; 2]; 10] = [
    [0x01, 0],
    [0x0c, 0],
    [0x16, 0x38],
    [0x17, 0x60],
    [0x1a, 0xb6],
    [0x1d, 0x80],
    [0x03, 6],
    [0x04, 1],
    [0x05, 0],
    [0x01, 1],
];
