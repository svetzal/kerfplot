# Inspect a saved job

The desktop inspector ships in the source checkout. The Homebrew formula
installs the CLI. Run the inspector from the repository root with stable Rust.

```sh
cargo run --locked -p kerfplot-desktop -- examples/face.json
```

Omit the path to open a sample grid. Use **Open job** or drop a JSON job
onto the window. Use the original job, not an exported program or a motion
list. If a file fails validation, the previous job stays visible and the
message identifies both files.

## Follow the cutter

The inspector opens in **3D**. Drag to orbit, Shift-drag to pan and
scroll to zoom around the pointer. **Fit view** centres the path at the
current angle. **Reset** restores the original camera and scale.
The grid lies at Z zero. The cross marks work zero in the full view.

For a bore, select **Isolate current cut**. This follows one continuous
sequence of feed moves between rapids. Scrub through the job to inspect
successive rings or holes. Tilt the view close to horizontal to see
each descending turn and the level finishing pass. Increase **Z scale**
to spread shallow turns apart. Only 1× shows the same scale on all axes.
The job, position readout and exported coordinates remain unchanged.

Choose **Top** for the cutter footprint across the whole job. Drag to pan.
Sweep dimensions include the cutter radius on both sides.

Use **Start**, then **Play**. Playback advances one move per frame and
does not estimate elapsed machining time. Scrub with the slider or step
one move at a time with the left and right arrows. **End** shows the
complete path and final position.

The gold marker follows the cutter. In isolation the marker disappears during rapid travel. Below the surface, gold lines show
descent and turquoise lines show level cuts. Purple shows travel. Muted
lines show upcoming moves. The 3D view shows centre lines. Top view can hide overlapping moves. Inspect the Z profile to distinguish repeated turns. The top
half spans clearance to zero. The bottom half spans zero to target depth.
The horizontal axis counts moves.

The inspector uses the same rounded moves as G-code export. The shading
illustrates the cutter footprint. It does not simulate stock removal or
check fixtures, travel limits or tool suitability. The inspector cannot
change a job, write G-code or operate the machine.
