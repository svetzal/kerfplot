# Kerfplot

Plan a cut offline, inspect its path and save a Snapmaker milling program.
Kerfplot is an MIT-licensed Rust port of the workshop operations in
[cnc-gen](https://github.com/svetzal/cnc-gen). It writes files only.

**Experimental.** No hardware tests have been performed. Never run an example
on a machine as supplied. The presets reproduce historical feed choices.
They do not describe measured travel, the installed bed or bracing kit,
stock, clamps, cutter suitability or controller compatibility. Verify these
independently. Export includes spindle start at P100. The SVG projects XY
moves onto one plane and cannot prove clearance or simulate material removal.

## Try a preview

With stable Rust and Cargo installed, run these commands in the checkout.
The preview needs a new destination. Open the result in a browser.

```sh
cargo run --locked -p kerfplot -- job check examples/face.json
cargo run --locked -p kerfplot -- job preview examples/face.json -o face.svg --apply
```

For a checked local install, run `./install.sh` from a clean commit. It needs
jq, rustfmt, Clippy, llvm-tools-preview, cargo-llvm-cov, cargo-deny and
cargo-audit. Run `scripts/smoke` afterwards for an offline CLI exercise of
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
| face, wasteboard | Width and length describe the tool-centre rectangle. The cutter extends a radius beyond it. Choose center or lower-left explicitly. Rows run right to left and plunge vertically. |
| drill | Single hole centred at work zero. Equal tool and hole diameters produce a direct plunge. Larger holes use a segmented helix up to twice the tool diameter. |
| grid | Choose the centre of the array or the lower-left hole as zero. See [grid example](examples/grid.json). |
| m4 | 4.75 mm shaft with a flat head recess. The historical countersink name does not imply a tapered surface. Specify recess depth from the top. |
| slot | Length is cutter-centre travel along the selected axis. The cutter adds a radius at both ends. |

The planner requires a plunge-capable tool for vertical entries. Unlike the
legacy facing default it does not bore an entry helix. Helical step-down is
per revolution. G-code uses three decimal places. The program assumes
the operator has set work zero and established a clear approach. It ends
retracted at the last XY position, with the spindle off.

See the [plan](PLAN.md), [agent instructions](skills/kerfplot/SKILL.md)
and [licence](LICENSE).
