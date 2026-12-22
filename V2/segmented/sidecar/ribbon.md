# Carrier-to-deck signal ribbon

Fit a [Hirose FH12-30S-0.5SH(55)](https://www.hirose.com/en/product/p/CL0586-0525-1-55) at J31 on the front of the Seed3 carrier and J12 under the deck. Both are horizontal-entry, bottom-contact, locking connectors for 0.30 mm FFC terminations. Use 30 contacts on 0.50 mm pitch with same-face exposed conductors. The assembly [contact schedule](harness.tsv) maps carrier pin 1 to deck pin 30 and carrier pin 30 to deck pin 1.

- J31 is at (148.00, 92.00) mm at 180° in KiCad. Its mouth points toward the open area inside the carrier outline.
- J12 is at (169.034, −182.102) mm at 0° on the deck back face, across from J31. Seat both stiffeners fully and close both latches. The ribbon carries 21 signals and nine signal returns. Supply the deck through J33–J8 and the haptic board through J62–S13–J40.
- Screen a nominal 105 mm cable measured from tip to tip. The v2.1.0 model uses three smooth returns of nominal 2.75 mm radius, keeping the cable ahead of the MIDI jack. Confirm the vendor's termination length, overall length tolerance and bend radius using the first article.

## Closed-case fit screen

The Model M SolidCraft assembly uses a 6.2 mm minimum centerline radius and a 15.9 × 0.44 mm clearance envelope for the ribbon. The minimum sampled vertical clearance was 0.465 mm along the installed route. With the base removed and the separate power and haptic leads freed, the carrier can move 60 mm down and 22 mm rearward in the service model. Check that the physical ribbon flexes freely through this motion.

Before ordering a batch, check the case closes and both connectors remain accessible with the sample installed. Check all 30 contacts against the schedule with power disconnected. Verify the ribbon is isolated from both positive supply feeds and that the latches remain engaged when closing and reopening the case.
