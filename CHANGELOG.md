# Changes

## Unreleased

- Compose ordered cuts in a .kerfplot part document. Save, reopen and
  export the full part as G-code. Import existing single-job files.
- Inspect saved jobs in the desktop viewer with 3D orbit,
  cut isolation, top view and movement playback.

- Clear wide bores, grids and M4 recesses with overlapping helical passes.
  Use `--step-over` to set the radial increment.

## 0.1.0

- Port facing, drilling, rectangular grids, M4 recesses, slots and wasteboard
  surfacing from cnc-gen to a Rust planner.
- Add JSON jobs, explicit work origins, SVG previews and experimental
  Snapmaker CNC export. See the README for changed entry and origin behaviour.
- Restore helical facing and wasteboard entry. Ramp slots, preserve grid
  column order and reject unrequested plunges after coordinate rounding.
  Regenerate earlier exports before use.
