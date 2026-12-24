# RFC 0059 — Surface fur

- **Status:** Viewport coats, editable locks, Twist and Braid, guide combing, Grab/Smooth/Pinch grooming, local strand length edits, adaptive preview density, rebinding, and print baking implemented
- **Scope:** Short groomable coats on sculpt pieces.

## Workflow

Select a sculpt piece and open **Materials > Fur** in the inspector. Choose
**Visible faces**, **Masked**, or **Face group**. All three respect faces hidden
with the Visibility tools. **Visible faces** includes every unhidden face on the
piece, including those facing away from the camera. Set **Spacing**, **Length**,
**Width**, and **Seed**, then click **Grow fur**. Smaller spacing makes a denser coat.
**Remove coat** clears the preview. Growing, resizing, and removing a coat
each support Undo and Redo. Click **Comb** and drag on the surface or across overhanging strands. The current brush size and strength set its reach and influence. Release
to record one undo step. Escape cancels a drag or leaves Comb when idle.

**Coat color** gives the strands a solid color or a separate root and tip
color. Color edits update the viewport, support Undo, and save in the optional
`FCL1` project section with the piece.

The piece owns its coat. Roots follow position edits and appear only on visible
faces. Save and reopen the project to continue with the same roots. After a
topology change the coat stays saved and the preview pauses. Use **Rebind coat**
to transfer the saved groom to the new mesh, **Grow fur** for a fresh coat, or
Undo to restore the original mesh. Fur is available on single-level sculpt meshes.

## Surface binding and preview

Reuse the area-weighted minimum-spacing sampler from
[Surface instances](0022-surface-instances.md). The sampler considers visible
triangles at generation time. Masked placement uses the mean corner mask and
face-group placement uses the triangle's group. Keep the triangle, barycentric
weights, and stable random key for each root. The seed changes layout, turn,
and length variation. Length and width edits preserve the existing placements
and grooming. Growing a new layout starts a new coat, and Undo restores the
previous groom.

Evaluate a root position and normal from its current triangle. Draw a shared
tapered strand ribbon at each root with the viewport instancing path. Cap a
coat at 20,000 preview strands. Cache the transforms by topology, face state,
and mesh edits. Generation runs as a background job. Strand geometry stays in
the viewport, so the original sculpt remains the piece in the outliner.

The optional `FUR1` project section stores parameters, a topology signature,
and bounded root records. Loading remaps face indices as meshes are packed
into chunks. An older reader can skip the section and open the sculpt.

## Coat gradients

With separate root and tip colors, **Gradient center** sets the midpoint
along the strand (0–100%) and **Gradient spread** sets the transition width
(1–100%). The renderer interpolates height across the ribbon and mixes linear
colors per pixel. A continuous slider drag updates the preview in one Undo step.

Keep the original colors in `FCL1`. Only nondefault controls add an optional
`FCG1` section after it, containing three bytes for version 1, center and
spread. Missing or damaged settings keep the original linear gradient
(50% center and 100% spread). Older readers can skip the extra section.

## Guide grooming

Prepare a sparse set of guides on a worker when Comb is first used. Pick
guide roots in spatial cells, with separate guides for opposed normals.
Each strand stores weights for up to three nearby guides on its side of
the surface. A swept brush stroke updates the nearby guides in their
surface tangent frames. Guide influence leans strands toward the stroke
direction as the host deforms.

The optional `FGR1` section stores the guide headings and strand weights
with the coat. Binding indices refer to the saved root order, so the
mesh's triangle packing during load leaves the groom intact.

### Picking beyond the silhouette

A surface hit keeps the existing surface brush. When the pointer misses the
sculpt, pick the closest projected strand centerline within brush reach.
Use the same root transforms and ribbon bend as the viewport. Exclude hidden
and shaved strands and keep the original root indices. Picking uses the full
coat even when zooming out reduces the displayed density.

Keep that depth for the stroke and sweep between samples, including the
piece’s symmetry copies. Comb and sculpt tools edit the bound guides. Length
tools edit roots directly. A press clear of the coat leaves orbit available.

## Groom and edit length

**Sculpt fur** directs Grab, Smooth, and Pinch at the coat. The mask, hidden faces, and symmetry apply to grooming. Each stroke records one Undo step. Roots stay attached while the brushes change the guide headings.

Use **Scissors**, **Razor**, or **Extend** to trim, shave, or regrow a patch. Local lengths save in the optional `FTR1` section and survive rebinding. Both the viewport and print bake use the edited strands.

Coats support up to 60,000 strands and the panel shows when the cap is reached. Coats above 20,000 strands use the optional `FUR2` section. Earlier versions can open the sculpt and skip the dense coat.

## Editable locks

Choose **Materials > Fur > Locks > New lock** and click the sculpt. A lock
collects unassigned roots within the brush radius on that side of the surface.
Hidden faces and fully masked roots are excluded. Each coat supports up to 32
locks. The nearest eligible root anchors the guide.

Drag on the sculpt to lay the selected lock in its anchor's tangent plane.
The strands retain their individual roots and lengths. A lock with a direction
overrides the underlying groom for its members in the preview, strand picker
and print bake. **Remove lock** reveals the underlying groom. Creation, each
completed drag and removal have separate undo steps. Press Esc during a drag
to cancel it or when idle to exit. Choose a saved lock to resume editing.

The optional `FLK1` section records the coat topology signature, member
indices, anchor, tangent direction and heading for rebinding. Older readers
can skip it. Invalid lock data leaves the coat and base groom available.
**Rebind coat** keeps matched members and uses a surviving member as the
anchor if necessary. Locks with no matches disappear. Growing a fresh coat
replaces the previous locks.

