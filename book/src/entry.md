# Helices, ramps and feeds

With `--entry auto`, a vertical approach stops at the stock surface.
Below that point, the cutter moves sideways as it descends. The diagrams
use planned moves before G-code rounding. Blue shows descent and orange
shows the level finish.

## Helical entry

![Oblique view of a two-turn descent and a level finishing turn](helix.svg)

The [facing example](jobs.md) descends 0.3 mm on its first revolution
and 0.2 mm on its second. One level turn finishes the bottom. The centre
of the cutter travels on a circle with radius 10% of tool diameter.
The planner insets the circle inside the lower-right corner. If the
rectangle cannot contain it, planning fails.

For facing and wasteboards, `--step-down` sets the maximum layer depth
(default 1 mm). Use `--helix-pitch` to set the maximum drop per turn
(default 0.3 mm). For holes, `--step-down` controls pitch directly
(default 0.3 mm). Each turn uses at least 64 straight moves. For larger
circles the planner increases the count to keep chord error within
0.01 mm before output rounding. A smaller radius
at the same pitch makes the descent steeper.

## Slot ramp

![Side view of a 10 mm slot with two descending passes and a level return](ramp.svg)

A tool-width slot has no space for a circle. The cutter descends at most
1 mm per 20 mm of travel before rounding. In this 10 mm slot it drops
0.5 mm each way, then crosses at Z -1 to finish the floor. Check that
the cutter supports this slope. The slot layer limit defaults to 1 mm.

## Feed selection and rejection

Entry feed applies to helices, ramps, the first facing row and step-overs.
Normal feed applies to subsequent rows, returns across cleared material
and level slot passes. Plunge feed controls the approach to Z zero and
explicit vertical cutting.

A vertical cut requires both `--entry plunge` and `--plunge-capable`.
The second flag records the operator's assertion. It performs no tool
inspection. If geometry fails, review dimensions and cutter choice.
Never enable plunge as an automatic retry.

Kerfplot checks moves at three decimal places. If rounding turns a
descending segment into a vertical cut without permission, export fails.
Regenerate files from the initial port. Existing G-code does not change.
