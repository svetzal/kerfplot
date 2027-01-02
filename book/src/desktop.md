# Create and edit a part

The desktop editor ships in the source checkout. The Homebrew formula
installs the CLI. Run the editor from the repository root with stable Rust.

```sh
cargo run --locked -p kerfplot-desktop -- examples/part.kerfplot
```

Omit the path to start with an empty part. Choose **Open** or drop a
document on the window. An old single-job JSON file opens as an untitled
part. Save it under a new name to keep the original.

## Arrange operations

Set the cutter diameter and clearance for the whole part. Choose **Add
operation** to insert a bore, grid, M4 recess, slot, facing or wasteboard
cut. New operations use the experimental A350 200 W feed preset.
Select a row to edit it. In a part with several operations, the selected
path appears brighter and thicker in 3D and top view. Selection leaves the
playback position alone. Upcoming moves stay grey until the cutter reaches
them. **Isolate current cut** follows playback, regardless of selection.

X and Y position the operation's local origin
relative to work zero. All depths refer to the same Z zero. If you face
the surface first, include the removed material in later depths.

Use **Duplicate** to repeat a cut, then change its position. **Up** and
**Down** change execution order. **Remove** deletes the selected cut.
The tool retracts to the shared clearance before it travels to the next cut.
Check that this height clears all fixtures.

Drag a number or click it to type a value. Dimensions are millimetres.
Scroll down for entry and feed controls. The 50 W and 200 W buttons
replace cutting and entry feeds only. Verify feeds against your setup.
Changing cutter diameter clears any previous plunge confirmation.

The path updates as you edit. If a setting fails validation, correct
the indicated problem to restore the preview and enable saving.
Try **Bore** with a 24 mm diameter, 3 mm cutter and 2 mm depth. Clear
**Auto** to set a 2 mm step-over. Inspect the six concentric cuts.

## Save and export

**Save** writes the current part. **Save As** creates a separate file.
An asterisk marks unsaved edits. Use Command on macOS or Ctrl elsewhere
with N, O, S or Shift+S for New, Open, Save or Save As.

A version 1 `.kerfplot` file stores JSON with the cutter diameter,
clearance and ordered operations. It omits generated motion. Choose
**Export G-code** for a separate `.cnc` file. Choose a fresh filename
for each export. To inspect and render the same document from the terminal,
run these commands.

```sh
kerfplot job check examples/part.kerfplot
kerfplot job preview examples/part.kerfplot -o part.svg --apply
kerfplot job export examples/part.kerfplot -o part.cnc --apply
```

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
check fixtures, travel limits or tool suitability.
The desktop app cannot operate the machine.
