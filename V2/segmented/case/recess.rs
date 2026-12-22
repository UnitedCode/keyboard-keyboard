//! The USB and TRS sockets share the Seed3 carrier. There are no jack tails.
use super::Part;
mod offsets;
use offsets::SHIFT;

pub fn layout(list: &mut [Part]) {
    for p in list {
        if p.file == "sidecar" {
            p.at = std::array::from_fn(|i| p.at[i] + SHIFT[i]);
            // KiCad STEP places A1 at 1.16 mm. Match the programmer study datum.
            p.at[2] = 5.245 - 1.16;
        }
    }
}
