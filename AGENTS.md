# Working on Kerfplot

Read README.md and PLAN.md first. Use stable Rust 2024 and trunk-based
development on main. Keep dependencies and lint policy in the workspace.
Run scripts/check before pushing and scripts/smoke with the built binary
for CLI changes. Install only a checked clean commit.

Keep the planner and output adapters deterministic. Test observable geometry,
clearance, output and rejection cases in memory. Keep filesystem and process
exercises in the separate smoke suite. Do not hide unsupported instructions
or treat a successful plan as machine qualification.

Use synthetic examples. Never publish personal designs, local settings,
credentials or tracker exports. The optional local tracker connection is
ignored by Git. Read the product charter with et charter --json from this
directory when connected. Contributors need no account to build or test.
