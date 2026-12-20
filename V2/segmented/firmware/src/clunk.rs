//! DRV2605L evaluation profile only. Match voltage, clamp and calibration to the mounted LRA.
//! Internal trigger while programming, LRA feedback, ROM 6, strong click #1, rising-edge trigger last.
pub const PROFILE: [[u8; 2]; 10] = [
    [0x01, 0],
    [0x0c, 0],
    [0x16, 0x29],
    [0x17, 0x34],
    [0x1a, 0xb6],
    [0x1d, 0x80],
    [0x03, 6],
    [0x04, 1],
    [0x05, 0],
    [0x01, 1],
];

// Each fixed-address driver is alone behind a TCA9548A port. Always try
// to isolate the downstream bus before handing the bus back to the OLED.
pub fn configure(mut write: impl FnMut(u8, &[u8]) -> bool) -> bool {
    let ok = (0..5).all(|r| write(0x70, &[1 << r]) && PROFILE.iter().all(|b| write(0x5a, b)));
    write(0x70, &[0]) && ok
}