### Multi-point guides

Select a lock and choose **Edit points**. Drag a handle to bend that part of the
guide. The root stays fixed. The tip can bend while keeping its height.
**Insert point** splits a segment at its midpoint. **Remove point** joins the
segments on either side of an interior point. Each completed edit records one
undo step. A drag on the sculpt away from handles still lays the whole lock.

A guide has two to eight points including the root and tip. Each stores
normalized height and bend in the lock's plane. One cached ribbon per edited
lock supplies the viewport geometry, with each strand's original root, width
and length. Picking and print baking follow the same piecewise linear
centerline. The print bake thickens and samples tufts at the chosen voxel
resolution. The embedded base joins the first bend at the surface root.

The optional `FLK2` section follows `FLK1` only when a lock has custom
points. The reader checks the topology signature, lock count, anchors and
point ranges before applying the profiles. Missing or damaged points leave
the original locks and directions available. Rebinding transfers profiles
with surviving locks.

## Twist and Braid

Select one lock and choose **Twist** to wind its strands around its editable
guide. Set 0.25 to 3 turns and choose the winding direction. For **Braid**,
choose two other free locks. Their anchors must be visible and within 2.5
coat lengths of one another. The first guide sets the path. The three bundles
alternate over and under. Adjust **Crossing spacing** as a fraction of coat
length and **Tightness** to change how far the bundles spread.

Each lock participates in at most one effect. **Apply** records one undo
step. **Cancel** discards the preview. Save and autosave use the applied
coat. Edit or remove an effect from any participating lock. Removing an
effect leaves the editable guides in place. Removing a participating lock
also removes the effect.

Viewport ribbons, off-surface picking and print tufts use the same sampled
paths, anchored at each strand root and scaled with its trim. Apply or cancel
before baking. Tuft spacing, diameter and voxel resolution can merge fine
crossings. Projects store applied effects separately in the optional `FST1`
section using the lock anchors. Readers without effect support can still
load the original guides. Rebinding remaps the anchors and retains an
effect when all its locks survive.

## Preview density

Each viewport pane uses the projected strand spacing and width near the front
of the coat to choose full, half, quarter, or eighth density. Each pane keeps
at least 256 strands when the coat has that many. Each tier draws a prefix of the same
seeded root order. A margin between entering and leaving a tier reduces
flicker during zoom. The renderer keeps one instance buffer per coat and
changes the draw count per pane. Camera motion leaves the root data, guide
directions, and instance buffer intact.

## Profiling

A Linux software Vulkan run (Mesa llvmpipe) used a 327,680-triangle sphere
with 20,000 strands and a 1152 × 720 viewport. At the same distant camera,
the frame average across 96 samples fell from 109.6 ms at full density to
89.3 ms with 2,500 strands. The groom took 194 ms to bind on the worker.
A comb update averaged 1.0 ms, a full groomed transform rebuild 2.5 ms,
and collecting the root bounds during that rebuild added 0.07 ms.

## Rebind after topology changes

Before replacing the coat's mesh, record one position and normal per root
and the world-space heading for each guide root. A paused coat keeps these
samples in the optional `FRB1` project section. Older readers can skip it.
A coat saved while already paused before this feature has no transfer samples.

**Rebind coat** projects roots along their saved normals on a worker. Candidate
faces must be nearby, face the same way, and belong to the coat's saved region.
The transfer keeps each matched strand's random key and rotates the guide
headings into the new surface planes. It reports how many roots transferred.
If none match, the existing coat stays paused. Undo restores the paused coat
in one step, and the groom and its topology can be restored separately.

## Print bake

On a single closed, outward-facing sculpt with a bound coat, open
**Materials > Fur > Print bake**. Set **Tuft diameter** in scene units and
**Resolution**, then click **Bake for print**. The bake unions the thickened
tufts with the full sculpt, including any faces hidden in the viewport.
Only roots on unhidden faces contribute tufts. The bake adds a solid
piece, hides the groomed source, and selects the result. Undo restores the
source. Export the visible bake with **File > Export** as STL or 3MF.

The worker uses the full groomed strand transforms. It takes one root per
spatial cell, up to 4,096 tufts, and follows each tuft's curved centerline
with tapering round cones. Roots extend into the sculpt and share its
sparse voxel field. A base diameter of at least four voxels keeps the
thickened tufts resolvable. Resolution ranges from 64 to 256 across the
longest side. The worker checks the output for a closed, connected surface
before it adds the piece. Check the exported scale and tuft thickness in
the slicer for the printer and material you use.

## Acceptance

- Two coats grown on the same mesh with the same seed have the same roots.
- Fur stays on its selected region, follows sculpt edits, and respects hidden
  faces.
- Growing and removing a coat are undoable and the outliner keeps its
  original piece count.
- Saving and reopening preserves root placement after the mesh has been
  sculpted and packed into chunks again.
- A topology change pauses the old coat. Undo restores it with the surface.
- Remesh, save, and reopen a piece with a groomed coat. Rebind it and check
  that the groom returns. Undo and Redo switch between paused and rebound.
- Comb changes local guide headings and leaves the roots and sculpt geometry
  attached to the same surface. Undo, Redo, and reopening preserve the groom.
- Zooming away reduces the number of drawn strands. Zooming back restores the
  same coat, and split panes choose density independently.
- Baking a groomed coat adds one closed piece with solid tufts. It exports
  as a closed STL, and Undo restores the editable groom and its visibility.
