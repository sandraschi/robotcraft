# saschirob in Overte - no fake JSON, just the two real steps

Overte has no headless import and no local project format worth
committing: a model enters a domain by URL. So the honest scaffolding
is a one-liner server plus the exact click path - no invented entity
schema, no placeholder files pretending to be a deployment.

## Spawn the robot

1. Serve the model folder (one line, run from the repo root):
   `py -3 -m http.server 8099 --directory models/gltf`
2. In the Overte Interface app: Create → Model, paste
   `http://<your-lan-ip>:8099/saschirob.glb`, place it in the dojo
   corner next to the dock coordinates (`x=-0.85` in dims).

## Notes

- `models/gltf/saschirob.glb` is the validated 28/28-node Y-up export
  (see `models/README.md`); refresh step 1's folder after a regen.
- Physics stays in MuJoCo/Isaac - Overte gets the good-looking
  static guest (see `simulation/ENVIRONS.md` rule 2).
