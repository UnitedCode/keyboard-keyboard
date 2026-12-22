# Carrier-to-deck signal ribbon

Fit a [Hirose FH12-30S-0.5SH(55)](https://www.hirose.com/en/product/p/CL0586-0525-1-55) at J31 on the front of the Seed3 carrier and J12 under the deck. Both are horizontal-entry, bottom-contact, locking connectors for 0.30 mm FFC terminations. Use 30 contacts on 0.50 mm pitch with same-face exposed conductors. The assembly [contact schedule](harness.tsv) maps carrier pin 1 to deck pin 30 and carrier pin 30 to deck pin 1.

- J31 is at (148.00, 92.00) mm at 180° in KiCad. Its mouth points toward the open area inside the carrier outline. Feed the cable about 6 mm straight from the mouth at the near edge of the diagonal fold. Lay it over a rounded diagonal fold so it turns toward the deck and the exposed contact face flips. Avoid a hard crease and keep the cable clear of the service lane.
- J12 is at (406.00, −180.00) mm at 90° on the deck back face. Seat both stiffeners fully and close both latches. The ribbon carries 21 signals and nine signal returns. Supply the deck through J33–J8 and the haptic board through J62–S13–J40.
- Screen a nominal 270 mm cable sample. The modeled centerline between connector mouths is 264.0 mm before adding insertion at both ends. Confirm the vendor's termination length, overall length tolerance and static fold radius using the first article.

## Closed-case fit screen

The M3 143 mm SolidCraft scene (`Model-M-143-M3.sc`) was exported to an OBJ mesh with a 0.15 mm chord setting. The screen included the base, tray, original case contents, both new connector and latch envelopes, and the routed FFC. It used a 6 mm diagonal fold radius and a 15.9 × 0.42 mm clearance envelope for the ribbon. The nearest modeled clearance for the ribbon was 0.360 mm at deck mux AM17. The nominal card and deck latch envelopes cleared the case geometry. The smallest remaining lateral and vertical margins can shift with the shell, the actual ribbon stiffness and assembly tolerances.

Before ordering a batch, check the case closes and both connectors remain accessible with the sample installed. Check all 30 contacts against the schedule with power disconnected. Verify the ribbon is isolated from both positive supply feeds and that the latches remain engaged when closing and reopening the case.
