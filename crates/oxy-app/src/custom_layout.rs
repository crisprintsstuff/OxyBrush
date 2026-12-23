//! Desktop layout profiles and the custom commands shared across project tabs.

use crate::custom_menus::{Entry, valid_command_id};
use crate::editor::Editor;
use crate::menu_dock::MenuDocks;
use crate::settings::{PanelSide, QuickBar, ShelfPosition, UiLayout};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::{self, Read};
use std::path::Path;

pub(crate) const EXTENSION: &str = "oxlayout";
pub(crate) const MAX_PINNED_COMMANDS: usize = 16;
const MAX_LAYOUT_BYTES: usize = 20 * 1024;
const DESKTOP_HEADER: &str = "# OxyBrush desktop layout 1";
const DESKTOP_SLIDERS: &str = "# OxyBrush desktop layout 2";
const BETA_SLIDERS: &str = "# OxyBrush workspace layout 4";
const BETA_MENUS: &str = "# OxyBrush workspace layout 2";
const BETA_TOOLBAR: &str = "# OxyBrush workspace layout 3";

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct CustomLayout {
    pub sliders: SliderDocks,
    menus: Vec<Entry>,
    toolbar: Vec<String>,
}

impl CustomLayout {
    pub(crate) fn custom_menus(&self) -> &[Entry] {
        &self.menus
    }

    pub(crate) fn custom_menus_mut(&mut self) -> &mut Vec<Entry> {
        &mut self.menus
    }

    pub(crate) fn toolbar(&self) -> &[String] {
        &self.toolbar
    }

    pub(crate) fn place_toolbar_command(&mut self, command: &str, index: usize) {
        if let Some(previous) = self.toolbar.iter().position(|id| id == command) {
            self.toolbar.remove(previous);
        } else if self.toolbar.len() >= MAX_PINNED_COMMANDS || !valid_command_id(command) {
            return;
        }
        self.toolbar.insert(index.min(self.toolbar.len()), command.into());
    }

    pub(crate) fn remove_toolbar_command(&mut self, command: &str) {
        self.toolbar.retain(|id| id != command);
    }

    pub(crate) fn menu_text(&self) -> String {
        serde_json::to_string(&self.menus).expect("serializable custom menus")
    }

    pub(crate) fn toolbar_text(&self) -> String {
        serde_json::to_string(&self.toolbar).expect("serializable toolbar pins")
    }

    pub(crate) fn read_menus(&mut self, text: &str) -> Result<(), &'static str> {
        self.menus = Entry::parse(text)?;
        Ok(())
    }

    pub(crate) fn read_toolbar(&mut self, text: &str) -> Result<(), &'static str> {
        if text.len() > 2 * 1024 {
            return Err("Custom toolbar is too large");
        }
        let ids: Vec<String> = serde_json::from_str(text).map_err(|_| "Invalid custom toolbar")?;
        let mut seen = HashSet::new();
        if ids.len() > MAX_PINNED_COMMANDS || ids.iter().any(|id| !valid_command_id(id) || !seen.insert(id)) {
            return Err("Invalid or duplicate toolbar command");
        }
        self.toolbar = ids;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Control {
    Size,
    Strength,
    FocalShift,
}

