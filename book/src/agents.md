# Agent workflow

Start with `kerfplot capabilities --json`. Check the operator's dimensions,
origin, setup, cutter and material. Ask about missing information before
selecting a preset. Never infer travel limits from the feed values.

This shell example keeps the draft in memory and sends it to the checker
on standard input.

```sh
job=$(kerfplot cnc drill --machine snapmaker-a350-50w --diameter 5 --depth 1 --json) || exit 1
printf '%s\n' "$job" | kerfplot job check - --json
```

Read stdout as JSON and keep stderr for warnings. Exit 0 means success,
1 means the operation failed and 2 means invalid command syntax. Inspect
`error.code` and `error.message` on failure. Stop before export if any
step fails. Keep plunge permission off unless the operator explicitly
requests a plunge and confirms cutter capability.

Use `job plan - --json` to inspect all moves. Report the swept bounds,
entry method, depth, clearance and unverified limits. Show the SVG and
explain its XY projection. Preview the export without `--apply`. Write a
new file only when requested. Never upload or execute it on a machine.

See the [agent skill](https://github.com/svetzal/kerfplot/blob/main/skills/kerfplot/SKILL.md).
