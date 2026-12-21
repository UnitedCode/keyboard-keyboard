//! The USB and TRS sockets share the Seed3 carrier. There are no jack tails.
use super::Part;
mod offsets;
use offsets::SHIFT;

pub fn layout(list: &mut [Part]) {
    for p in list {
        match p.file.as_str() {
            "sidecar" | "J32-shunt-space" | "J33-plug-space" => {
                p.at = std::array::from_fn(|i| p.at[i] + SHIFT[i])
            }
            "J31-harness-space" => p.at = [-142., 35.5, 5.25],
            _ => (),
        }
    }
}
