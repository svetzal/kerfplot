# Work coordinates

All positions are absolute millimetres. Set Z zero at the top of the stock.
A positive job depth of 0.5 requests a final Z of -0.5. A clearance of 5
means Z +5, even after a deep pass.

| Operation | `center` | `lower-left` |
|---|---|---|
| Face, wasteboard | Rectangle centre | Minimum X and Y of centre travel |
| Slot | Midpoint | Start of travel along positive X or Y |
| Grid | Centre of the array | Centre of the first hole |
| Drill, M4 | Hole centre, automatic | Unsupported |

For the [first preview](start.md), X runs from -30 to +30 and Y from
-15 to +15. Add the 1.5875 mm cutter radius on each side. The nominal
sweep is 63.175 × 33.175 mm. Changing to lower-left puts the first corner
at (0, 0), so the cutter still extends into negative X and Y.

Grid spacing is centre to centre. Three columns at 15 mm pitch span
30 mm between the outer centres. The 5 mm holes extend 2.5 mm farther
on each side.

![Six holes with the work origin at the lower-left hole](grid.svg)

Export raises Z to clearance before the first XY move. It ends retracted
at the last XY position with the spindle off. It does not return to work
zero. Check the approach and final position as well as the cut.
