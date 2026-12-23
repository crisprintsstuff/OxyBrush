//! Stable has one desktop across tabs. The active profile lives in the
//! existing editor/settings fields. Store only inactive layouts here.
use crate::{custom_layout, editor::Editor};
use std::{collections::BTreeMap, sync::Arc};

const BASE: &str = "Workspace layout";

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Profiles {
    active: String,
    // Settings are compared every frame. Share inactive layouts until a switch.
    saved: Arc<BTreeMap<String, String>>,
}

impl Default for Profiles {
    fn default() -> Self {
        Self { active: BASE.into(), saved: Arc::default() }
    }
}

fn valid(name: &str) -> bool {
    !name.is_empty() && name == name.trim() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}

impl Profiles {
    pub fn active(&self) -> &str {
        &self.active
    }

    pub fn text(&self) -> String {
        serde_json::to_string(&(&self.active, self.saved.as_ref())).expect("serializable workspace profiles")
    }

    pub fn parse(text: &str) -> Option<Self> {
        let (active, saved): (String, BTreeMap<String, String>) = serde_json::from_str(text).ok()?;
        if (active != BASE && !saved.contains_key(BASE)) || saved.contains_key(&active) {
            return None;
        }
        let mut names = std::collections::HashSet::new();
        for name in saved.keys().chain([&active]) {
            if !valid(name) || !names.insert(name.to_ascii_lowercase()) {
                return None;
            }
        }
        Some(Self { active, saved: Arc::new(saved) })
    }

    fn check_name(&self, name: &str, renaming: bool) -> Result<(), &'static str> {
        if !valid(name) {
            return Err("Enter a profile name of 1–64 characters.");
        }
        if name.eq_ignore_ascii_case(BASE)
            || (!renaming && self.active.eq_ignore_ascii_case(name))
            || self.saved.keys().any(|n| n.eq_ignore_ascii_case(name))
        {
            return Err("That profile name is already in use.");
        }
        Ok(())
    }

    fn store_current(&mut self, name: &str, current: String) {
        let previous = std::mem::replace(&mut self.active, name.into());
        Arc::make_mut(&mut self.saved).insert(previous, current);
    }
}

fn create(ed: &mut Editor, name: &str) -> Result<(), &'static str> {
    let name = name.trim();
    ed.profiles.check_name(name, false)?;
    let current = custom_layout::export(ed);
    ed.profiles.store_current(name, current);
    Ok(())
}

fn rename(ed: &mut Editor, name: &str) -> Result<(), &'static str> {
    let name = name.trim();
    if ed.profiles.active == BASE {
        return Err("Select a named profile first.");
    }
    ed.profiles.check_name(name, true)?;
    ed.profiles.active = name.into();
    Ok(())
}

fn switch(ed: &mut Editor, name: &str, delete_current: bool) -> Result<(), &'static str> {
    if delete_current && (name != BASE || ed.profiles.active == BASE) {
        return Err("Select a named profile first.");
    }
    let saved = ed.profiles.saved.clone();
    let target = saved.get(name).ok_or("Unknown workspace profile")?;
    let current = (!delete_current).then(|| custom_layout::export(ed));
    // Import validates every record before replacing anything.
    custom_layout::import(ed, target)?;
    drop(saved);
    Arc::make_mut(&mut ed.profiles.saved).remove(name);
    if let Some(current) = current {
        ed.profiles.store_current(name, current);
    } else {
        ed.profiles.active = BASE.into();
    }
    Ok(())
}

#[derive(Clone, Default)]
struct Dialog {
    name: String,
    deleting: bool,
    error: Option<&'static str>,
}

fn id() -> egui::Id {
    egui::Id::unique("workspace_profiles")
}

pub(crate) fn open(ctx: &egui::Context, ed: &Editor) {
    let name = if ed.profiles.active == BASE { String::new() } else { ed.profiles.active.clone() };
    ctx.data_mut(|d| d.insert_temp(id(), Dialog { name, ..Default::default() }));
    ctx.request_repaint();
}

