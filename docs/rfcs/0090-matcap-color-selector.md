# RFC 0090 — Matcap color selector

**Status** · Ported from Beta for the next desktop Stable release

Open **Materials > Matcaps > Matcap color…**. Use the hue wheel and the
saturation and value square, type a hex color, or select a swatch. Use
**Brightness** to adjust the Matcap intensity from 25% to 200%. The viewport
updates while editing. **Apply** commits one undoable change, **Cancel**
returns to the saved appearance, and **Reset** previews white at 100%.

The existing **For** control selects the scene Matcap or an individual piece.
A piece showing its own Matcap starts with neutral color. A piece inheriting
the scene Matcap follows the scene color until it has its own adjustment.
**Use the scene's material** clears both piece overrides.

The viewport adjusts the sampled Matcap in linear color before lighting
adds specular highlights. The tint uses the sample's luminance for
shading and fades out near baked highlights. Brightening eases the upper
range to avoid flattening bright detail. Neutral settings reproduce the
existing sample. Plain lit surfaces and glass keep their own shading.

Projects save the scene and piece adjustments in the optional `MCOL`
section. Existing material keys and viewport appearance records remain
readable. Projects without the section load with neutral color and the
existing material assignments. Older OxyBrush versions skip the adjustment
and discard it on save.

`MCOL` v1 follows the piece records. It stores a u32 version, the scene
color, then a u32 count and ordered pairs of u32 piece index and color.
Each color holds three sRGB bytes followed by a u16 brightness percentage.
Omit the section when the scene is neutral and no piece has an override.
A neutral piece override stays explicit so a scene tint does not affect it.
