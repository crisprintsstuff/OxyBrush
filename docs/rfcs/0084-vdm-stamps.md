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
placement. Save a brush preset to reuse the active map in another session. As with other stroke
recipes, the memory budget limits how many maps remain editable.

## Acceptance

- Import a signed RGB EXR and stamp a pattern with lateral and normal
  movement. Repeat with a 90-degree drag and confirm both the sample and
  displacement rotate.
- Check the brush on a subdivided plane and a curved surface. Check a mask
  and an X-mirrored stamp.
- Confirm preview cancel restores the mesh and commit is one Undo step.
- Reject invalid input while keeping the previously loaded map.

## Portable presets

With **VDM stamp** active, open **Brush > Presets…**. Use **Save current
brush** to keep the stamp in the library or **Export current…** to share
it directly. Right-click a saved stamp for **Export to a file…**. Use
**Import file…** to load it and add it to the receiving library. The map
travels with the settings, including radius, strength, falloff, focal
shift and pressure curves. Placement and rotation come from each new drag.

Stable and Beta use the same binary `.oxbrush` format for VDM stamps.
The eight bytes `OXYVDM1\n` precede three little-endian u32 values
giving the UTF-8 settings length in bytes, width and height. The usual
text settings (up to 64 KiB) are followed by one signed RGB triple per
pixel in row order, each channel a little-endian f32. Dimensions follow
the EXR limits above. The reader checks the file length, Draw brush and
finite vectors before applying the preset. No EXR path is required.

Ordinary presets keep their existing text format and one-line codes.
Codes cannot carry a displacement map, so VDM brushes offer file sharing
only. This feature does not change project or Living Stroke formats.

## Baking a sculpted plane

Select the built-in Plane or a flat rectangle with a single, unmirrored
rectangular UV island. Choose **Stroke > Bake VDM > Capture flat base**.
The reference accepts up to two million vertices and two million triangles.
Sculpt without changing topology or UVs. The optional `VDMB` project
section saves the original positions with a piece index and topology/UV
signature. Older readers can skip this section. Reopening and recovery
remap the base into the loaded mesh's vertex order.

Choose a longest side from 256 to 2048 pixels and **Bake EXR…**. Each
vertex's displacement is measured from its captured position in the
plane's right, up and normal directions, divided by the stamp radius.
This is half the diagonal, adjusted when the pixel aspect ratio rounds
so the brush still covers the entire plane.
Sampling the original UV triangles retains sideways movement even where
the sculpt folds over itself. The built-in plane uses X and −Z without
adding UVs to the mesh.

For a matching stamp, use a flat target of the same size. Align the view
with the plane's axes and click its center at the displayed model radius
with strength 1, Constant falloff, full pressure, symmetry off and no mask.
The baker compensates for bilinear filtering where vertices have distinct
texels. For dense detail, choose at least two pixels per grid interval.
Detail finer than the output resolution can soften. **Fade edges** is off
by default and tapers the outer 5% to zero when enabled.
