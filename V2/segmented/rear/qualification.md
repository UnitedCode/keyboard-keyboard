# Closed-case V2 • copper, cooling and magnetic screening

**Prototype targets only.** The [22E specification](https://www.master-instruments.com.au/file/63858/1/Enepower-LIPB-103450-1S1P-22E.pdf#page=1) limits charging to 0–40 °C. Keep the independent thermistor interlock. The modeled guard pauses charging near 35 °C at the pack. Passive cooling cannot sustain charging in 40 °C air with this cell. Qualify sustained simultaneous use at 25 °C first. Do not authorize a battery build on this simulation.

## Cooling inside the stock shell

Use [individual, electrically insulating AlN links](bridges.tsv) to the inside upper perimeter. The black printed backplate remains. Use separate ceramic pieces, silicone interfaces, insulated retainers and hard travel stops. Do not preload the pouch, load IC leads, bridge live contacts, tie rows together or cover the grille. Keep the existing flat pack envelope. The floor link takes heat from the edge of the insulating spreader. Route it up the rear wall. Use five deck contacts and two per row at rigid mounting seats. Provide independent carrier and Seed contacts. The table specifies straight equivalent lengths, cross sections, total pad thickness per link and thermal budgets, not validated cut shapes. Confirm tolerances against the missing lid, real rib locations and cables before making parts. The existing SolidCraft file does not contain these proposed links.

The solver uses 150 W/(m·K) minimum ceramic conductivity and 5 W/(m·K) pads such as [TGP 5000](https://next.henkel-adhesives.com/de/en/products/thermal-management-materials/central-pdp.html/bergquist-gap-pad-tgp-5000/112226IB.html). It adds contact and shell spreading resistance after paralleling the links and leaves external heat rejection unchanged. Verify each complete path with heaters and thermocouples. The model includes a single upper shell temperature, so local hot spots and poor lateral spreading remain uncertainties. The row thermal connection already present in the base network is counted once.

| Original 40 °C failure | Prior | Revised | Final mode |
|---|---:|---:|---|
| Blocked floor, chords, air | 50.42 | 47.64 | USB play |
| Blocked floor, maximum rate, air | 51.85 | 48.84 | USB play |
| Blocked floor, USB + DIN + AUX, air | 50.08 | 47.37 | USB play |
| Battery only, maximum rate, pack | 54.70 | 50.86 | Battery play |

[69 trials](play.tsv) include all 60 original cases. The blocked 25 °C maximum-rate trial predicts 32.02 °C pack, 34.72 °C air and 282 mA charging. Doubling link resistance raises blocked 40 °C air to 49.78 °C. Removing all five thermal paths fails all three blocked hot tests as intended. The 50 °C air and 85 °C semiconductor limits remain. Test an intact unit and contact faults with a cell simulator in a chamber before live use.

## Copper review

Widened 185 rear, 37 carrier and 84 controller track segments. [Per-net comparisons](traces.tsv) assume 35 µm finished copper at 0.022 Ω·mm²/m and 20 µm via plating. They sum every branch and via at full net current to flag bottlenecks. This intentionally overstates shared-tree loss and excludes ground planes, contacts, pads and wires. It is not a solved end-to-end drop or ampacity rating. The [row budget](../row-power.tsv) covers five ribbons with assumed plane drops. Confirm actual neck heating and Kelvin drops at both ends of every supply, particularly 0.18 mm SYS escapes, via transitions, J40 and the outermost drivers.

The independent power model budgets 106 mΩ downstream, 60 mΩ mux, 55 mΩ battery feed or 30 mΩ USB feed. These are requirements to measure. At 3.80 V battery and all ten pulses the predicted 1.580 A RUN peak is barely below the 1.584 A tolerance floor. **Hold release** until the real paths meet the budgets with margin. [Handoff](handoff.tsv) now fails at 80 µF effective and 8 µs from battery. Require at least 120 µF effective, verify inrush and scope hot plugging. Charger termination and timeout checks still apply.

## Fields and eddy currents

[100 sensor locations](stray.tsv) use finite Biot–Savart segments, absolute contributions at simultaneous branch stress, synthetic 1.2 mm plane returns and separate 1.5 vs 10 mm lead spacing trials. Keep power and return adjacent and twist speaker and motor pairs individually. The two supply inductors use a sensitivity assumption of 200 µT at 10 mm with inverse-cube falloff. The extra modeled peak is 0.34 counts at HE72. Adding the prior [shield and speaker estimate](../shield/combined.tsv) peaks at 8.07 counts at HE81. This screen does not resolve actual plane currents, switch edges, ADC aliasing or tiny near-threshold presses.

[Loop sensitivity](eddy.tsv) drives isolated 35 µm copper rings with sinusoidal perpendicular fields. EMF is angular frequency × area × peak field. The model includes self-inductance and DC resistance. The 10 mm radius, 240 Hz, 200 µT example gives 3.07 mA peak circulating current. Real planes, the motor can, foil seams and battery pouch need frequency-dependent field measurements. Avoid continuous metal around the actuators. Sweep the charger, switching supplies, speaker and motors separately and together while logging Hall baselines and partial touches. Keep the [known false-trigger tests](../shield/README.md) in the release criteria.

## Reproduce

Follow [the full verification run](../verify.md) first. From V2/segmented use a fresh scratch directory. The original reference is the preceding main revision. All five ARM traces matched the recorded outputs byte for byte. The PCB netlists remained equivalent across widening.

```sh
T=$(mktemp -d)
for b in rear controller seed
do
  git show "6063472:V2/segmented/$b/$b.kicad_pcb" > "$T/$b.pcb"
done
rustc --edition 2021 -O rear/screen.rs -o "$T/screen"
"$T/screen" "$T"
rustc --edition 2021 --test rear/screen.rs -o "$T/test"
"$T/test"
```
