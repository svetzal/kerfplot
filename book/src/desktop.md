# Create, edit and inspect a job

The desktop editor ships in the source checkout. The Homebrew formula
installs the CLI. Run the editor from the repository root with stable Rust.

```sh
cargo run --locked -p kerfplot-desktop -- examples/face.json
```

Omit the path to open a sample grid. Use **Open job** or drop a JSON job
onto the window. Use the original job, not an exported program or a motion
list. If a file fails validation, the previous job stays visible and the
message identifies both files.

## Prepare a job

Choose **New job** and select facing, a bore, a hole grid, an M4 recess,
a slot or a wasteboard. Each template uses example dimensions, a 3.175 mm
cutter and the experimental A350 200 W feed preset. For an existing job,
open the file and choose **Edit job**. Its saved settings take precedence.

Drag a number or click it to type a value. Dimensions are millimetres.
Scroll down for entry and feed controls. The 50 W and 200 W buttons
replace cutting and entry feeds only. Verify feeds against your setup.
Changing cutter diameter clears any previous plunge confirmation.

The path updates as you edit. If a setting fails validation, correct
the indicated problem to restore the preview and enable saving.
Try **Bore** with a 24 mm diameter, 3 mm cutter and 2 mm depth. Clear
**Auto** to set a 2 mm step-over. Inspect the six concentric cuts.

Choose **Save as** and use a new JSON filename. Existing files are
protected. **Cancel** restores the previous inspection. To check the
saved copy in the terminal, run `kerfplot job check job.json` with its path.

## Follow the cutter

The view controls sit inside the preview, above the path.
The inspector opens in **3D**. Drag to orbit, Shift-drag to pan and
scroll to zoom around the pointer. **Fit view** centres the path at the
current angle. **Reset** restores the original camera and zoom.
The grid lies at Z zero. The cross marks work zero in the full view.

For a bore, select **Isolate current cut**. This follows one continuous
sequence of feed moves between rapids. Scrub through the job to inspect
successive rings or holes. Tilt the view close to horizontal to see
each descending turn and the level finishing pass. The 3D view uses the same
scale for X, Y and Z. Zoom in to inspect closely spaced turns.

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
check fixtures, travel limits or tool suitability. Use the CLI for G-code export.
The desktop app cannot operate the machine.
