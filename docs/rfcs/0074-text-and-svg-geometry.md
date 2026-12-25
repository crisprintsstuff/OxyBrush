# RFC 0074 · Text and SVG geometry

**Status** · Stable desktop port with paths, placement, transform gizmos and edge finishes. [Beta request #154](https://github.com/crisprintsstuff/OxyBrush-Beta/issues/154)

## Workflow

Open **Pieces > Add > Text…** to type, paste or load plain text. Choose a
font and set alignment and spacing. **Pieces > Add > SVG…** opens the
same preview with shapes from a local SVG. Set size and depth, then
adjust offset and rotation on each axis. **Apply** adds a mesh piece
in a single Undo step. **Cancel** discards the draft. Saved projects
carry the applied geometry and reopen without the source font or SVG.

Choose **Fill** for solid
letters or **Outline** to extrude a band with a width in ems. The band can
be inside, centered on, or outside the glyph boundary. Text uses bundled Inter
Regular or SemiBold, or a local TTF/OTF chosen in the font picker.
It shapes each line with OpenType kerning and glyph advances. Extra
spacing applies between shaped clusters. Text input is limited to 4 KiB
of UTF-8, local fonts to 32 MiB, and outlines share the SVG geometry budget.
A missing glyph, unsupported outline, or empty result keeps the last
valid preview.

## SVG extrusion

Choose **Pieces > Add > SVG…** or search for **Extrude SVG** in Find
command. The viewport draft has **Size** for the original longest side, **Depth**
for the extrusion distance, and **Offset** and **Rotation** for placement.
After applying, the piece can also use the normal gizmo. Each tab owns
its draft, and a failed load leaves the last preview available.

The importer unions filled paths and shapes, respects nonzero and even-odd
fill, and reads group transforms and viewBox. It accepts local SVG files
up to 2 MiB and caps flattened outline complexity. Convert embedded text to vector paths in the
authoring app. Raster images, clip paths,
masks, and filters require a filled vector export.

### SVG stroke controls

Stroke extrusion uses each path's SVG width, cap, join, miter limit, and
dash pattern. **Stroke width** scales the widths together from 0.1× to
4× while keeping the original drawing's mesh frame. Open paths always
use centered alignment. For closed paths, **Centered** straddles the
outline, **Inside** extends the full width into the interior, and
**Outside** extends the full width outward. Stroke-only compound paths
use even–odd nesting to identify the interior and its holes. When a
path has a fill rule, that rule defines the interior. Filled and stroked
regions form one union, so an inside stroke on an already-filled shape
is covered by that fill.

Width and alignment changes rebuild the extrusion in the background.
Apply uses the preview for the current settings. If a rebuild fails,
**Keep last preview** restores the last working settings.

## Shared geometry

Convert glyph outlines and SVG path geometry to the same set of closed
2D contours. Apply SVG transforms and the document viewBox, and flatten
curves to a tolerance in the resulting model units. Resolve contour
overlap and holes using the source fill rule before building the
boundaries. Tessellate the caps with holes intact, reuse the cap boundary
vertices on the walls, and orient the back cap and the hole walls
consistently. The output is an ordinary piece, with distinct face groups
for the front, back, and sides for editing and printing.

Read vector paths and shapes from the local document. Report linked
resources, scripts, external font references, and animation as
unsupported. Bound input and flattened path complexity and build large
previews off the UI thread.
Apply the newest preview for the current document only.

## Placement and edge finishes

**Path** offers a straight baseline, a circle with a 15° to 330° sweep,
and a cubic curve with two adjustable heights. Each shaped text cluster
turns with the path tangent. SVG paths bend as a single mesh. Reduce
the sweep or the heights if a bend would fold the caps.

**Pick tangent** aligns the extrusion with the visible surface at a click.
**Pick conformed** projects the extrusion onto a snapshot of that piece
(up to one million triangles). The draft follows the surface along the
picked normal. Adjust **Size**, **Offset** and **Rotation** and pick again
if the model changes. Shrink the artwork or use tangent placement if
part of the outline misses the surface.

For free and tangent placement, enable **Transform gizmo**. Drag arrows
to move, rings to rotate and cubes to scale. Shift snaps the drag. Escape
during a drag restores its starting position. **Reset gizmo transform**
keeps the numeric settings. Conformed drafts use numeric controls so the
placement stays on the surface. Drag off the handles to navigate.

**Edges** applies a chamfer or a four-segment fillet before bending
or projecting the mesh. Set the front and back radii separately in model
units. Zero leaves that edge sharp. Their sum must be less than the
depth and the inset must fit the outline. The finished front and back
edges each get a face group.

While geometry is being rebuilt, the last valid preview stays visible.
Only the current result can be applied. Apply transfers the displayed
mesh directly into the project. Undo and Redo restore the scene without
running projection or loading the source artwork again.

## Acceptance

- Extrude text containing A, O, and B. The counters stay open and the
  result is manifold through save, reopen, export, Undo, and Redo.
- Import paths with a concave outline, nested holes, multiple shapes,
  and transformed groups. Test both SVG fill rules with overlapping
  contours. Verify cap normals and the front, back, and side groups.
- Cancel from a populated draft and verify the piece list and history.
  Apply from the preview, undo once, and verify the original scene.
- Test a malformed SVG and a large input. Report errors without replacing
  the last good preview or locking the editor.
