# RFC 0066 · Saved cameras and Presentation

**Status** · Stable implements saved cameras, camera framing, and viewport PNG export. Beta also has path-traced Presentation.

## Saved cameras

Open **View > Saved cameras…** and choose **Add camera from view**. Name or duplicate the shot, adjust the camera and output dimensions, then choose **Camera view** to see the frame. Escape returns to the sculpt view. Camera edits support scene Undo and Redo without moving the sculpt viewport.

### Move camera

Camera view starts locked. Turn on **Move camera** to orbit with a left drag or use the current navigation bindings, wheel and view strip. Pan uses the height of the output frame so a drag follows the image even when there are bars above and below it. Perspective zoom changes distance while keeping the lens fixed. Orthographic zoom scales frame height with distance.

Each drag makes one camera edit, including middle and right button drags. Leaving Camera view or selecting a different shot locks navigation again. The toggle belongs to the open document and is never saved. Numeric edits and **Frame piece** remain available while navigation is locked.

Each shot is stored in the optional `CAMR` project section. Stable reads and writes the same shot data as Beta, including focus and exposure settings and the optional `PLIT` lighting preference used by the path tracer.

## Viewport PNG export

**Export viewport PNG…** renders the selected shot at its stored dimensions using the same materials and lighting as the viewport. Export works from a single viewport. It leaves sculpting guides, the floor grid, and reference images out of the frame. GPU and readback limits are checked before rendering, with a ceiling of 16 megapixels.

The Linux graphics regression renders portrait and landscape images from a saved shot and checks that the image follows the shot target.

[Full Presentation RFC in OxyBrush Beta](https://github.com/crisprintsstuff/OxyBrush-Beta/blob/main/docs/rfcs/0066-path-traced-presentation.md)
