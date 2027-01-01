# Changes

## Unreleased

- Port facing, drilling, rectangular grids, M4 recesses, slots and wasteboard
  surfacing from cnc-gen to a Rust planner.
- Add JSON jobs, explicit work origins, SVG previews and experimental
  Snapmaker CNC export. See the README for changed entry and origin behaviour.
- Restore helical facing and wasteboard entry. Ramp slots, preserve grid
  column order and reject unrequested plunges after coordinate rounding.
  Regenerate earlier exports before use.
