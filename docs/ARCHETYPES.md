# Archetypes: film and TV robots as design briefs

Film and TV robots are the public's spec sheet. "Like Rosie from The Jetsons" tells a listener
in three words what a robot is for, how big it is and how it moves. This page uses the classics
as shorthand for the fleet's own designs. It is a design vocabulary, not a build list.

## The legal line

- Describing a design by its archetype is free: "a Rosie-like housekeeper", "a
  Johnny-5-style tracked base".
- The names, the look and the designs of the characters belong to their studios and rights
  holders. A replica for your own shelf is one thing; a kit, product, demo prop or marketing that
  uses the name or the look is not. The same rule as "Usonian-inspired" versus "Frank Lloyd
  Wright" in `builderbot/research/Construction printing in Austria.md`.
- Voices of real actors are a personality-rights matter, separate from the character: do not
  clone or imitate a living actor's voice for a demo or product.

Not legal advice; who holds which rights for each character was not researched.

## Archetype table

| Archetype (first appearance) | What it really is | Fleet match |
|---|---|---|
| Maria (Metropolis, 1927) | The first film humanoid | Saschirob's lineage, for the talk slide |
| Gort (The Day the Earth Stood Still, 1951) | Guardian: stands, watches, intervenes | Jeeves security-patrol variant (`saschibot/JEEVES_HOMEBOT_TRAJECTORY.md`) |
| Robby (Forbidden Planet, 1956) | Domestic servant and fabricator: speech, two manipulators, makes things on request | Saschirob plus makercraft |
| Rosie (The Jetsons, 1962) | Housekeeper on a single wheel or omnidirectional base, one or two arms | Robocar class L with a mast (`robocar/PRD.md`); the Jeeves homebot path |
| B-9 (Lost in Space, 1965) | Companion on tracks with sensors and a warning voice | Robocar XL with track module |
| Huey, Dewey, Louie (Silent Running, 1972) | Small gardening and maintenance drones | Robocar class S/M outdoors |
| R2-D2 (Star Wars, 1977) | Utility droid: tool turret, ports, periscope camera | Robocar class M with a tool turret |
| T-800 (The Terminator, 1984) | Full humanoid endoskeleton | Saschirob is the friendly version; the hands are the hard part |
| Johnny 5 (Short Circuit, 1986) | Tracked base, two arms, pan-tilt head | Robocar XL with track module and gimballed claw, almost one to one |
| WALL-E (WALL-E, 2008) | Compacts waste into blocks and stacks them | Builderbot with the earth block press (below) |

## The useful one: WALL-E and the earth block press

WALL-E presses what is lying around into blocks and stacks them. The real-world counterpart is
the compressed earth block (CEB): a press squeezes damp soil, often with a few percent of cement
or lime, into masonry blocks on site. Manual presses have existed since the 1950s, hydraulic ones
are standard equipment in earth building.

For builderbot that is a third tool option: the soil dug out for the foundation becomes the wall
material, so the biggest material cost and most of the transport drop out. See
`builderbot/PRD.md` (Tool C) and the `block-press` assembly in `assets/builderbot/`.

## Building archetypes: traditional methods as briefs

Sandra's rule of 2026-12-21: all traditional building materials and methods are fair game for
builderbot. Each one is a brief in the same way as the robots above: one word sets the picture.

| Archetype | What it really is | Builderbot match |
|---|---|---|
| Igloo (Inuit snow house) | Snow blocks cut from wind-packed snow, laid in a rising spiral so each block leans on the one before; self-supporting dome, no formwork; entrance tunnel below floor level as a cold trap, raised sleeping platform, vent in the crown | Tool A (block layer) with a snow saw instead of a gripper: Tool D (`builderbot/PRD.md` section 3.2) |
| Icehotel (Jukkasjärvi, Sweden) | Luxe at scale: "snice" (snow and ice) sprayed over steel forms, river ice cut into blocks, rebuilt every winter | Shows a seasonal snow building can be a business; forms plus spraying, not block laying |
| Fischerhütte with earth walls and reed roof (Neusiedler See) | Two traditions combined, not one documented house type: the east's earth walls ("gesatzte" Wellerlehm, hidden under lime wash) and reed thatch from the lake (old reed roofs survive in Illmitz's village centre; a new one won the Burgenland architecture prize 2025 in Weiden am See). No source ties the two together as the Seewinkel house. Burgenland requires every roof covering, reed included, to reach fire class B_ROOF(t1), so a thatch roof needs a fire-tested build-up or an approved deviation. A new hut in the protected reed belt is very unlikely; ordinary building land in a lake village is the realistic site | Tool C (earth block press) for the walls; the roof stays a thatcher's craft. Sources: "Earth building in Austria" research notes, 2026-12-21 |
| Usonian textile block (Frank Lloyd Wright, 1920s-50s) | Patterned concrete blocks with steel in the joints | Tool A with cast blocks; see the research report |

The luxe igloo on Svalbard (Sandra's brief, 2026-12-21) adds a requirement no other archetype
has: polar bear protection. An igloo is not bear-proof; a bear digs through snow walls. Svalbard
field-camp practice is a trip-wire flare perimeter, a night watch and a rifle plus a scaring
device outside the settlements. The fleet match for the watch is the Gort archetype: a robocar
patrol with a thermal camera that wakes the camp. Deterring the bear stays with humans; polar
bears are strictly protected. None of this is researched yet.

## How to use this page

- In a PRD or a pitch, name the archetype once to set the picture, then describe the fleet
  design in its own words.
- When a new robot idea comes up, check here first: the archetype usually already has a fleet
  match.
