# Kerfplot plan

## Charter

Help makers prepare, inspect and repeat CNC and laser jobs offline, on their
own or with a software agent. A portable job describes the work. Both the
preview and the post-processor consume the planned motions. CAD modelling,
direct machine control and unattended operation stay outside this scope.

## Starting point

The CLI supports one operation per job. The Armature and egui inspector
opens saved jobs and shows rounded moves, playback and a depth profile. Six milling operations cover the four
commands and two utility scripts in cnc-gen. The A350 presets include the
historical 50 W feeds and the experimental local 200 W feed changes.
The CLI requires an explicit origin where cnc-gen versions disagreed.
The core tests cover physical outcomes rather than copying old text output.
Private designs, toolpaths and the unfinished laser-gen and gcode-gen
checkouts remain outside this repository.

## Next milestones

1. Qualify a setup. Separate machine travel, accessories, toolhead, cutter,
   stock placement and material settings. Measure the installed A350 with
   its bracing kit. Check swept bounds and fixture interference. Compare
   known facing jobs and review entry strategies before physical trials.
2. Prepare a job visually. Add operation selection, parameter editing
   and a preview of the revised job. Import historical G-code with
   explicit diagnostics for instructions that cannot be interpreted.
3. Compare laser samples. Recreate laser-gen's power gradients and rectangles
   with a measured laser profile. Verify power-off travel separately from CNC
   retracts. Keep shared coordinates and units in the core.
4. Prepare multi-operation parts. Add portable versioned jobs, contours,
   pockets, tool changes and SVG/DXF import. Use an end jig as a private
   acceptance exercise. Keep public fixtures synthetic.
5. Add stock removal previews and a second controller only with independent
   reference jobs. Revisit mesh machining and rotary work after that.

Split planning crates when distinct CNC and laser behaviours justify them.
Keep controller commands out of machine profiles. Preserve existing jobs
through explicit migrations as the format evolves.
