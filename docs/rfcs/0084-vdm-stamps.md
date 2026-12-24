# RFC 0084 · Vector displacement stamps

**Status** · Stable desktop port. [Request #222](https://github.com/crisprintsstuff/OxyBrush-Beta/issues/222)

A vector displacement map (VDM) describes movement along three axes at
each pixel. A stamp can push vertices sideways as well as lift them from
the surface, which allows details with overhangs on a sufficiently dense
mesh.

## Using a map

Open **Stroke > Load VDM EXR…**. Import selects Draw and the **VDM stamp**
stroke mode. Click once to stamp at the brush radius, or drag to size and
rotate the preview, then release to commit. Escape cancels the preview.
Switch stroke modes to use other stroke types. The last loaded map is
available for the rest of the app session.

Use a flat RGB or RGBA OpenEXR with half- or full-float channels and a
display size of 2 to 2048 pixels per axis. The first RGB layer is used.
Read signed linear RGB values directly. Zero means no movement and
one means one stamp radius at full strength and weight. Red moves right
along the stamp's tangent, green moves up along its bitangent, and blue
moves out along its normal. Image rows run from top to bottom. Alpha has
no effect. Centering an existing map around 0.5 or changing its axes
requires converting it before importing.

## Geometry and persistence

Orient the stamp to the hit normal using the camera's up vector and the
drag angle. Rotate the sampling axes and displacement together. Fit the
image's diagonal to the stamp radius and preserve its aspect ratio.
Bilinear sampling preserves signed components. Use maps with neutral
borders for details that blend into the surface.

Apply a single displacement per vertex with the current brush strength,
pressure, falloff, mask, visibility, and front-face settings. Reflect or
rotate symmetry copies in the same frame and combine overlaps from the
original surface before moving vertices. Use the existing stamp preview
and chunk undo path. Store the resulting mesh in the project.

With Living strokes enabled, capture the signed map, camera up vector and
angle alongside the stamp sample and settings. Saving stroke data embeds
the map in the existing OXSR v14 recipe format. Replay needs no external
file. Edit size, strength, invert and falloff without changing the original
placement. The active brush map is session-only. As with other stroke
recipes, the memory budget limits how many maps remain editable.

## Acceptance

- Import a signed RGB EXR and stamp a pattern with lateral and normal
  movement. Repeat with a 90-degree drag and confirm both the sample and
  displacement rotate.
- Check the brush on a subdivided plane and a curved surface. Check a mask
  and an X-mirrored stamp.
- Confirm preview cancel restores the mesh and commit is one Undo step.
- Reject invalid input while keeping the previously loaded map.

## Follow-up

Bake a stamp from a sculpted UV-mapped plane. Define the baked map's local
frame, sampling and border treatment, then verify a bake/import round trip
before adding map storage to portable brush presets.
