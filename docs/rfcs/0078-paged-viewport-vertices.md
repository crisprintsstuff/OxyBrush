# RFC 0078 · Paged viewport vertices

Before paging, a single piece needed one GPU vertex buffer, even though its
triangle indices and face colors were already split into draw partitions.
A sculpt could therefore hit the adapter's maximum buffer size while the
system still has memory available.

Keep the shared vertex buffer when it fits. Above that limit, give each
draw partition a vertex page containing the vertices its triangles use.
Keep source face order so hidden faces, wire edges and face-group
colors all agree. A triangle can use vertices from anywhere in the
editable mesh. Page boundaries can duplicate those vertices, including
split normals at hard edges. Submit uploads as pages are built so native
staging allocations can be released before the whole piece is drawn.

The editable mesh and undo history keep their existing vertex IDs. Each
page retains its sorted source vertex IDs to upload the parts that dirty
chunks affect. Editable duplicates share geometry until the first edit.
When paged, an edit copies only the affected shared vertex pages.

For ordinary meshes, write packed vertices directly into mapped staging
memory where available. Reuse a single color for uniform face groups.
Keep the per-face lookup for mixed groups and the vertex fallback on
devices without primitive indexing.

## Verification

Test the same mesh through both paths by requesting a small buffer limit
from a software Vulkan device. Compare rendered pixels before and after
an edit that touches vertices shared across pages, then compare again
after Undo. On target hardware, record the largest single piece that can
open, orbit, take a stroke, and undo. Record peak RAM, GPU memory, and
first-stroke latency against the same scene and hardware on the previous
stable build. Check duplicate and first-edit times on the 25-million-quad sphere.

## Viewport residency

For desktop pieces whose buffers would exceed the 512 MiB per-piece cache target,
select pages using conservative bounds from the mesh chunks and the union
of the live view frustums. Upload newly visible pages before drawing.
Retain recently visible pages while they fit and evict the oldest off-screen
pages first. Visible geometry can exceed the cache target. Dropping a page
releases its vertex, triangle, and per-face color buffers when their last
GPU user is done. Rebuild it from the current mesh on return.

Synchronize page selection with geometry edits and Undo. A saved camera
export includes its camera in the selection. Shadow maps and transformed
instances use the full geometry because the live camera bounds alone cannot
select all their contributors. Benchmark orbiting, revisiting an evicted
area, and editing a duplicate on the same dense scene.

Use smaller resident pages so a page with at most 65,536 drawing vertices
can draw with 16-bit indices. Pages with more vertices use 32-bit indices.
Keep primitive order and apply the same bounds rules to both formats. For
whole chunks without hidden faces or split normals, remap their contiguous
owned vertex IDs directly and sort only the vertices shared across page
boundaries. Submit about 32 MiB of uploads at a time and wait for the
previous batch before packing another. This bounds staging memory without
waiting on every page when a zoom or orbit needs dozens of uploads.

## Progressive navigation

Enable this optional mode in Preferences > General. It applies to the active
piece when desktop paging is needed and a lower subdivision level fits
within 350,000 triangles and 350,000 vertices. A worker maps the inherited
vertices. Sample current positions, paint and mask from the live mesh, then
build the display mesh on a worker. Share immutable triangle lists with the
subdivision stack. Mirroring detaches the changed lists. Discard results
from a previous document, piece, topology, edit or face revision.

While the camera moves, keep the whole preview visible and pause detail
uploads. After 120 ms without movement, request up to eight new pages per
frame for the current camera. Switch back when every visible page is ready.
A change of direction during reload restarts the delay. Editing or capture
requires full detail immediately. Split views, comparisons, shadow casters,
hidden faces, wireframe and special shading keep the detailed path.

With `--profile-navigation`, keep the latest completed capture for each
setting on the current mesh revision. Track CPU time until presentation,
including upload waits and peak resident page count. Exclude idle redraws
and stop scheduling frames once detail returns and timing is complete.

## Follow-up work

CPU mesh storage and streaming project files remain follow-up work. Total
memory and CPU mesh limits still determine how large a sculpt can get.
