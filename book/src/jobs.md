# JSON jobs

A job describes one operation. This is the complete facing example
from the checkout.

```json
{{#include face.json}}
```

The operation holds its geometry. The remaining fields describe the
origin, cutter, feeds and depth. All dimensions are millimetres and rates
are mm/min. The CLI resolves presets and automatic entry before saving.
Older jobs without entry fields select automatic entry with plunge
permission off. Unknown fields fail validation.

## Inspect before export

```sh
kerfplot job check examples/face.json --json
kerfplot job plan examples/face.json --json | jq '.moves[:4]'
kerfplot job export examples/face.json -o trial.cnc
```

A plan has a `job` and an ordered `moves` array. Each move has absolute
`x`, `y`, `z` and a `feed`. A null feed means rapid travel. A plan is
distinct from a job. Pass the original job to preview and export.

The last command reports what would be written. Add `--apply` to create
a new file. Existing destinations are protected. Shell redirection can
still overwrite a file. Keep the job with any exported program so you
can regenerate it when the planner changes.
