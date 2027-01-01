# First preview

Kerfplot plans one milling operation at a time. You can inspect the path
offline, change the job and export experimental Snapmaker G-code.
Kerfplot has no connection to the machine.

> **Use these examples for software tests only.** No hardware qualification
> has been performed. Exported programs start the spindle at P100.
> Check the controller, work zero, stock, tool, feeds, fixtures and travel
> independently before considering any cut.

## Install

Install stable Rust with [rustup](https://rustup.rs/), then run the following
commands in a terminal. Keep the checkout for the sample files.

```sh
git clone https://github.com/svetzal/kerfplot.git
cd kerfplot
cargo install --locked --path crates/cli
kerfplot capabilities --json
```

If the shell cannot find Kerfplot, check that Cargo's bin directory is on
your PATH. Contributors should use the [checked install](development.md).

## Inspect a facing pass

Run these commands in the checkout. Use a fresh output name.

```sh
kerfplot job check examples/face.json
kerfplot job plan examples/face.json
kerfplot job preview examples/face.json -o face.svg --apply
```

Open `face.svg` in a browser. Find the work origin at the centre and the
small entry circle near the lower right. The path spans 60 × 30 mm.
The cutter extends beyond those dimensions.

![Facing preview with horizontal passes and a centred origin](face.svg)

The preview flattens every layer into one XY drawing. See the
[entry diagrams](entry.md) to follow the cutter below the surface.
