# Carrier-to-deck signal ribbon

Fit a [Hirose FH12-30S-0.5SH(55)](https://www.hirose.com/en/product/p/CL0586-0525-1-55) at J31 on the front of the Seed3 carrier and J12 under the deck. Both are horizontal-entry, bottom-contact, locking connectors for 0.30 mm FFC terminations. Use 30 contacts on 0.50 mm pitch with same-face exposed conductors. The assembly [contact schedule](harness.tsv) maps carrier pin 1 to deck pin 30 and carrier pin 30 to deck pin 1.

- J31 is at (148.00, 92.00) mm at 180° in KiCad. Its mouth points toward the open area inside the carrier outline.
- J12 is at (169.034, −182.102) mm at 0° on the deck back face, across from J31. Seat both stiffeners fully and close both latches. The ribbon carries 21 signals and nine signal returns. Supply the deck through J33–J8 and the haptic board through J62–S13–J40.
- Screen a nominal 105 mm cable measured from tip to tip. The v2.1.0 model uses three smooth returns of nominal 2.75 mm radius, keeping the cable ahead of the MIDI jack. Confirm the vendor's termination length, overall length tolerance and bend radius using the first article.

## v2.1.0 fit and service

The earlier single-fold service sweep and its 6.2 mm radius and 0.465 mm clearance measurements do not apply to this stack. The v2.1.0 mesh clears the MIDI jack. The ribbon ends intersect both connector and latch models in the insertion regions. Verify actual seating and bend limits. Release the ribbon latches and disconnect the cable before moving the carrier.

Before ordering a batch, check the case closes and both connectors remain accessible with the sample installed. Check all 30 contacts against the schedule with power disconnected. Verify the ribbon is isolated from both positive supply feeds and that the latches remain engaged when closing and reopening the case.
