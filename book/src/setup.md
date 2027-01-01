# Machine and cutter

Select the preset that matches the toolhead. These are historical cnc-gen
feed values in mm/min. The 200 W values came from experimental workshop
settings. Neither preset encodes a travel envelope.

| Preset | Cutting | Entry | Plunge |
|---|---:|---:|---:|
| `snapmaker-a350-50w` | 400 | 100 | 30 |
| `snapmaker-a350-200w` | 600 | 300 | 30 |

The CLI copies these values into the job. Use `--feed`, `--entry-feed` and
`--plunge-feed` to override them. Changing a preset later leaves saved jobs
unchanged.

## Check the actual setup

Measure the installed bed and available travel with the bracing kit,
toolhead and fixtures in place. Compare the entire cutter sweep with
the stock and clamps. Check the holder separately. The preview shows
only the cutter diameter. Clearance defaults to 5 mm above work zero.

Set `--tool-diameter` to the diameter in millimetres. The default is
3.175 mm. Check the tool maker's limits for the material, entry method,
ramp angle, depth and feed. The planner cannot determine these from
diameter or spindle power. A square end profile alone does not establish
whether a cutter can plunge.

For a bore, subtract the cutter diameter from the hole diameter and divide
by two. A 5 mm hole and a 3.175 mm cutter give a 0.9125 mm tool-centre
radius. A zero radius leaves no room to spiral down.
