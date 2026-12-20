// Use KiCad's OpenCascade importer, with a distant, easily discarded 1 mm fixture.
use std::{env, fs, path::Path};
fn main() {
    let file = fs::canonicalize(env::args().nth(1).unwrap()).unwrap();
    let work = env::args().nth(2).unwrap();
    let path = file.to_str().unwrap();
    assert!(!path.contains(['"', '\\', '\n']));
    fs::write(
        Path::new(&work).join("reference.kicad_pcb"),
        format!(
            r#"(kicad_pcb
(version 20241229)(generator "pcbnew")
(general (thickness 1.6))
(layers (0 "F.Cu" signal)(31 "B.Cu" signal)(44 "Edge.Cuts" user))
(footprint "ModelM" (layer "F.Cu") (at 0 0)
(property "Reference" "M1" (at 0 0)(layer "F.SilkS"))
(model "{path}" (offset (xyz 0 0 1000))(scale (xyz 1 1 1))(rotate (xyz 0 0 0))))
(gr_rect (start 1 1)(end 2 2)(stroke(width 0.05)(type solid))(fill no)(layer "Edge.Cuts")))"#
        ),
    )
    .unwrap();
}
