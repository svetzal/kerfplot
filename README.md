# Kerfplot

[Workshop guide](https://vetzal.ca/kerfplot/) · [CLI reference](https://vetzal.ca/kerfplot/reference.html)

Plan a cut offline, inspect its path and save a Snapmaker milling program.
Kerfplot is an MIT-licensed Rust port of the workshop operations in
[cnc-gen](https://github.com/svetzal/cnc-gen). It writes files only.

**Experimental.** No hardware tests have been performed. Never run an example
on a machine as supplied. The presets reproduce historical feed choices.
They do not describe measured travel, the installed bed or bracing kit,
stock, clamps, cutter suitability or controller compatibility. Verify these
independently. Export includes spindle start at P100. The SVG projects XY
moves onto one plane and cannot prove clearance or simulate material removal.

## Install

Homebrew supports Apple Silicon Macs and Linux on ARM64 and AMD64.

```sh
brew install svetzal/tap/kerfplot
kerfplot capabilities --json
```

Use `brew upgrade kerfplot` for updates. The
[release archives](https://github.com/svetzal/kerfplot/releases) include
SHA-256 checksums. For the examples below, clone the repository or
download [face.json](https://vetzal.ca/kerfplot/face.json) into an
`examples` directory.

## Desktop editor

Run the editor from the checkout with stable Rust.

```sh
cargo run --locked -p kerfplot-desktop -- examples/part.kerfplot
```

Start with an empty part or open the [sample part](examples/part.kerfplot).
Add and position cuts, reorder them and inspect the full path in 3D.
**Save** writes an editable `.kerfplot` document. **Export G-code** renders
one CNC file. The CLI accepts these documents for check, plan, preview and
export. Existing JSON jobs open as untitled parts.
The [desktop guide](book/src/desktop.md)
explains the controls. Homebrew installs the CLI only. The checked local
installer builds both commands.

## Try a preview

With stable Rust and Cargo installed, run these commands in the checkout.
The preview needs a new destination. Open the result in a browser.

```sh
cargo run --locked -p kerfplot -- job check examples/face.json
cargo run --locked -p kerfplot -- job preview examples/face.json -o face.svg --apply
```

For a checked local install, run `./install.sh` from a clean commit. It needs
jq, rustfmt, Clippy, llvm-tools-preview, cargo-llvm-cov, cargo-deny,
cargo-audit, Python 3.9+ and mdBook 0.5. Run `scripts/book` to build the
guide at `target/book/index.html`. Run `scripts/smoke` afterwards for an offline CLI exercise of
all six operations. It writes to a temporary folder and cleans up after itself.

## Draft a job

```sh
kerfplot capabilities --json
kerfplot cnc face --machine snapmaker-a350-200w --origin center \
  --width 60 --length 30 --depth 0.5 --step-over 2 --json > draft.json
kerfplot job check draft.json --json
kerfplot job plan draft.json
kerfplot job preview draft.json -o draft.svg --apply
kerfplot job export draft.json -o draft.cnc
```

Preview and export report the proposed file. Append `--apply` to create it.
Existing files are protected. Shell redirection itself can overwrite files.
Use a fresh filename. A job input of `-` reads stdin. Warnings go to stderr.
With `--json`, stdout contains one object. Exit 2 indicates invalid command
syntax, 1 a failed operation and 0 success. Check exit status before using
output. A plan includes the job and every move. A null feed denotes a rapid.

Jobs are self-contained JSON for this prototype. The CLI resolves the
`snapmaker-a350-50w` or `snapmaker-a350-200w` feed preset into editable numbers.
The preset name is not retained. Dimensions are mm, feeds mm/min. Positive
depth goes below Z zero. Clearance is an absolute work Z above the surface.
Use `kerfplot cnc <operation> --help` for options.

| Operation | Interpretation |
| --- | --- |
| face, wasteboard | Width and length describe the tool-centre rectangle. The cutter extends a radius beyond it. Choose center or lower-left explicitly. Each layer starts with a helix. Rows cut right to left. |
| drill | Single hole centred at work zero. Helical holes must be wider than the cutter. |
| grid | Choose the centre of the array or the lower-left hole as zero. See [grid example](examples/grid.json). |
| m4 | 4.75 mm shaft with a flat head recess. The historical countersink name does not imply a tapered surface. Specify recess depth from the top. |
| slot | Ramp along the slot. Length is cutter-centre travel along the selected axis. The cutter adds a radius at both ends. |

## Entry and migration from cnc-gen

Jobs without an entry field use `--entry auto`. The CLI writes the resolved
strategy to JSON. Regenerate any programs exported by the initial port.
Previously exported G-code still contains its original moves.

- Face and wasteboard use cnc-gen's entry radius of 10% of cutter diameter.
  The centre is inset at the lower right to keep the circle inside the
  tool-centre rectangle. Set `--helix-pitch` (default 0.3 mm per turn)
  separately from `--step-down` (default 1 mm per layer). Each layer ends
  its descent with a level turn. The cutter retraces each cleared row at
  depth before stepping over. It crosses the finished layer at cutting
  feed to start the next helix. Measure the board and specify its size.
- Drill, grid and both M4 cuts use `--step-down` as pitch (default 0.3 mm).
  Large bores use concentric helices. After the centre clears, each orbit
  steps out by at most `--step-over` (default half the cutter diameter).
  Each ring finishes at depth and retracts before the next descent.
  The 200,000-move limit applies to the entire job. Grid visits each column
  in increasing Y order. M4 recess diameter defaults to 8 mm. Subtract
  cnc-gen's shaft height from total depth to get `--countersink-depth`.
- Slots replace the old vertical step with a ramp limited to 1 mm of drop
  per 20 mm of travel before rounding. Short slots reverse as needed.
  A full level pass finishes each layer. Use center for the old slot datum.
- Vertical cutting requires both `--entry plunge` and `--plunge-capable`
  (JSON `"entry": "plunge"` and `"plunge_capable": true`). This is an
  operator assertion. A tool-sized hole has no room for a helix. Kerfplot
  rejects an entry that cannot fit. It never switches to plunge on its own.

The vertical approach stops at Z zero with the default strategies.
It uses plunge feed (30 mm/min by default). The old separate step-down
feed is absent. Entry feed controls helices, ramps, the first facing row
and lateral step-overs. Check pitch, ramp slope and feeds for your setup.

G-code uses three decimal places. The program assumes
the operator has set work zero and established a clear approach. It ends
retracted at the last XY position, with the spindle off.

See the [plan](PLAN.md), [agent instructions](skills/kerfplot/SKILL.md)
and [licence](LICENSE).
