# RFC 0066 · Saved cameras and Presentation

**Status** · Stable supports saved shots, viewport PNG export, progressive path-traced previews and full-resolution PNG and Radiance HDR rendering.

## Saved cameras

Open **View > Saved cameras…** and choose **Add camera from view**. Name or duplicate the shot, adjust the camera and output dimensions, then choose **Camera view** to see the frame. Escape returns to the sculpt view. Camera edits support scene Undo and Redo without moving the sculpt viewport.

### Move camera

Camera view starts locked. Turn on **Move camera** to orbit with a left drag or use the current navigation bindings, wheel and view strip. Pan uses the height of the output frame so a drag follows the image even when there are bars above and below it. Perspective zoom changes distance while keeping the lens fixed. Orthographic zoom scales frame height with distance.

Each drag makes one camera edit, including middle and right button drags. Leaving Camera view or selecting a different shot locks navigation again. The toggle belongs to the open document and is never saved. Numeric edits and **Frame piece** remain available while navigation is locked.

Each shot is stored in the optional `CAMR` project section. Stable reads and writes the same shot data as Beta, including focus and exposure settings and the optional `PLIT` lighting preference used by the path tracer.

## Render a saved shot

In Atelier, open **Presentation > Saved cameras…**. In any layout use **View > Saved cameras…**. Choose a shot, set its output width and height, then click **Render preview**. The preview fills the camera frame and progressively refines to 32 samples per pixel. **Save preview PNG…** becomes available when it finishes. **Clear preview** returns to the real-time camera image.

- **Pick focus** measures forward distance to a visible surface inside the frame. For perspective shots, turn on **Depth of field** and lower the f-number for stronger blur. Aperture uses the focal length and the shot’s millimeters per scene unit. Orthographic shots use frame height and ignore lens blur.
- **Render lights** selects a neutral studio environment or the project's viewport lights. Camera-relative lights follow the saved camera. Changing **Exposure** redisplays accumulated samples without tracing them again.
- The CPU and optional GPU preview use the same camera, visible triangles, vertex paint and lights. Unsupported GPU scenes, including glass, fall back to CPU. Hidden faces are omitted. The limit is one million input vertices and one million triangles, including surface instances. Fur is omitted. This port uses a neutral surface and recognizes per-piece viewport glass. Matcap shading belongs to the viewport export.
- The preview fits inside 512 × 512 pixels. Rays use the saved output aspect ratio even if the smaller preview dimensions round to whole pixels. At the same dimensions and sample count, a CPU preview and a PNG final use the same pixel samples and display transform. A larger output resolves more detail. More samples reduce noise.

### Final image

Set **Samples per pixel** (1–256, default 64), choose PNG or HDR and click **Render image**. The CPU renders the saved pixel dimensions up to 16,777,216 pixels in the background. PNG uses the preview’s tone mapping. Radiance HDR stores exposed linear RGB values, including highlights above white.

The renderer captures the shot and visible scene when rendering starts. Later changes do not alter that image. Return to its original tab to save it. **Cancel render** discards unfinished work. **Clear image** releases a completed result. Closing or replacing the document releases its renders. Save images separately before closing the project. The project retains the camera settings.

## Viewport PNG export

**Export viewport PNG…** renders the selected shot at its stored dimensions using the same materials and lighting as the viewport. Export works from a single viewport. It leaves sculpting guides, the floor grid, and reference images out of the frame. GPU and readback limits are checked before rendering, with a ceiling of 16 megapixels.

The Linux graphics regression renders portrait and landscape images from a saved shot and checks that the image follows the shot target.

[Full Presentation RFC in OxyBrush Beta](https://github.com/crisprintsstuff/OxyBrush-Beta/blob/main/docs/rfcs/0066-path-traced-presentation.md)
