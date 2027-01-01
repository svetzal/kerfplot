# Six milling operations

Each command below prints a plan summary without creating a file. Add
`--json` to obtain a reusable job. All examples use synthetic dimensions.

## Face and wasteboard

```sh
kerfplot cnc face --machine snapmaker-a350-200w --origin center --width 60 --length 30 --depth 0.5 --step-over 2
kerfplot cnc wasteboard --machine snapmaker-a350-200w --origin lower-left --width 60 --length 45 --depth 0.5
```

Both operations use the [facing pattern](start.md). Width follows X.
Length follows Y. Step-over must be smaller than cutter diameter.
Each layer starts with a helix. The tool cuts right to left and retraces
the cleared row at depth before stepping over. It returns across the
finished layer to enter the next one. Supply measured wasteboard dimensions.

## Drill and grid

```sh
kerfplot cnc drill --machine snapmaker-a350-50w --diameter 5 --depth 1
kerfplot cnc grid --machine snapmaker-a350-50w --origin lower-left --columns 3 --rows 2 --pitch-x 15 --pitch-y 15 --diameter 5 --depth 1
```

Drill bores a hole at the origin. A helical bore must be wider
than the tool. For example, try this larger hole.

```sh
kerfplot cnc drill --machine snapmaker-a350-200w --diameter 24 --tool-diameter 3 --step-over 2 --depth 2
```

The cutter starts on a 1.5 mm radius so it sweeps the centre. It spirals
down, finishes the floor with a level turn, returns to the centre and
retracts. It repeats at radii of 3.5, 5.5, 7.5, 9.5 and 10.5 mm.
The last increment is only 1 mm. Add the 1.5 mm tool radius to get the
requested 12 mm hole radius.

![Concentric passes for a 24 mm bore](bore.svg)

For drill, grid and M4, `--step-over` (JSON `operation.step_over`) controls
radial spacing after the centre pass. It defaults to half the cutter
diameter and must be positive and smaller than the diameter. The head
recess starts from the cleared shaft. Each new ring uses the same
`--step-down` pitch. Large or deep jobs can exceed the 200,000-move limit.
Check machine travel and tool reach separately.

The [grid](coordinates.md)
repeats the bore up each column before advancing in X. The cutter retracts
between holes. Pitch on each repeated axis must prevent overlap.

## M4 recess

```sh
kerfplot cnc m4 --machine snapmaker-a350-200w --depth 6 --countersink-depth 2
```

The tool bores a 4.75 mm shaft hole to Z -6 and then a flat-bottomed
8 mm recess to Z -2. The historical option name describes a counterbore.
It does not cut a taper. Use `--diameter` for the head recess. For a
cnc-gen job, subtract shaft height from total depth to get recess depth.

## Slot

```sh
kerfplot cnc slot --machine snapmaker-a350-200w --origin center --length 10 --axis horizontal --depth 1
```

The [ramp](entry.md) follows X for horizontal slots and Y for vertical
ones. Length measures centre travel. The default cutter makes the nominal
overall length 13.175 mm here. Slot width equals tool diameter.
