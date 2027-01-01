# Architecture and checks

The CLI crate resolves options and handles files. The core crate turns a
job into absolute tool-centre moves. The output crate checks those moves
at controller precision before rendering SVG or Snapmaker G-code. Both
outputs consume the same plan.

Keep geometry deterministic. Test motion outcomes and rejection cases
in memory. Exercise filesystem behaviour through the separate smoke script.
Use synthetic fixtures. Keep personal designs and local settings private.

## Build the guide

Install stable Rust, Python 3.9 or newer and mdBook 0.5. Run the following
from the repository root.

```sh
cargo install --locked mdbook
scripts/book
```

Open `target/book/index.html`. The script builds the CLI, runs the sample
commands and generates the diagrams and [command reference](reference.md).
Edit the Markdown under `book/src`. Generated files stay under `target`.

## Check a change

Install the [project prerequisites](https://github.com/svetzal/kerfplot#try-a-preview).
Run `scripts/check` before pushing. On a clean commit, `./install.sh`
runs the gates and installs the CLI. Run `scripts/smoke` to exercise both
presets and all six operations. A successful check on main publishes the
guide through GitHub Pages.

See the [project plan](https://github.com/svetzal/kerfplot/blob/main/PLAN.md)
for proposed laser and desktop work.

## Publish a release

Update the workspace version, lockfile and changelog. Run the gates and
push main. Tag that commit with the matching stable version (for example,
`v0.1.1`) and push the tag. Each native runner extracts its archive,
checks the CLI version against the tag and runs the smoke suite.
The Linux builds use musl. After all checks pass, the release job publishes
the archives and SHA256SUMS, then updates the Homebrew formula on main
using the tap's dedicated deploy key. Check both repositories if the
release succeeds but the tap push fails. Preserve published archives.
