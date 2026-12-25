# Testing guide

Thanks for helping test OxyBrush! Reports from different systems and workflows help us find regressions. Twenty minutes of trying it
and one honest report is a real contribution.

## 1. Install

Download from the [latest release](https://github.com/crisprintsstuff/OxyBrush/releases/latest).

**macOS 11 or newer (Apple Silicon or Intel)**
- Open `OxyBrush-…-macos-universal.dmg` and drag **OxyBrush** onto **Applications**.
- The app isn't notarized by Apple yet, so the first launch is blocked. Open it once, then go to **System Settings > Privacy & Security**, scroll down and click **Open Anyway**. On macOS 14 or older you can instead right-click the app in Applications and choose **Open**.
- On macOS, use **Cmd** wherever this guide says Ctrl, and **Option** for Alt.

**Windows 10/11 (64-bit)**
- Run `OxyBrush-…-windows-x86_64-setup.exe`. It installs for your user only and doesn't need admin rights.
- Windows will warn that the installer is from an unknown publisher, because it isn't code-signed yet. Click **More info**, then **Run anyway**.
- Prefer no installer? Unzip `…-windows-x86_64-portable.zip` and run `oxybrush.exe`.

**Linux**
- Flatpak (recommended):
  ```bash
  flatpak install --user OxyBrush-6.0.0-linux-x86_64.flatpak
  flatpak run io.github.crisprintsstuff.OxyBrush
  ```
  The first install downloads the freedesktop runtime from Flathub, so you need the Flathub remote (`flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo`).
- Or unpack `…-linux-x86_64.tar.gz` and run `./oxybrush`. Needs a Vulkan or OpenGL driver and glibc 2.35 or newer.

Optional: check your download against `SHA256SUMS.txt` (`sha256sum -c SHA256SUMS.txt` on Linux, `Get-FileHash` on Windows).

## 2. First ten minutes

1. **Welcome window.** Click **Sphere** (or **Start sculpting**). Pick a **Layout** there too; on a touchscreen or tablet, try **Touch friendly**. The window only appears on the first start; reopen it from **Help > Welcome screen**, and switch layouts any time in **Settings > Layout**. Try **Settings > Arrange panels** (e.g. brushes at the bottom) and drag a brush in the shelf to a new position. Tell us if anything in it is confusing. To hear about public test builds, choose **Beta** under **Preferences > Updates > Release channel** and enable **Tell me about new versions**. You can also use **Check now** there.
2. **Look around.** Drag on empty space to orbit (hold **Shift** for 45° steps), scroll to zoom, right-drag to pan. Press **F** to frame the model, **F1** for all shortcuts. **Settings > Keymap** rebinds any key or the mouse (the **MMB orbit** preset, and **Ctrl carves, Alt masks**). Try **View > Focal length** (or the lens button beside the viewport): the model should stay about the same size while the perspective changes, and orthographic view (O) should ignore it. Try **Flat shading** in **View > Shading…** and **View > Align cursor to surface** (the brush ring then lies on the clay; until you turn that on, and whenever the pointer is off the model, the ring stays flat to the screen). Load a matcap image of your own from the material picker (top left). **View > Background** (also under Settings) switches the viewport between the soft gradient and one flat color; Colors… sets those colors, and Reset to default puts the original gradient back. If you prefer starting strokes beside the model, turn on **Settings > Strokes can start on empty space** and orbit with the middle mouse button.
3. **Sculpt.** Drag on the sphere. Try brushes **1–9** and **0** (see the left shelf). Hold **Shift** to smooth, **Ctrl** to mask, **Alt** to invert (or switch **Raise / Carve** in the size/strength bar). Resize the brush with **[** and **]**. Click the brush, alpha or material preview at the top left to pick from thumbnails, and try the axis gizmo (top right of the viewport) and the drag buttons in the strip beside it. The ball-shaped button in that strip switches **shading** (ambient occlusion and cavity) on and off; tell us if it looks wrong or slows your computer down.
4. **Undo** with **Ctrl+Z**, redo with **Ctrl+Shift+Z**. Press **Ctrl+K** and type a few letters of a command (try "top view" or "remesh"), or press **Space** and type part of a brush name; Enter runs it. **F2** opens the built-in guide; search it for anything you got stuck on and tell us what was missing. Right-click the model (or hold **Q**) for a quick size/strength menu at the cursor. With **Grab** (key 0), hold **Alt** to pull the surface along its normal, and try **Grab through** in the brush settings.
5. **More resolution:** press **Ctrl+D** to add a subdivision level (a few times), sculpt some fine detail, then press **Shift+D** to go down a level and make a broad change; press **D** to go back up and check that the fine detail followed. **Remesh** in the right panel rebuilds even topology (it removes the levels).
6. **Color and posing:** pick the **Paint** brush (last in the shelf), choose a color and paint; try **Fill cavities** with a dark color. Switch the material to **Pearl** to see true colors. Then mask the lower half (Ctrl+drag on empty space), press **T** and drag the handles: only the unmasked half moves. Press **T** again for rotate and scale; **Esc** during a drag cancels it.
7. **Pieces:** in the right panel, **+ Add > Sphere** adds a piece. Sculpt one, Alt+click the other to switch, then **Merge** to fuse them.
8. **Save** with **Ctrl+S** (a `.oxb` project), and **Export** with **Ctrl+E** (glTF/GLB, OBJ, STL or PLY). Try a `.glb` in another 3D tool or game engine: each piece should arrive as its own object. In the **Pieces** menu, try **Make LOD chain** and **Split into loose parts** (on a model made of separate parts, e.g. an imported OBJ).
9. **Brush presets:** in the right panel, click **Presets…**, try a starter preset, then save your own brush and right-click it > **Copy brush code**. Paste that code into the **Paste a brush code** field on another computer (or after deleting the preset) to get the brush back.
10. **Alphas and selection:** pick an alpha (right panel > Alpha, e.g. Scales), set Stroke mode to **Stamp** and drag on the model. Try the **Stabilizer** slider for smooth lines. **Ctrl+drag** on empty space to mask a rectangle (press **L** for lasso), **Ctrl+Shift+drag** to show only part of the model.

## Find command

1. Open **Find command** in Atelier or press **Ctrl+K**. Type `view > camera > ortho`. Check the menu path and current shortcut, then press Enter to toggle the camera.
2. Search for `view camera`. Scroll through the results, use the arrow keys and click **Front view**. Check that the camera faces the front.
3. Rebind Orthographic and check that the result shows the new key. Press Escape to dismiss the search. Open the brush finder with Space and confirm it still shows compact brush and preset rows.

## Dense sculpt strokes

Run the CPU benchmark in a release build. Change `1m` to `10m` for the
larger sphere or `smoke` for a quick check.

```sh
cargo run --locked --release -p oxy-sculpt --example dense_stroke -- 1m draw
cargo run --locked --release -p oxy-sculpt --example dense_stroke -- 1m smooth
```

The benchmark replays the same pressure ramp as Beta’s stroke timing tool.
It skips five warmup samples and reports the median and 95th percentile
for 48 calls to the brush engine, including normal and bounds updates.
Picking, undo capture, GPU uploads and drawing are outside the measurement.
A sample may apply more than one dab.

Use the same machine, toolchain and Rayon thread count for both builds.
Alternate the order across several runs. Compare dab counts and the digest
of the final positions, normals, chunk bounds and per-sample dirty chunk lists.
The digest is only a comparison aid within the same build environment.

## Fur gradients

1. Grow fur and open **Materials > Fur > Coat color**. Enable **Custom color** and **Separate tip color**. Set contrasting root and tip colors.
2. Move **Gradient center** toward the tip to extend the root color. Reduce **Gradient spread** for a sharper transition. Check that each continuous drag takes one Undo and Redo restores the result.
3. Save and reopen the project. Verify both colors, slider values and grooming. Older two-color coats start at 50% center and 100% spread.

## Dense mesh capacity

Start with a small offscreen run on the same adapter and driver used for sculpting.

```sh
cargo run --locked --release -p oxy-render --example mesh_capacity -- smoke
cargo run --locked --release -p oxy-render --example mesh_capacity -- capacity-smoke
```

- `smoke`, `1m`, `10m`, `25m-quads` and a path to an `.oxb` load a piece,
  duplicate it and draw on the copy. Use a project with an editable, visible
  surface on the active piece. The probe never saves changes.
- `capacity-smoke` and `capacity-20m` use a single sphere. They redraw, zoom,
  orbit, draw and undo using the desktop viewport's page selection.
- `human-l1` through `human-l8` exercise the same steps on the bundled male
  base with lower subdivision levels retained. Add `-preview` at level 4
  or above to measure the progressive return from a level 3 preview.

Compare the active mesh buffer breakdown, resident and peak process memory,
unique viewport buffers and page counts at the same stages. Shared topology
is counted once in the initial mesh breakdown. GPU allocator statistics
depend on the backend. Windows also reports system commit and its limit.
Keep the last stage name if a run fails.

**Large presets can exhaust RAM or GPU memory.** Only increase the size
with enough headroom. The `325m`, `650m`, `900m` and `1b` stress presets
specify approximate triangle counts. They are hardware probes, not supported
project sizes. The existing 4 GiB decoded limit per project section still
applies to saved projects.

## Duplicating sculpt layers

1. Enable **Living strokes** and **Save strokes with the project**. Sculpt in a new layer, name it, set its strength to 60% and hide it.
2. Choose **Pieces > Duplicate**. Undo, pause for a frame, then redo. Show the copied layer and set it to 35%. Confirm the original remains hidden at 60%.
3. Save and reopen the `.oxb` with Living strokes enabled. Check both layer names, strengths and eye toggles. Change the original and verify the copy stays put.
4. Repeat on a piece with subdivision levels.

## Wireframe controls

1. Right-click the wireframe icon. Enable the overlay, enter **35%** and choose **Electric Cyan**. The popup stays open and outlines the selected swatch.
2. Click outside the popup, then open **Wireframe settings** from Find command. Check the same color and opacity. Reset the color and toggle the overlay with **Shift+W**.
3. Enable wireframe on an active piece above 10 million triangles. Check the limit message, then select a smaller piece and check that the message clears.

## Preview tint

1. Choose a scene Matcap and a different Matcap for one piece. Open a new primitive from **Pieces > Add**. Toggle **Preview tint** off. Check the scene shading and wireframe, then cancel.
2. Select **Insert Primitive**. Check that **Preview tint** is off in the brush settings. Drag on the piece and check its own material, color and wireframe.
3. Draw a Tube and switch between adding to the piece and making a new piece. Check that the preview follows the destination material.
4. Quit and reopen the app. Start OxySpheres with the tint still off. Keep the spheres as a piece, give it a different material, and edit it again. Check the piece material, then turn tint on and confirm the blue shading returns in all four tools.

## Freehand and Space strokes

1. Enable Living strokes. Select Draw with no alpha and 0.15 spacing on a dense mesh.
2. Choose **Stroke > Mode > Freehand**. Make a slow pass and a fast flick while varying pressure. Freehand can widen the spacing under load and should stop at pen-up.
3. Switch to **Space**. Repeat the flick. The brush should fill the path, even if it needs more frames after release. Move the pen away while hovering and check that the stroke stays on the original path.
4. Undo once and redo once. Replay the recorded recipe on the original surface. Compare the geometry, especially near the ends of the stroke. Save a Space preset and load it again.
5. Save an `.oxb` immediately after a Space stroke and reopen it with Living strokes enabled. Check the full stroke and its editable recipe.

The following optional desktop editor test uses synthetic pressure on 1M and 10M triangle spheres. Run it separately on a machine with memory for multiple mesh copies.

```sh
cargo test --locked -p oxy-app --bin oxybrush freehand_and_space_dense_mesh -- --ignored --nocapture
```

## Line Split smoke test

On a low-poly piece, use the Selection tile to pick Rectangle, Lasso, Circle, Ellipse, or Curve with Line Split active. Draw across a few faces. Turn on Wireframe and turn off face group colors with **G** to check that new edges follow the drawn outline. Try a small closed outline inside one large face, then Undo to restore the original edges.

## 6.0.0 Atelier smoke test

Start with a copy of a 5.6.1 project. Check that **About OxyBrush** shows 6.0.0. Save to a new file and keep the original for comparison.

1. Choose **Preferences > Appearance > Themes > Atelier**. Drag Strength to a different edge from Size. Save a workspace profile, restart, switch profiles and check both slider positions. Switch back to your previous theme.
2. Change the split view, camera, lights and Matcap color. Save explicitly and reopen. Check both views and measure the same two vertices in each pane.
3. Duplicate a layered sculpt. Change a layer on the copy and check that the original stays unchanged. Try **Freehand** and **Space** with a fast pressure stroke. Undo and redo each stroke.
4. Capture a flat plane with **Stroke > Bake VDM > Capture flat base**. Sculpt, bake an EXR and load it as a stamp. Export a brush preset, move the EXR away and import the preset. Check that you can still stamp the detail.
5. Edit points on a fur lock and try Twist or Braid. Compare the strand paths with the print bake. Fit text to a curved surface, apply, undo and redo. Reopen the project and check the groom and applied lettering.
6. Set a saved camera to 320 × 240 and choose a per-piece render material. Compare the finished CPU preview and a 32-sample PNG. Reopen the project and repeat the render. Check the same framing, lighting and surface colors.
7. Check the downloads for the correct version, including the browser package and Blender extension. Verify checksums after publication.

## 5.6.1 smoke test

- Leave an empty window and then a populated project untouched for 30 seconds each. Watch GPU activity settle. Move the pointer, run a subdivision and check that the result appears without extra input. Confirm an edited project autosaves.
- With a single window listening, send a model from Blender. Turn off **Preferences > General > Listen for Blender sends**, restart, and check that the option stays off. Open a link file manually, then re-enable listening and try sending again.

## 5.6.0 smoke test

1. Open **Custom > Edit custom menus…**. Add a nested menu, assign a key, and pin an action to the toolbar. Export the layout, edit it, then reimport the file and check that the menu, key, and pin order come back. Try a Beta v3 export to bring over its menus, keys, and pins.
2. In **Mesh > Live Boolean…**, select cutters, change the order, and brush on one cutter. Save the editable result, reopen the project, then bake a copy. Confirm that the setup is still available to edit.
3. Turn on per-piece symmetry for one piece. Change its mirror and radial settings, switch to a second piece, and verify each keeps its own settings after saving and reopening.
4. Try a color image stamp on a mesh with vertex color and repeat with a pressure-sensitive pen. Check the preview size during the stroke and the result when lifting the pen.

## 5.5.0 smoke test

1. **Brush presets.** With **Settings per brush** on, start a fresh session and load a Draw preset saved with Constant falloff and a Square alpha. Select Grab for the first time, then switch back to Draw. Grab should start with its own defaults, and Draw should retain the preset.
2. **Retopology.** Orbit a cage partly covered by another visible piece. Pick an exposed edge or face fragment and verify the covered part cannot be picked.
3. **Shading.** Open **View > Shading…**, drag the panel away from its starting position, and toggle **Backface culling** on a one-sided plane.
4. **Decimate.** Preview a reduction on an imported mesh with UVs and subdivision levels. Compare **Original** and **Reduced**, cancel once, then preview again and apply. Undo should restore the original UVs and levels.
5. **Mesh memory.** Duplicate a subdivided piece and sculpt or paint only one copy. Verify the copies remain independently editable. Save and reopen the project to check both results.

## 5.0.1 smoke test

1. Choose Plane Clip, Line Split, or Cut Away. Enable **Limit to Segment** in the cutter shape picker. Draw a short Line or a bent Curve and check the geometry outside the end guides. Hold Alt to switch sides.
2. Open **Tools > Surface Noise…** and load a small alpha image. Adjust the projection plane, scale, offsets, and rotation. Enable **Invert**, then check Apply and Undo.

## 5.0.0 smoke test

1. **Smooth.** Type 4.00 into the Smooth strength field, compare Standard and Surface on a bumpy sphere, then hold Shift with another brush to use the saved settings.
2. **Retopology.** Mirror a Contour or Strokes patch across X. Extend the cage with Draw strip from an open border, adjust Width and Segments, then Apply. Use Edge slide and check Undo and Redo.
3. **Fur.** Grow a coat and try Grab, Smooth, Pinch, Scissors, Razor, and Extend under Materials > Fur. Tighten spacing, regenerate, save, and reopen. Check that local lengths survive rebind and print bake.
4. **Saved cameras.** Create a shot from View > Saved cameras, set a portrait output size and enter Camera view. Drag and scroll with **Move camera** off and verify the shot stays still. Turn it on and try the following checks.
   - Orbit with a left drag. Pan and zoom with your navigation bindings and the view strip. Try Shift+MMB and Ctrl+MMB in the middle-button preset. Undo and redo a long drag in one step.
   - Zoom an orthographic shot and check the frame height changes. Return to perspective and check the focal length. Export a PNG, save and reopen the project, then compare framing and pixel dimensions.
   - Switch shots or press Escape and return to Camera view. Check the camera is locked again and the sculpt view has stayed in place. Switching to split view should exit Camera view.
   - Pick focus on the sculpt, enable depth of field, set an aperture and choose Viewport lights. Render a CPU preview at 320 × 480. Adjust exposure and save the finished preview PNG. Set 32 samples and render a PNG at the same size. Compare decoded pixels, then save and reopen the project and check the camera settings.
   - Switch the output to 1920 × 1080. Compare framing with the smaller preview and try GPU preview. Check orthographic framing with Studio lights. Start a full render, cancel it and verify no partial image is offered. Repeat with HDR and save the result from the original tab.
   - Select a UV-mapped piece and open **Materials > Render**. Load a base color PNG and a metallic-roughness JPEG. Set Metallic to 1 and try changing Roughness. Check that a material edit clears the preview. Render again, duplicate the piece, edit the copy, then undo and redo. Check the original keeps both maps.
   - Save, move the source images away and reopen. Compare a 32-sample CPU preview with a full PNG at the same small size. Try GPU preview with maps and check CPU fallback. On a piece with viewport glass, toggle **Use viewport glass** and compare transmission with the opaque render.
5. **Cloth Filter.** Change Gravity from zero to 0.07. The Gravity and resistance controls should stay in place as the first effect activates.

## 4.5.0 smoke test

1. **Backface culling.** Orbit a one-sided plane with **Backface culling** in **View > Shading…** off and on. Restart and check that the setting is remembered.
2. **Flip Normals.** Select a polygon in **Poly Edit > Faces**, flip it, and undo. Check that the selected face reverses and its UVs stay on the same corners.
3. **Fur.** Grow a coat, set a custom root color and separate tip color, then save and reopen. Verify that the colors and groom survive, and that changing the color is undoable.
4. **Cloth.** Drape a pinned sheet over a sphere and a ground plane. Switch between Gravity and another mode, apply the stack, and repeat one mode in the open window. Lower and raise the floor and compare **Preserve size** off and on. Test **Use base levels for colliders** with a subdivided piece.

## 4.3.0 smoke test

1. **Retopology.** Draw a **Strip**, adjust Width and Segments, and apply. Use **Strokes** to bridge two boundaries. Add a third boundary, then check Undo and Redo.
2. **Cloth.** Pin a sheet and drape it over two visible pieces and a ground plane. Compare **Preserve size** off and on for a sheet and a closed shell. Select a cloth mesh above 24,000 triangles and check the warning.
3. **OxyCharacter.** In standalone [OxyCharacter 0.0.2-alpha](https://github.com/crisprintsstuff/OxyCharacter/releases/tag/v0.0.2-alpha), choose **File → Send to OxyBrush**. Sculpt the linked body or add pieces, then choose **File → Send back to OxyCharacter** in OxyBrush. Keep the sending document open to review the sculpt as a morph and new pieces as accessories. Use subdivision levels to preserve the body topology for morph transfer. Repeat after saving the OxyBrush project to another path.

## 4.2.4 smoke test

1. **Cloth.** Mask one edge of a single-level sheet and drape it over a separate piece with **Tools > Cloth Filter…**. Apply, undo, and pull a local fold with **Cloth Brush**.
2. **Scale Cover.** Place scattered plates, enable **Vary along axis**, and set different size and spacing values at the ends. Save and reopen the project to verify the gradient. Try size and spacing down to 0.05%.
3. **OxySpheres.** Build a branched quad base mesh with several fingers. Inspect the junctions in wireframe and subdivide once to check how the branch loops smooth.
4. **Sculpting and viewport.** Grow partial masks and visibility across disconnected islands. Undo and redo points while building a Retopology cage. Run a tiled Curve stroke and toggle **Anti-aliasing** in **View > Shading…**.

## 4.2.3 smoke test

1. **Windows installers.** Install the two editions to different folders. Check Start and Installed apps for separate entries. Run either installer again and check that it starts in the previous folder.
2. **OxyMorph.** Project between aligned pieces with different tessellation. Paint pins, change A’s subdivision level, and project again. Turn on the appearance blends, save and reopen the project, then check that the GLB animation follows the pins.
3. **Sculpting fixes.** Start a Lasso mask on the sculpt and in empty space. Alt+click overlapping pieces. Comb fur with mirror or radial symmetry, and try a small Scale Cover size and spacing.

## 4.2.2 smoke test

1. **Updater.** In **Preferences > Updates**, verify Stable is selected on a fresh install. Select Beta, use **Check now**, and confirm the result identifies the Beta channel. Restart and check the selection. Automatic checks are opt-in. For Flatpak, check updates through Flatpak.
2. **Kelvin Grab.** Compare the same pull with **Grab**, **Bi-Scale Grab**, and **Tri-Scale Grab** in the brush inspector. Check that deformation is progressively more localized. Save a preset and switch brushes to check the setting is remembered.
3. **OxyRemesh and Project Detail.** Remesh a painted, masked sculpt at a low face target. Check that the whole connected shape and its attributes come across. Try **Mesh > Transfer vertex color** with **Project onto…** and check that the destination mask protects the sculpt.
4. **Poly Edit.** Paint Groups across several connected polygons, extend the starting group with Alt, and Undo. Toggle **Smooth Preview** and orbit to check that occluded creases stay hidden. Try the Paint Groups selection shapes and the Line Split smoke test above.
5. **Fur.** Try the rebind, split-view preview density, and **Bake for print** steps in the fur smoke test below.

## 4.2.1 smoke test

1. **Fur.** On a single-level sculpt, grow a coat on the masked area or a face group. Comb it, Undo and Redo, then save and reopen to check that the groom returns.
2. **Materials and docking.** Switch between Clear Glass and Frosted Glass in one shelf picker. Open **Glass settings…**, adjust IOR, and apply the preview. Drag the Materials heading to a sidebar, move it to the other side, and undock it.
3. **Screenshot export.** Export a viewport PNG and a full-window WebP from **File > Export screenshot…**. Open both files and check which includes the interface.
4. **Selection and Line Split.** Pick shapes from the Selection tile. Verify that Ctrl and Ctrl+Shift leave the brushes in place on the side and bottom shelves. With Wireframe on and face group colors off, apply a shaped Line Split and check that the new group is visible.

## Text and SVG extrusion

1. In **Pieces > Add > Text…**, type **AOB**. Try Inter Regular and SemiBold, then **Open font…** with a local TTF or OTF. Check multiline alignment, letter spacing, **Fill** and **Outline**. The counters should stay open. Check that an empty string or missing glyph prevents Apply and preserves the last good preview.
2. Adjust size, depth, XYZ offset and rotation. Toggle **Preview tint**. Cancel and check the piece count and Undo history. Repeat and choose **Apply**. Check the preview matches the result and one Undo and Redo remove and restore the piece.
3. Use **Pieces > Add > SVG…** with a compound path containing a hole, transformed shapes and an open stroke. Adjust stroke width and closed-path alignment. Check front, back and wall face groups, then export STL and reopen it to check the openings.
4. Save an .oxb, move the test font and SVG out of reach and reopen. Check the applied pieces against their original shapes. Try both commands from Find command and confirm each tab retains its own draft.
5. Load malformed artwork or an SVG containing an external image. Check that the error leaves the last valid preview intact.

### Curves, placement and edge finishes

1. Type **A O B**, choose **Circle** and adjust the sweep. Switch to **Curve** and move both handles. Check that the counters remain open. Repeat on a wide SVG with a shallow curve.
2. Choose **Pick tangent** and click a sphere. Enable **Transform gizmo**, move the draft, turn it and scale one axis. Cancel a drag with Escape. Drag off a handle and confirm the camera moves without sculpting the sphere.
3. Try **Pick conformed** with a small draft. Orbit and check the fit. Increase the size until the projection misses, then reduce it. Check that Apply stays disabled until the latest preview succeeds.
4. In **Edges**, try unequal front and back radii with both profiles. Set one radius to zero and check for a sharp edge. Try a sum larger than the depth and check that the error preserves the previous mesh.
5. Apply a finished draft, Undo, Redo and reopen the saved .oxb. Compare placement, silhouette, openings and face groups against the preview.

## Portable VDM presets

1. Load a copy of a signed RGB EXR with **Stroke > Load VDM EXR…**. Set a distinctive size, strength, falloff and pressure curve. Stamp a dense mesh once, record the result and undo.
2. Open **Brush > Presets…**. Enter a name, use **Export current…**, then **Save current brush**. Right-click the saved preset and try **Export to a file…** too.
3. Remove the EXR copy. Start with an empty test library on another profile or machine. Use **Import file…** on the exported `.oxbrush`. Check Draw, VDM stamp, the map dimensions and all edited settings. Repeat the stamp at the same location, pressure and camera angle. Check sideways motion as well as height.
4. Duplicate and rename the imported brush. Remove the exported test file, restart, select the duplicate and stamp again. Switching to an ordinary preset should restore its own stroke mode and one-line sharing.
5. Try importing a truncated copy. Expect an error without any change to the active brush or the library.

## VDM baking

1. Add a Plane with 64 segments. In **Stroke > Bake VDM**, capture its flat
   base. Raise one side, carve the other and pull detail sideways. Include a
   sharp peak and an off-center feature near the edge.
2. Save and reopen the project. Bake a 256 px EXR with **Fade edges** off.
   Verify that exporting leaves the sculpt and undo list unchanged. Check
   that switching pieces or remeshing prevents baking against a stale base.
3. Load that EXR and click once on the center of an identical flat plane,
   viewed from above with X to the right. Use the displayed radius in model
   units, strength 1, Constant falloff, full pressure, no mask and no
   symmetry. Compare direction, height, borders and overhangs. Undo and redo.
   Repeat with **Fade edges** enabled to check for a neutral rim.
4. Run `cargo test --locked -p oxy-app --bin oxybrush -- vdm_bake --nocapture`.
   For the 512-segment plane run
   `cargo test --locked -p oxy-app --bin oxybrush -- vdm_bake_dense_plane --ignored --nocapture`.

## Vector displacement stamps

1. On a dense sphere, turn on Living strokes and save stroke data with the project.
   In **Stroke > Load VDM EXR…**, choose an asymmetric signed RGB float EXR
   with a neutral border. Confirm Draw and VDM stamp are selected. Try a bad
   file and check that the last good map still works.
2. Click off center. Undo and drag right, then up from the same point.
   The hit stays fixed. Distance sizes the footprint and a quarter turn
   rotates both the image and lateral movement. Escape restores the surface.
3. Enable pressure for size and strength. Increase then release pressure.
   The committed stamp should equal the peak preview. Try mirroring across X,
   radial copies and a masked patch. Check a single Undo and Redo.
4. Save, move the EXR away and reopen the project. Edit the stroke strength,
   undo and redo. Check that the signed detail and orientation survive.
   For the automated million-triangle round trip run
   `cargo test --locked -p oxy-app --bin oxybrush -- vdm_dense_mesh --ignored --nocapture --test-threads=1`.

## Fur Twist and Braid

1. Grow a long coat on a closed sculpt. Create four small nearby locks. Curve a guide, choose **Twist**, change **Turns** and reverse the direction. Cancel and verify that the guide is unchanged. Repeat and apply.
2. Select a free lock and choose **Braid**. Pick the other two free locks. Adjust spacing and tightness. Check the crossings as you orbit. Apply, undo and redo. Edit and remove the braid from a partner lock, then undo removal.
3. Check both effects after saving and reopening the project. Remesh, save the paused coat and reopen it. **Rebind coat**, undo and redo. Check the positions of the surviving locks and their settings.
4. Trim an outer bend beyond the silhouette. Bake for print and compare the winding and crossings with the viewport. Use well separated roots and sufficient resolution to distinguish the thicker tufts.

## Curved fur guides

1. Grow a long coat, select a lock in **Materials > Fur > Locks** and choose **Edit points**. Orbit until you can see the handles separately. Drag an interior point. Confirm that only the lock bends, with roots attached and trimmed strands still shorter.
2. Cancel a drag with Esc. Insert and remove a point. Undo and redo each operation, then save and reopen the `.oxb`. Select the lock again and compare the guide and strands.
3. Zoom out in one pane of a split view. Check that the edited lock remains visible. Use a length tool on a bend outside the silhouette.
4. On a closed sculpt, use **Bake for print**. Compare the bend and tip of an isolated tuft with the guide. Expect thicker, less dense tufts. Undo the bake and check that the original guide is still editable.
5. Remesh the source, save and reopen the paused coat, then rebind. Check the shape of each surviving guide.

## Editable fur locks

1. Grow and comb a coat on a sphere. Mask a patch and hide some faces. Choose **Materials > Fur > Locks > New lock** and click across the boundary. Check that hidden faces, fully masked roots and the far side stay out of the lock.
2. Drag to lay the lock. Check the guide and neighboring strands. Press Esc during a drag to cancel it, then again to finish editing. Create a second lock over part of the first and check that each strand belongs to at most one lock.
3. Pick each lock from the list, change its direction and undo and redo. Remove one lock and check that its strands follow the underlying groom again. Undo the removal.
4. Save and reopen the `.oxb`. Check each lock's strand count and direction. Remesh, save while the coat is paused, reopen and choose **Rebind coat**. Check the surviving locks and undo and redo the rebind.

## Fur strand picking

1. Grow long fur on a sphere. Start **Comb** at a tip outside the silhouette and drag sideways. Undo and redo the stroke. Drag away from the coat to orbit.
2. Try **Grab**, **Smooth** and **Pinch** in **Sculpt fur** on the same tips. Drag Grab back to the starting point to restore the original shape. Check the host surface stays put.
3. On a fresh coat, try **Scissors**, **Razor** and **Extend** at overhanging tips before binding guides. Cancel a stroke with Escape. Check that neighboring strands outside the brush keep their lengths.

## Fur preview density smoke test

Grow a dense coat, comb a section, and zoom out and back in. Verify the same
groom returns at the original zoom and the count in **Materials > Fur** stays
steady. In split view, zoom one pane out while the other stays close.

Remesh the groomed piece and save and reopen it while the coat is paused.
Click **Rebind coat** and check the comb direction. Undo should pause the
coat again, and Redo should restore it.

On a closed sculpt, open **Print bake** and click **Bake for print**. Check
that the new piece has solid tufts and the source is hidden. Export STL and
confirm the result in a slicer, then Undo to restore the editable groom.

## 4.2.0 smoke test

1. **OxyMorph (Beta).** Fork B from a piece and open **Compare A / Mix / B**. Sculpt in each outer pane and paint **Keep A** and **Keep B** in the center. Move the mix slider and check that pinned areas stay with their variant. Save with the panel open and reopen to check that the session resumes.
2. **Viewport glass.** Apply Clear Glass to a closed piece in front of a reference image. Try a colored tint with **Absorption** and turn on **Exit refraction**. Try Frosted Glass, Undo, and save and reopen. In split view, orbit near the divider and check that the other pane stays unchanged. [Glass materials guide](guides/viewport-glass.md)
3. **Topology and selection.** Generate a quad base mesh from an armature with a tight three-way fork. Try an angled Plane Clip with a closed shape. In Poly Edit, check area selection from the front with **Front only** both on and off.

## 4.1.4 smoke test

1. **OxySpheres quad hands and feet.** Attach five digits to the wrist or ankle of an armature, with room between adjacent links. Choose **Quad base mesh**, make the mesh, and inspect the loops around the joint. Try the same with X mirroring.
2. **Import repair.** Import a mesh with duplicate faces and a separate piece with an open boundary. Open **Inspect import** from the status bar, frame the affected pieces, and run **Repair faces** on the first piece. Use **Close holes** on the second piece and check that Undo brings back its earlier report. Open sheets can have intentional boundaries.

## 4.1.3 smoke test

1. **OxySpheres.** Make a mirrored armature with two linked three-way junctions. Choose **Rotate** and drag on a limb. Its descendants and mirror should follow. Try the **Link** axis, undo the drag, then generate **Quad base mesh** and inspect the loops between junctions.
2. **Retopology Contour.** Drag two cuts across a closed limb and look for a quad strip. Choose **New strip** before cutting a second limb.
3. **Layers and subdivision.** Add sculpt and paint strokes at a fine level. Switch to a lower level and adjust the layer strength. Go back up and check that the detail follows. Save and reopen before checking the controls again.
4. **Alphas and Stamp.** Load a JPEG, TIFF, WebP, or PSD composite into Alpha and rotate its preview. Try a directional alpha and Roll with changing pressure. Drag a large Scene Project stamp over a busy scene to check preview responsiveness.
5. **Viewport and selection.** Sculpt and orbit in both panes of Split view. In Poly Edit, check Box, Lasso, and Ellipse outlines.

## OxySpheres regeneration and earlier regressions

1. **OxySpheres.** Make a mesh from a sphere with a thin branch. Edit the
   spheres and make the mesh again. The original generated piece should
   update. Sculpt on that piece, then make the mesh again. The sculpted
   piece should stay and a new piece should appear. Save, reopen, and check
   that a subsequent update still targets the latest generated piece.
2. **Poly Edit Knife.** Close a square cut entirely inside one face of a
   cube. Look for a new inner face surrounded by a polygon rim. Undo once
   to restore the original face and redo once to restore the cut.
3. **Lighter inactive pieces.** Enable it in Preferences > General. With
   two visible pieces at higher subdivision levels, sculpt on one. The
   other should draw at its lowest level during the stroke and return to
   its original display as soon as the stroke ends. Save and reopen to
   check that both pieces retained their levels.

## 3. What we most want to know

Each of these is something we couldn't check without you:

- **Does it start?** If it fails, which GPU and driver do you have? (Help > Copy system info.)
- **Pen tablets:** does pressure change brush strength (it's on by default), and does pressure → radius work when enabled? Tell us your tablet model, driver and OS (Windows Ink on or off, OpenTabletDriver, Wayland or X11).
- **Performance:** the status bar shows the triangle count and milliseconds per frame. At what triangle count does sculpting stop feeling smooth on your machine?
- **Crash recovery:** sculpt something, wait 2 minutes, then force-close OxyBrush (Task Manager / `kill`). Does it offer to recover your work on the next start?
- **Installers:** do the Start-menu entry, uninstaller and `.oxb` double-click work on Windows? Does the Flatpak show up in your app menu with its icon? On macOS, does the app start after "Open Anyway", and does it run natively (Activity Monitor > Kind: "Apple" on Apple Silicon)?
- **macOS hardware:** report the Mac model, macOS version, GPU, and tablet if you encounter startup or input problems.
- **New in 4.0.0-beta.18:** mask part of a model, then Ctrl+click it: does the mask blur, and does Ctrl+Alt+click sharpen it? With nothing masked, does a click still paint a dab? Drag a mask box or lasso and press Alt just before letting go: is everything outside it masked? Use **Visibility > Hide masked**: are the masked faces hidden, and does Undo bring them back? In an empty scene, add a primitive or start from Empty: do the brush size slider and `[` `]` work, and does the Floor grid toggle show a grid at the origin? Arrange > Sort brushes A–Z should list the brush selector alphabetically.
- **Poly Edit gizmo pivot and axes:** in Poly Edit, pick some faces, edges or points. Does the gizmo bar's **Pivot & axes** menu align to World, View or Normal? Alt+click a point, edge or face: does the pivot snap there? Alt+drag a handle: does only the gizmo move?
- **From 4.0.0-beta.17:** start with **Empty** from the welcome window, add a primitive, save, reopen, and check that the scene stays empty after removing its last piece. Import several mesh files at once (also try dropping a batch onto the window): do the pieces arrive together, with their relative sizes intact, and does one Undo remove the batch? Turn on **Group the masked area** with Edge loop at mask border, then isolate the new group; do hidden faces stay out? On macOS, select an export format from File > Export type; on other platforms, does the chosen type appear first in the dialog, and does a typed extension still win? Also check that resizing the window no longer warps the UI, that default movement brush strength is 0.5 and Front faces only starts off, that a plain click on empty space clears a Poly Edit pick but an orbit drag doesn't, that crease brushes don't leave a ridge on the mirror plane, Kelvin Grab keeps its elasticity, and hidden faces don't join visible islands in Group by islands.
- **From 4.0.0-beta.16:** turn on Living strokes (Preferences > General), make a few strokes including a curve, a stamp and a line, capture an alpha and use it, then save and reopen: are those strokes still editable, with the same alpha? In Strokes…, **Edit…** a stroke (or double-click it) and change its brush, Raise or Carve, size, strength, falloff, alpha or spacing: does that stroke change, do strokes made after it stay as they were, and does Esc put it back? In **View > Shading**, is **Hard edge angle** 40° on a new start, do the long edges of a six-sided cylinder shade flat, and does 180° (shown as Off) keep every edge smooth?
- **From 4.0.0-beta.15:** press T on a sphere: can you move, turn and scale with the one gizmo without switching modes, and does each drag undo in one step? Insert a box, open Poly Edit, pick its top face and Shift+drag the gizmo's up arrow: does it extrude, and can you keep extruding? Turn on **Soft selection** and drag a point of a denser plane: do its neighbours follow smoothly? Ctrl/Cmd+click a second piece in the Pieces list and drag the gizmo: do both move, and does one Undo put both back? In a tube's Profile editor, choose D-shape and double-click a top point: does it become a sharp corner?
- **From 4.0.0-beta.14:** open **Lights…** in **View > Shading…** and make light 3 an **Area** light with shadows and drag it above a model: are its shadows sharp where the model touches another piece and softer further away? Tick **Light the matcap**: does your matcap stay, with the lights' brightness and shadows on top? Insert a low-poly box (Insert Primitive): are its faces flat and even, not blotchy? Draw a tube, open **Profile** in the Tube window, pick **Star** and drag a point: does the tube follow live? Double-click a tube point: does it become a sharp corner? In Poly Edit press **2** and **3**: does the window show only edge or point actions, and do clicks pick that kind? Right-click a brush in the shelf, **Set hotkey…**, press a key: does it pick that brush? Press **Shift+Tab**: does only the settings panel hide?
- **From 4.0.0-beta.13:** insert two spheres with Insert Primitive and Mirror X, press T, put the gizmo on one (Alt+drag the pivot) and move it: does the other move mirrored? Give Draw a Gravity of 0.5 and stroke back and forth over a sphere: does it drape clearly? Try **Stroke > Stamp** with Draw at full strength: is it as strong as a short stroke, and does it grow while you drag? Pull a long horn with **Kelvin Grab**: is it smooth, with no slit along it? In **Poly Edit**, Ctrl/Cmd+click two faces and drag one; Shift+click an edge with Insert loop; try **Two loops**.
- **From 4.0.0-beta.12:** add a small piece (a cone) and a sphere, make the sphere active and in the right panel's **Instances** section copy the cone onto it: do the copies sit on the surface, follow it when you sculpt the sphere, and change when you use **Edit source** on the cone? Try **Make real**. Paint face groups with the **Paint Groups** brush (after Paint), with Mirror X on. Mask a face group (Ctrl+M) on a low-polygon cube, use **Mask > Edge loop at mask border**, then subdivide: does that edge stay crisp? Give Clay some **Gravity** and drape a fold. In Preferences, set **Units** to Imperial and run **Plugins > Measure**: does it show inches? In **Poly Edit**, extrude a face: are the edges behind it hidden?
- **From 4.0.0-beta.11:** start an orbit with the pointer on an ear or a finger: does the view turn around that spot, keeping it under the pointer, and does starting from empty space next to the model turn around the nearest part? (Preferences > **Orbit around** switches to the last stroke or the centre.) **With a pen on Windows:** does the brush circle follow the pen while it hovers above the tablet? Draw a tube (Tube brush) and try **Twist**, **Spin** and **Style: Braid** with Spread and Turn: are the strands clean, and does **Pieces > Edit tube…** bring the shape back after saving and reopening? Open a `.glb` or `.gltf` from another app, and an OBJ with UVs: export it again and check the texture still lines up in Blender. Try the **Sharp Crease** brush for a hard fold.
- **From 4.0.0-beta.10:** with two pieces, open the material picker, choose **For: *piece* only** and pick a different matcap: does only that piece change, and is it still there after saving and reopening? Turn on Living strokes, make a stroke on one side of a symmetric model with symmetry off, then **Mirror copy** it in **Strokes…** (right panel, Layers section): does the copy land in the mirror spot, and can you fade it on its own? Make a stroke with X symmetry on and **Split by side**: can you now delete just one side? Put some strokes in two groups and export to **GLB**, then import it into Blender: do the groups show up as shape keys you can dial? Remesh a posed character's feet: do the toes stay whole?
- **From 4.0.0-beta.9:** open a human base mesh (File > New) and press **Ctrl+D**: is the new level all quads (status bar), with the edge loops intact in the wireframe (Shift+W)? Untick **Smooth** under Topology > Subdivision levels and add a level on a cube: does it keep its exact shape? Import a model with many separate parts, run **Groups > Group by islands**, **Ctrl+M** one part and **Mask > Subdivide masked** (the step-by-step is in [Adding detail to one part of a model](guides/detail-on-one-part.md)): is only that part finer, with no cracks? Remesh a model with close fingers or toes: are they still apart, and does smoothing them stay clean? Try **+ Add > Disc** with an inner radius and a slice. With Living strokes on, group a few strokes, fade the group, save, close and reopen the project: are the strokes still editable?
- **From 4.0.0-beta.8:** turn on **Preferences > General > Living strokes: keep strokes editable** (or the button in **Strokes…** (right panel, Layers section)), make a few strokes, then fade one with the Strength slider, solo it and delete it: do the later strokes stay as they were? In **Tools > Poly Edit** on a low-polygon cube, try edge **Bevel** with 3 or 4 **Bevel rows**, **Bridge** two faces, **Crease** a few edges and **Smooth > Preview** 2: does the preview follow while you drag, and does **Smooth and sculpt** give the surface you saw? Start from **File > New > Human (female)** or **(male)** and from a **Quads** sphere (+ Add > Sphere). Remesh a piece whose parts overlap, and one with holes: is the result solid, with no inner walls? Try **Topology > Rebuild > Shell** on an open sheet.
- **From 4.0.0-beta.7:** add a low-polygon cube (**+ Add > Cube**, Divisions 1) and open **Tools > Poly Edit**: drag a face to extrude it, click an edge to insert a loop, drag a point onto another to weld them. Does what lights up match what changes, and does each drag undo in one step? Turn on **Brush settings > Size > On the model**, then zoom in and out: does the brush keep its size on the model? Import an OBJ or PLY with vertex colors from another app: do the colors come in? In the transform gizmo, are the live Size and Centre fields right, and does typing an exact size work? Try **Ctrl+plus / Ctrl+minus** (view zoom) and **Ctrl+W** with and without a mask.
- **From 4.0.0-beta.6:** with two or more pieces, sculpt on one, then another, then press **Ctrl+Alt+Z** on the first: does only that piece's stroke come back off, and does **Ctrl+Alt+Shift+Z** put it back? Try **Preferences > General > Undo works on the active piece** so plain Ctrl+Z does it. Make a Freehand stroke, then **Edit > Last stroke > Edit as curve**: does the curve sit where you drew, can you reshape it and press Enter to apply? Also try **Use as Curve Move curve** and **Use as tube path**.
- **From 4.0.0-beta.5:** open **Tools > Deform…** and drag a few bars (Bend, Twist, Taper, Inflate, Polish) on your own model: does the preview feel smooth, and does letting go apply it as one Undo step? Mask part of the model first: does the masked part stay put? Try **Repeat on other pieces** with two or more pieces. In the **Mask** menu, try **Mask border** on an open mesh (or after hiding part of one) and **Mask group borders** on a model with face groups. Is the new interface font easier to read, and is the text too dim or about right on your screen?
- **From 4.0.0-beta.4:** in **View > Theme… > Colors**, try a **Custom button color** and **Brush icons > Match accent**: do the colors look right in every theme, and is button text still readable? sculpt one side of a model with X symmetry off, then try **Tools > Symmetrize > +X onto −X**: is the other side an exact copy, with no seam? Mask part of a piece and use **Mask > Split masked**: does the masked part become its own piece? Select two or more pieces, keep them visible and press **Join** in the Pieces panel: are they one piece now, looking exactly the same, and does one Undo bring them back? In the retopology tool, hold **Tab** and drag a border edge: does a new quad come out? Try the new bundled plugins in the **Plugins** menu (Group by Angle, Hide Faces by Angle, Color by Group, Fill Holes, Simplify Mesh).
- **From 4.0.0-beta.3:** open **View > Theme…**: can you find everything that used to be under Preferences > Appearance and View > Background? Try **Slider thickness > Thick**. **With a pen or tablet:** drag over empty space in the brush list or the right panel: does it scroll, while sliders still move as usual? Hold the pen still on a button for about a second: does its tooltip or menu appear? Try **Preferences > Keymap > Pen side buttons** and orbit or pan with the pen's side buttons. Please say which tablet and operating system you used.
- **From 4.0.0-beta.2:** in the retopology tool, Alt+click points to pin them, then Shift+drag to relax: do the pins stay put, and are they still pinned after saving and reopening? Drag on the axis gizmo at the top right: does it orbit, and does a click on an axis end still snap? With **Show at startup** on, double-click a `.oxb`: does it open without the Home window on top? On macOS, open OxyBrush once from Applications: do `.oxb` files then show the OxyBrush icon in Finder?
- **From 4.0.0-beta.1:** start a project with **File > New > Cube** and sculpt along its edges: is it smooth now? Capture an alpha at **2048** or **4096 px** (the size picker next to **Capture from view**): are the edges smooth, and how long does it take on your model? Save the project, reopen it: is the capture still there? Try **Export alpha…**, edit the PNG in a 2D app and load it back with **Load image…**.
- **From 3.0.8:** does an OBJ that failed with "material parse error" import now? Try **File > Close project** with and without unsaved changes. Import an STL or OBJ that used to come in huge: is it now a sensible size next to the sphere, and does one Undo give back the original size? Turn on **Mirror X** and Ctrl+drag a mask box over one side: is the other side masked too? Open a window such as **Preferences** or **Keymap**: is the title bar a sensible height now, at your interface scale? In **Preferences > Appearance > Studio**, do the solid slider handles, slightly squarer corners and lighter window shadow look right? Hover and drag a slider: the handle should turn to the accent color.
- **From 3.0.7:** on Linux with a tablet, does pen pressure change the stroke now (the log says "pen pressure is coming in" once it does)? On macOS, does double-clicking a `.oxb` file open it, and does dropping a file on the window open it? Does the window reopen where you left it? Try **Preferences > Appearance > Studio** and **Show brush names**, and an in-app plugin with a live preview (**Plugins > Group by Height**, **Group by Angle**, **Hide Faces by Angle** or **Color by Group**). **Fill Holes** and **Simplify Mesh** change triangles and can be stopped.
- **From 3.0.6:** turn on **Add detail as you sculpt** (Topology) and build a shape from a sphere: do the new triangles look even and stay under the brush, and how big can the mesh get before it lags? If you use a network drive, save a project there: does it save, or does a **Couldn't save** dialog tell you why (please send us the log either way)? Does the **Interface scale** slider behave? In the Retopology window, try **Subdivide and project** on a real sculpt.
- **From 3.0.5:** try **Tools > Retopology (draw quads)…** on a real sculpt (a head is ideal): does drawing quads feel right, and what do you miss?
- **Anything confusing:** if you had to guess how something works, that's a bug in the interface.

## 4. Reporting

For performance issues, reproduce the slowdown and choose **Help > Copy
performance report**. Wait for the copied message, paste into a text editor
and review before sharing. The command copies locally and omits project
paths, mesh names and geometry. It includes system and GPU details, mesh
counts, brush settings and the last tracked operation in the current tab.
Opening and duplication times exclude subsequent viewport uploads.

Viewport buffer totals cover cached mesh vertex, index, wire, face-color
and uniform buffers. Shared buffers count once. They exclude textures and
staging allocations. To check Duplicate, compare reports before and after
duplicating a dense piece, then sculpt or paint one copy. Expect a small
increase on duplication and a separate vertex buffer on the first edit.
Hide faces on one copy and check that the other stays intact.
Process memory is collected in the background and may be unavailable.

On a large piece, check **Viewport page cache** in the report. Zoom in,
pan to the other side and return. Check for holes, stale colors and missing
wire edges. Sculpt across a page boundary on a duplicate, undo, then
compare both pieces in split view. Export a saved camera facing away from
the active pane. Check its full frame and shadows from off-screen geometry.
Visible pages take priority over the 512 MiB target per piece. Shadows and
transformed instances can keep every page resident.

Run `cargo test -p oxy-render --lib -- --ignored --test-threads=1` with
a Vulkan adapter to compare full and paged rendering under small device
limits, including a stroke and Undo.

For navigation issues, run `oxybrush --profile-navigation`, orbit or zoom,
then copy the report. The 95th percentile covers CPU redraw through present
for up to 512 camera changes in the current view. This measures CPU time,
including any waits during redraw. Idle frames are excluded. A change of
mesh, tab, pane or viewport size starts a fresh sample. A GPU allocator
snapshot is included when the graphics backend exposes it.

### Progressive navigation

1. Launch with `--profile-navigation`. Open a dense subdivided piece in
   one shaded viewport. Check **Help > Copy performance report** for
   tracked pages. The piece needs a lower level with at most 350,000
   vertices and 350,000 triangles.
2. Start with **Preferences > General > Progressive preview for dense
   sculpts** off. Zoom in, orbit, then zoom out. Pause and copy the report.
   Turn the setting on, wait for the preview to build and repeat on the
   same mesh at the same window size. Compare first coarse frame, full
   detail after the last movement, page counts and upload waits. These
   are CPU measurements through presentation.
3. Change direction during a reload. Check that the whole surface stays
   visible and the latest view resolves. Start a stroke or capture a
   screenshot while moving. Check full detail, then undo and check the
   paint and mask. Switch tabs during a reload and check for stale geometry.
4. Check that split views, wireframe, shadows and hidden faces use full
   detail. Leave the app idle and confirm the redraws stop. Restart and
   verify the preference was saved.

- **Bugs:** in the app, **Help > Report a bug…** opens a GitHub issue form with your version, OS and GPU filled in. Please include steps to reproduce and attach the log file (**Help > Open log folder**; after a crash use `oxybrush.previous.log`).
- **Impressions:** **Help > Send feedback…** — what felt good, what was frustrating, what you missed.
- Don't attach files you don't have the right to share (and never ZBrush or other proprietary project files).

Log locations if the app won't start:

| Install | Log folder |
|---|---|
| Windows | `%LOCALAPPDATA%\OxyBrush\logs` |
| macOS | `~/Library/Application Support/oxybrush/logs` |
| Linux (tarball / source) | `~/.local/share/oxybrush/logs` |
| Linux (Flatpak) | `~/.var/app/io.github.crisprintsstuff.OxyBrush/data/oxybrush/logs` |

## 5. Known limitations

See the [changelog](../CHANGELOG.md) and [roadmap](ROADMAP.md). Highlights: macOS is untested on real Macs, tablet pressure is unverified, and retopology is new and tried only on simple shapes.

## Uninstalling

- **Windows:** Settings > Apps > OxyBrush > Uninstall (or delete the portable folder).
- **macOS:** drag OxyBrush from Applications to the Trash.
- **Flatpak:** `flatpak uninstall --user io.github.crisprintsstuff.OxyBrush`
- Autosaves and logs live in the folders above; delete them if you want a clean slate.