impl Control {
    pub const ALL: [Self; 3] = [Self::Size, Self::Strength, Self::FocalShift];
    fn beta_label(self) -> &'static str {
        match self {
            Self::Size => "Brush size",
            Self::Strength => "Brush strength",
            Self::FocalShift => "Focal shift",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Dock {
    Left,
    Right,
    Top,
    Bottom,
}

impl From<PanelSide> for Dock {
    fn from(side: PanelSide) -> Self {
        match side {
            PanelSide::Left => Self::Left,
            PanelSide::Right => Self::Right,
        }
    }
}

/// Only detached controls have entries. Order within a dock is drawing order.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<(Control,Dock)>")]
pub(crate) struct SliderDocks(Vec<(Control, Dock)>);

impl TryFrom<Vec<(Control, Dock)>> for SliderDocks {
    type Error = &'static str;
    fn try_from(items: Vec<(Control, Dock)>) -> Result<Self, Self::Error> {
        let mut docks = Self::default();
        for (control, dock) in items {
            if docks.dock(control).is_some() {
                return Err("Duplicate brush slider");
            }
            docks.0.push((control, dock));
        }
        Ok(docks)
    }
}

impl SliderDocks {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn dock(&self, control: Control) -> Option<Dock> {
        self.0.iter().find(|(c, _)| *c == control).map(|&(_, dock)| dock)
    }
    pub fn has(&self, dock: Dock) -> bool {
        self.0.iter().any(|&(_, d)| d == dock)
    }
    pub fn controls(&self, dock: Dock) -> impl Iterator<Item = Control> + '_ {
        self.0.iter().filter(move |&&(_, d)| d == dock).map(|&(c, _)| c)
    }
    pub fn place(&mut self, control: Control, dock: Option<Dock>, before: Option<Control>) {
        if before == Some(control) {
            return;
        }
        self.0.retain(|&(c, _)| c != control);
        if let Some(dock) = dock {
            let index = self.0.iter().position(|&(c, d)| Some(c) == before && d == dock).unwrap_or(self.0.len());
            self.0.insert(index, (control, dock));
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Placement {
    layout: UiLayout,
    shelf: ShelfPosition,
    panels: PanelSide,
    quick_bar: QuickBar,
    #[serde(default, skip_serializing_if = "SliderDocks::is_empty")]
    sliders: SliderDocks,
    menu_docks: MenuDocks,
    narrow_shelf: bool,
    inspector_width: f32,
}

impl Placement {
    fn capture(ed: &Editor) -> Self {
        Self {
            layout: ed.layout,
            shelf: ed.shelf,
            panels: ed.panels,
            quick_bar: ed.quick_bar,
            sliders: ed.custom_layout.sliders.clone(),
            menu_docks: ed.menu_docks,
            narrow_shelf: ed.narrow_shelf,
            inspector_width: ed.inspector_width,
        }
    }

    fn apply(self, ed: &mut Editor) {
        ed.layout = self.layout;
        ed.shelf = self.shelf;
        ed.panels = self.panels;
        ed.quick_bar = self.quick_bar;
        ed.menu_docks = self.menu_docks;
        ed.narrow_shelf = self.narrow_shelf;
        ed.inspector_width = self.inspector_width;
        ed.apply_imported_inspector_width = true;
    }
}

pub(crate) fn export(ed: &Editor) -> String {
    let placement = serde_json::to_string(&Placement::capture(ed)).expect("serializable desktop layout");
    let header = if ed.custom_layout.sliders.is_empty() { DESKTOP_HEADER } else { DESKTOP_SLIDERS };
    format!("{header}\n{placement}\n{}\n{}\n", ed.custom_layout.menu_text(), ed.custom_layout.toolbar_text())
}

pub(crate) fn read_file(path: &Path) -> io::Result<String> {
    let mut text = String::new();
    std::fs::File::open(path)?.take((MAX_LAYOUT_BYTES + 1) as u64).read_to_string(&mut text)?;
    if text.len() > MAX_LAYOUT_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Layout file is too large"));
    }
    Ok(text)
}

pub(crate) fn import(ed: &mut Editor, text: &str) -> Result<(), &'static str> {
    if text.len() > MAX_LAYOUT_BYTES {
        return Err("Layout file is too large");
    }
    let mut lines = text.lines();
    let header = lines.next().ok_or("Expected an OxyBrush layout file")?;
    let mut custom = ed.custom_layout.clone();
    let placement: Option<Placement> = match header {
        DESKTOP_HEADER | DESKTOP_SLIDERS => {
            let record = lines.next().ok_or("Missing desktop layout")?;
            let placement: Placement = serde_json::from_str(record).map_err(|_| "Invalid desktop layout")?;
            if placement.inspector_width != 0.0 && !(180.0..=500.0).contains(&placement.inspector_width) {
                return Err("Invalid inspector width");
            }
            if header == DESKTOP_HEADER && !placement.sliders.is_empty() {
                return Err("Unexpected brush slider in desktop layout 1");
            }
            custom.sliders = placement.sliders.clone();
            Some(placement)
        }
        BETA_MENUS | BETA_TOOLBAR | BETA_SLIDERS => {
            // Keep desktop panels in place. Beta v4 shares the three brush controls.
            let mut sliders = SliderDocks::default();
            let mut panels = HashSet::new();
            while let Some(line) = lines.clone().next().filter(|line| !line.starts_with('[')) {
                let mut fields = line.split('|');
                match (fields.next(), fields.next(), fields.next(), fields.next()) {
                    (
                        Some(name),
                        Some(side @ ("Left" | "Right" | "Top" | "Bottom")),
                        Some(state @ ("open" | "closed")),
                        None,
                    ) if !name.is_empty() && panels.insert(name) => {
                        if header == BETA_SLIDERS
                            && state == "open"
                            && let Some(c) = Control::ALL.into_iter().find(|c| c.beta_label() == name)
                        {
                            let dock = match side {
                                "Left" => Dock::Left,
                                "Right" => Dock::Right,
                                "Top" => Dock::Top,
                                _ => Dock::Bottom,
                            };
                            sliders.place(c, Some(dock), None);
                        }
                    }
                    _ => return Err("Invalid panel entry in Beta layout"),
                }
                lines.next();
            }
            if panels.is_empty() {
                return Err("Missing panels in Beta layout");
            }
            if header == BETA_SLIDERS {
                if !Control::ALL.iter().all(|c| panels.contains(c.beta_label())) {
                    return Err("Missing brush slider in Beta layout");
                }
                custom.sliders = sliders;
            }
            None
        }
        _ => return Err("Expected a Stable desktop layout or Beta workspace layout (version 2, 3 or 4)"),
    };

    custom.read_menus(lines.next().ok_or("Missing custom menus")?)?;
    if header != BETA_MENUS {
        custom.read_toolbar(lines.next().ok_or("Missing toolbar pins")?)?;
    }
    if lines.next().is_some() {
        return Err("Extra entries in layout file");
    }

    if let Some(placement) = placement {
        placement.apply(ed);
    }
    ed.custom_layout = custom;
    ed.open_custom_menu = None;
    ed.custom_menu_key_capture = None;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu_dock::DockMenu;

    #[test]
    fn desktop_layout_round_trips_and_rejects_invalid_input_atomically() {
        let mut ed = Editor::for_tests();
        ed.layout = UiLayout::Compact;
        ed.shelf = ShelfPosition::Bottom;
        ed.panels = PanelSide::Left;
        ed.quick_bar = QuickBar::ViewportBottom;
        ed.menu_docks[DockMenu::Mesh as usize] = Some(PanelSide::Left);
        ed.custom_layout
            .read_menus(r#"[{"Menu":{"name":"Finish","shortcut":"ctrl+shift+k","items":[{"Command":"Decimate"}]}}]"#)
            .unwrap();
        ed.custom_layout.place_toolbar_command("Undo", 0);

        let text = export(&ed);
        let mut reopened = Editor::for_tests();
        import(&mut reopened, &text).unwrap();
        assert_eq!(export(&reopened), text);
        let invalid =
            text.replace(r#"["Undo"]"#, r#"["Undo","Undo"]"#).replace(r#""shelf":"bottom""#, r#""shelf":"right""#);
        assert!(import(&mut reopened, &invalid).is_err());
        assert_eq!(export(&reopened), text);
    }

    #[test]
    fn beta_layout_imports_menus_and_pins_through_settings() {
        let mut ed = Editor::for_tests();
        ed.layout = UiLayout::Workstation;
        ed.menu_docks[DockMenu::Mesh as usize] = Some(PanelSide::Left);
        let menus = r#"[{"Menu":{"name":"Finish","items":[{"Menu":{"name":"Mesh","items":[{"Command":"Decimate"}],"shortcut":"ctrl+shift+k"}}]}}]"#;
        let pins = r#"["Undo","SdfModeling"]"#;
        let profile = format!("{BETA_TOOLBAR}\nPieces|Right|open\nTopology|Left|closed\n{menus}\n{pins}\n");
        import(&mut ed, &profile).unwrap();
        assert_eq!(ed.custom_layout.menu_text(), menus);
        assert_eq!(ed.custom_layout.toolbar_text(), pins);
        assert_eq!(ed.layout, UiLayout::Workstation);
        assert_eq!(ed.menu_docks[DockMenu::Mesh as usize], Some(PanelSide::Left));

        let settings = crate::settings::Settings::from_text(&ed.settings().to_text());
        let mut reopened = Editor::for_tests();
        reopened.apply_settings(&settings);
        assert_eq!(reopened.custom_layout, ed.custom_layout);

        let older = format!("{BETA_MENUS}\nPieces|Right|open\n[]\n");
        import(&mut reopened, &older).unwrap();
        assert!(reopened.custom_layout.custom_menus().is_empty());
        assert_eq!(reopened.custom_layout.toolbar_text(), pins);
    }
}