pub(crate) fn dialog(ctx: &egui::Context, ed: &mut Editor) {
    let Some(mut edit) = ctx.data_mut(|d| d.remove_temp::<Dialog>(id())) else { return };
    let modal = egui::Modal::new(id()).show(ctx, |ui| {
        ui.set_width(340.0);
        ui.heading("Workspace profiles");
        if edit.deleting {
            ui.label(format!("Delete ‘{}’ and return to the workspace layout?", ed.profiles.active));
            return ui
                .horizontal(|ui| {
                    if ui.button("Delete profile").clicked() {
                        return Some(switch(ed, BASE, true));
                    }
                    if ui.button("Cancel").clicked() {
                        edit.deleting = false;
                    }
                    None
                })
                .inner;
        }
        ui.label("Changes stay with the active profile.");
        let mut selected = None;
        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
            let mut names: Vec<_> = ed.profiles.saved.keys().chain([&ed.profiles.active]).collect();
            names.sort_by_key(|n| (*n != BASE, *n));
            for name in names {
                let active = *name == ed.profiles.active;
                if ui.selectable_label(active, name.as_str()).clicked() && !active {
                    selected = Some(name.clone());
                }
            }
        });
        if let Some(name) = selected {
            return Some(switch(ed, &name, false));
        }
        ui.separator();
        let named = ed.profiles.active != BASE;
        let label = ui.label("Profile name");
        let input = ui
            .add(egui::TextEdit::singleline(&mut edit.name).char_limit(64).desired_width(f32::INFINITY))
            .labelled_by(label.id);
        if input.changed() {
            edit.error = None;
        }
        if let Some(err) = edit.error {
            ui.colored_label(ui.visuals().error_fg_color, err);
        }
        ui.horizontal(|ui| {
            if ui.button("Save as new profile").clicked()
                || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            {
                return Some(create(ed, &edit.name));
            }
            if ui.add_enabled(named, egui::Button::new("Rename")).clicked() {
                return Some(rename(ed, &edit.name));
            }
            if ui.add_enabled(named, egui::Button::new("Delete…")).clicked() {
                edit.deleting = true;
            }
            if ui.button("Close").clicked() {
                ui.close();
            }
            None
        })
        .inner
    });
    if modal.should_close() {
        return;
    }
    match modal.inner {
        Some(Ok(())) => {
            ed.open_custom_menu = None;
            ed.custom_menu_key_capture = None;
            egui::DragAndDrop::clear_payload(ctx);
            ed.status = format!("Active layout: {}", ed.profiles.active);
            ctx.request_repaint();
            return;
        }
        Some(Err(e)) => {
            edit.deleting = false;
            edit.error = Some(e);
        }
        None => {}
    }
    ctx.data_mut(|d| d.insert_temp(id(), edit));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom_layout::{Control::*, Dock::*, export, import, read_file};
    use crate::settings::Settings;

    #[test]
    fn workspace_profiles_switch_restart_and_transfer_only_the_active_layout() {
        let mut ed = Editor::for_tests();
        let base = export(&ed);
        create(&mut ed, "Ébauche | 1").unwrap();
        for (control, dock) in [(Size, Left), (Strength, Right), (FocalShift, Bottom)] {
            ed.custom_layout.sliders.place(control, Some(dock), None);
        }
        ed.custom_layout
            .read_menus(r#"[{"Menu":{"name":"Finish","shortcut":"ctrl+shift+k","items":[{"Command":"Decimate"}]}}]"#)
            .unwrap();
        ed.custom_layout.place_toolbar_command("Undo", 0);
        ed.custom_layout.place_toolbar_command("Redo", 1);
        let sculpt = export(&ed);
        create(&mut ed, "Alt").unwrap();
        ed.custom_layout.sliders.place(Size, Some(Right), Some(Strength));
        ed.custom_layout.sliders.place(FocalShift, None, None);
        ed.custom_layout.read_menus("[]").unwrap();
        ed.custom_layout.remove_toolbar_command("Undo");
        rename(&mut ed, "Review").unwrap();
        let review = export(&ed);
        assert_ne!(review, sculpt);
        switch(&mut ed, "Ébauche | 1", false).unwrap();
        assert_eq!(export(&ed), sculpt);
        let dir = std::env::temp_dir().join(format!("oxy-profiles-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let settings = dir.join("settings.txt");
        let layout = dir.join("sculpt.oxlayout");
        ed.settings().save(&settings).unwrap();
        oxy_io::write_atomic(&layout, sculpt.as_bytes()).unwrap();
        let mut restored = Editor::for_tests();
        restored.apply_settings(&Settings::load(&settings).unwrap());
        assert_eq!(restored.profiles.active(), "Ébauche | 1");
        assert_eq!(export(&restored), sculpt);
        switch(&mut restored, "Review", false).unwrap();
        assert_eq!(export(&restored), review);
        assert_eq!(restored.custom_layout.sliders.controls(Right).collect::<Vec<_>>(), [Size, Strength]);
        switch(&mut restored, BASE, false).unwrap();
        assert_eq!(export(&restored), base);
        create(&mut restored, "Copy").unwrap();
        import(&mut restored, &read_file(&layout).unwrap()).unwrap();
        assert_eq!(restored.profiles.active(), "Copy");
        assert_eq!(export(&restored), sculpt);
        switch(&mut restored, BASE, true).unwrap();
        assert_eq!(export(&restored), base);
        assert!(!restored.profiles.saved.contains_key("Copy"));
        switch(&mut restored, "Review", false).unwrap();
        assert_eq!(export(&restored), review);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invalid_names_and_failed_switch_leave_layout_and_profiles_intact() {
        let mut ed = Editor::for_tests();
        create(&mut ed, "Details").unwrap();
        create(&mut ed, "Review").unwrap();
        Arc::make_mut(&mut ed.profiles.saved).insert("Broken".into(), "invalid".into());
        let before = ed.profiles.clone();
        let layout = export(&ed);
        for name in ["", "  ", "two\nlines", "details", BASE, &"a".repeat(65)] {
            assert!(create(&mut ed, name).is_err());
            assert!(rename(&mut ed, name).is_err());
        }
        assert!(switch(&mut ed, "Broken", false).is_err());
        assert_eq!(ed.profiles, before);
        assert_eq!(export(&ed), layout);
    }
}
