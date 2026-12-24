# RFC 0091 — Atelier workspace theme

Stable users can choose the desktop workspace bar from OxyBrush Beta in the
same gallery as the existing themes. Graphite remains the default. The base
theme determines the workspace UI. Mixing colors, controls or shadows never
changes how the window is organized.

Atelier combines history, mirror controls, project tabs, workflow tabs and
command search. A second row exposes commands for the selected workflow.
Use a compact picker on smaller windows. Keep the existing document strip,
shortcuts, named profiles, slider docks and custom toolbars. A workspace
switch changes the visible controls without starting a modeling session,
changing brushes, closing a project or committing an edit.

Keep the last workspace and shelf visibility in local preferences. They
are independent of the layout files shared with Beta and the scene in an
.oxb project. Switching away returns to the classic toolbar and inspector.
Use Stable's own tools in each workspace. This port introduces neither
Beta-only editing tools nor a second panel and profile storage format.
