# RFC 0089 — Custom menus and layout profiles on Stable

Status — implemented for the next Stable release. [Issue #726](https://github.com/crisprintsstuff/OxyBrush/issues/726)

## Workflow

- Open **Custom > Edit custom menus…** to name menus, nest submenus and find commands by their original menu paths. Use the handles to move entries between menus or use the arrows to reorder a list.
- Expand **Menu contents** and use **Set shortcut…** to open that menu at the pointer with an available key. Existing command and brush bindings take precedence. The **Shortcuts** window shows assigned menu keys.
- In the editor's **Toolbar** section, use **Find commands to pin** to add frequently used actions to the row below project tabs. Reorder pins by dragging or with the arrows. Drag a command between a menu and the toolbar to move it.
- Use **Custom > Export layout…** to save an `.oxlayout` profile and **Custom > Import layout…** to switch profiles. The profile includes the desktop preset, shelf and inspector placement, quick bar, sidebar menu docks, narrow shelf, inspector width, menus, menu keys and ordered pins.

## Design and compatibility

The Custom menu uses the built-in command model for checked and enabled state and dispatch on every platform, including the native macOS menu bar. Saved command IDs follow the Beta identifiers. An unavailable command appears disabled and retains its identifier.

Stable shares a desktop arrangement across tabs. Beta workspace layouts version 2 contribute menus and menu keys, and version 3 also contributes toolbar pins. Stable applies Beta menus and pins to its active desktop arrangement. Stable desktop profiles have their own versioned header. The importer validates all records before applying a profile. The app remembers its active setup in its settings independently of the project.


## Independent brush sliders and named profiles

Drag the **Size**, **Strength** or **Focal shift** label to a window edge.
Drop on another docked label to insert before it. Right-click a label to
choose an edge or return it to the quick bar. Moving a slider leaves the
track, numeric field and Shift smoothing behavior intact.

**Custom > Workspace profiles…** starts on **Workspace layout**, the
existing desktop arrangement. Save a copy under a name to work on a
different arrangement. Switching preserves edits to the previous profile.
Rename and delete apply to the active named profile. Deletion returns to
the original workspace layout. These profiles are shared by project tabs.

Export and import transfer only the current arrangement. Profile names and
the active choice stay in preferences. Desktop layout 2 adds an ordered list
of detached sliders. Grouped layouts still export as desktop layout 1.
Beta workspace layout 4 also supplies the three slider placements. Beta
panels without a Stable equivalent leave the desktop arrangement intact.
