//! Opt-in desktop workspace bar adapted from OxyBrush Beta. Use Stable's
//! existing slider docks, document strip and layout profiles.
use super::*;
use crate::settings::Workspace;
use egui::{Align2, Rect, Sense, StrokeKind};

fn find_command(ui: &mut Ui, ed: &mut Editor, width: f32) {
    let compact = width < 176.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 24.0), Sense::click());
    #[cfg(test)]
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("atelier_search"), rect));
    let label = "Find command";
    let style = ui.visuals();
    let hot = response.hovered() || response.has_focus();
    let ink = if hot { style.text_color() } else { style.weak_text_color() };
    let fill = if hot { style.widgets.hovered.weak_bg_fill } else { style.faint_bg_color };
    let border = if hot { style.selection.stroke.color } else { style.window_stroke.color };
    let painter = ui.painter();
    painter.rect(rect, widgets::rounding(4.0), fill, EStroke::new(1.0, border), StrokeKind::Inside);
    let icon_center = if compact { rect.center() } else { rect.left_center() + egui::vec2(14.0, 0.0) };
    widgets::paint_icon(painter, Rect::from_center_size(icon_center, egui::Vec2::splat(16.0)), Icon::Zoom, ink);
    if !compact {
        let text_at = rect.left_center() + egui::vec2(27.0, 0.0);
        let label_rect =
            painter.text(text_at, Align2::LEFT_CENTER, label, egui::TextStyle::Button.resolve(ui.style()), ink);
        let shortcut = Cmd::Palette.shortcut_in(&ed.keymap);
        let hint =
            painter.layout_no_wrap(shortcut, egui::TextStyle::Small.resolve(ui.style()), style.weak_text_color());
        let hint_x = rect.right() - 8.0 - hint.size().x;
        if hint_x > label_rect.right() + 8.0 {
            painter.galley(egui::pos2(hint_x, rect.center().y - hint.size().y * 0.5), hint, style.weak_text_color());
        }
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if tips::hover(response, Cmd::Palette.tip_in(&ed.keymap)).clicked() {
        ed.palette = Some(crate::palette::Palette::new(crate::palette::PaletteMode::Everything));
    }
}

fn command_width(available: f32) -> f32 {
    if available >= 176.0 {
        available.min(228.0)
    } else if available >= 28.0 {
        28.0
    } else {
        0.0
    }
}

fn tab_button(ui: &mut Ui, label: &str, active: bool, sense: Sense) -> egui::Response {
    let label_text = RichText::new(label);
    let label_text = if active { label_text.strong() } else { label_text.weak() };
    let mut button = egui::Button::new(label_text).frame(active).min_size(egui::vec2(0.0, 25.0)).sense(sense);
    if active {
        button = button.fill(ui.visuals().window_fill).stroke(egui::Stroke::NONE);
    }
    let tab = ui.add(button);
    tab.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    if active {
        let rect = tab.rect.shrink(2.0);
        let accent = ui.visuals().selection.stroke.color;
        ui.painter().hline(rect.x_range(), rect.bottom(), EStroke::new(2.0, accent));
    }
    tab
}

pub(super) fn header(ui: &mut Ui, ed: &mut Editor) {
    let frame = egui::Frame::new().fill(ui.visuals().panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
    egui::Panel::top("workspaces_toolbar").frame(frame).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.set_min_height(WORKFLOW_HEIGHT);
            let narrow = ui.available_width() < 570.0;
            if narrow {
                ui.menu_button("Edit", |ui| {
                    ui.horizontal(|ui| history_controls(ui, ed));
                    ui.horizontal(|ui| mirror_controls(ui, ed));
                });
            } else {
                history_controls(ui, ed);
                ui.separator();
                mirror_controls(ui, ed);
                ui.separator();
            }
            let has_overflow_menu = ed.documents.len() > 1;
            let project_room = if has_overflow_menu { 152.0 } else { 116.0 };
            let full_tabs = workflow_tabs_width(ui);
            let tab_room = ui.available_width() - project_room;
            let compact = full_tabs + 1.0 > tab_room;
            let tab_width = if compact { tab_room.clamp(90.0, 144.0) } else { full_tabs + 1.0 };
            let spacing = ui.spacing().item_spacing.x;
            let search = command_width(tab_room - tab_width - spacing);
            let search_room = if search > 0.0 { search + spacing } else { 0.0 };
            let tabs_left = ui.max_rect().right() - tab_width - search_room;
            let width = (tabs_left - ui.next_widget_position().x - spacing).max(36.0);
            let reserved = if has_overflow_menu { 92.0 } else { 30.0 };
            ui.scope(|ui| tab_strip(ui, ed, (width - reserved).max(24.0)));
            ui.add_space((tabs_left - ui.next_widget_position().x).max(0.0));
            ui.allocate_ui_with_layout(
                egui::vec2(tab_width, WORKFLOW_HEIGHT),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    workflow_tabs(ui, ed, compact);
                },
            );
            if search > 0.0 {
                find_command(ui, ed, search);
            }
        });
    });
}

fn scene_menu(ui: &mut Ui, ed: &mut Editor) {
    ui.menu_button("Scene", |ui| {
        ui.horizontal(|ui| scene_status(ui, ed));
    });
}

fn brushes_toggle(ui: &mut Ui, ed: &mut Editor) {
    let open = ed.show_panels && ed.atelier_shelf;
    if ui.selectable_label(open, "Brushes").on_hover_text("Show or hide the full brush shelf").clicked() {
        ed.show_panels = true;
        ed.atelier_shelf = !open;
    }
}

const WORKFLOW_HEIGHT: f32 = 32.0;
const WORKFLOW_PADDING: f32 = 38.0;

fn workflow_icon(workspace: Workspace) -> Icon {
    match workspace {
        Workspace::Sculpt => Icon::Shading,
        Workspace::Retopology => Icon::ModeFaces,
        Workspace::Paint => Icon::PaintStroke,
        Workspace::Materials => Icon::Ortho,
        Workspace::Presentation => Icon::Lens,
    }
}

fn workflow_tab(ui: &mut Ui, label: &str, icon: Icon, active: bool) -> egui::Response {
    let visuals = ui.visuals();
    let accent = visuals.selection.stroke.color;
    let text = if active { visuals.strong_text_color() } else { visuals.text_color() };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, text);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(galley.size().x + WORKFLOW_PADDING, WORKFLOW_HEIGHT), Sense::click());
    let visuals = ui.visuals();
    let painter = ui.painter();
    let hot = response.hovered() || response.has_focus();
    if active || hot {
        let fill = if active { visuals.window_fill } else { visuals.widgets.hovered.weak_bg_fill };
        let border = if response.has_focus() { visuals.selection.stroke } else { visuals.window_stroke };
        painter.rect(rect.shrink(0.5), widgets::rounding(5.0), fill, border, StrokeKind::Inside);
    }
    if active {
        painter.hline((rect.left() + 8.0)..=(rect.right() - 8.0), rect.bottom() - 1.0, EStroke::new(2.0, accent));
    }
    let icon_center = rect.left_center() + egui::vec2(16.0, 0.0);
    let icon_color = if active { accent } else { visuals.weak_text_color() };
    widgets::paint_icon(painter, Rect::from_center_size(icon_center, egui::Vec2::splat(16.0)), icon, icon_color);
    painter.galley(egui::pos2(rect.left() + 29.0, rect.center().y - galley.size().y * 0.5), galley, text);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    response
}

fn workflow_tabs_width(ui: &Ui) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let spacing = ui.spacing().item_spacing.x;
    let tab_width = |label: &str| {
        let width = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE).size().x);
        width + WORKFLOW_PADDING + spacing
    };
    let builtin_width: f32 = Workspace::ALL.iter().map(|workspace| tab_width(workspace.label())).sum();
    builtin_width - spacing
}

fn workflow_tabs(ui: &mut Ui, ed: &mut Editor, compact: bool) {
    if compact {
        let menu = egui::ComboBox::from_id_salt("compact_workspaces")
            .selected_text(ed.atelier_workspace.label())
            .width(ui.available_width().clamp(90.0, 144.0))
            .show_ui(ui, |ui| workflow_choices(ui, ed, true));
        menu.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Switch workspace"));
        menu.response.on_hover_text("Switch workspace");
    } else {
        workflow_choices(ui, ed, false);
    }
}

fn workflow_choices(ui: &mut Ui, ed: &mut Editor, menu: bool) {
    for workspace in Workspace::ALL {
        let active = ed.atelier_workspace == workspace;
        let tab = if menu {
            ui.selectable_label(active, workspace.label())
        } else {
            workflow_tab(ui, workspace.label(), workflow_icon(workspace), active)
        };
        #[cfg(test)]
        ui.data_mut(|d| d.insert_temp(egui::Id::unique(("atelier", workspace.label())), tab.rect));
        if tab.clicked() {
            ed.atelier_workspace = workspace;
            if menu {
                ui.close();
            }
        }
    }
}

pub(super) fn tools(ui: &mut Ui, ed: &mut Editor, busy: bool) {
    egui::Panel::top("atelier_tools").show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.set_min_height(28.0);
            ui.spacing_mut().slider_width = 110.0;
            workflow_controls(ui, ed, busy);
            ui.separator();
            level_controls(ui, ed);
            ui.separator();
            scene_menu(ui, ed);
            brushes_toggle(ui, ed);
            ui.menu_button("Layout", |ui| {
                if ui.button("Workspace profiles…").clicked() {
                    crate::workspace_profiles::open(ui.ctx(), ed);
                    ui.close();
                }
                if ui.button("Themes…").clicked() {
                    ed.open_theme(crate::editor::ThemeTab::Themes);
                    ui.close();
                }
                ui.separator();
                arrange_menu(ui, ed_layout_snapshot(ed));
            });
        });
    });
}

fn workflow_controls(ui: &mut Ui, ed: &mut Editor, busy: bool) {
    match ed.atelier_workspace {
        Workspace::Sculpt | Workspace::Paint => {
            if ed.atelier_workspace == Workspace::Paint {
                if tips::button(ui, "Paint brush", Cmd::PaintBrush).clicked() {
                    ed.brush_kind = BrushKind::Paint;
                }
                tips::check(ui, &mut ed.view.show_vertex_color, "Vertex color", Cmd::ShowVertexColor);
                if tips::button(ui, "Color Filter…", Cmd::ColorFilterWindow).clicked() {
                    ed.show_color_filter = true;
                }
            }
            current_pickers(ui, ed, true);
            selection_control(ui, ed, true);
            if ed.quick_bar == QuickBar::Toolbar || ed.layout == UiLayout::Workstation {
                quick_controls(ui, ed);
            }
        }
        Workspace::Retopology => {
            if ed.retopo.is_some() {
                if ui.button("Done").clicked() {
                    ed.finish_retopo();
                    return;
                }
                crate::retopo_ui::draw_controls(ui, ed);
                if let Some(retopo) = ed.retopo.as_mut() {
                    crate::retopo_ui::mirror_control(ui, retopo);
                }
            } else if ed.poly_edit.is_some() {
                if ui.button("Done modeling").clicked() {
                    ed.finish_poly_edit();
                }
            } else {
                if tips::button_on(ui, !busy, "Draw quads", Cmd::Retopology).clicked() {
                    ed.show_inspector = true;
                    ed.start_retopo();
                }
                if tips::button_on(ui, !busy, "Poly Edit…", Cmd::PolyEdit).clicked() {
                    ed.start_poly_edit();
                }
            }
        }
        Workspace::Materials => {
            for (label, tab) in [
                ("Matcaps…", MaterialsTab::Matcaps),
                ("Glass…", MaterialsTab::Glass),
                ("Fur…", MaterialsTab::Fur),
                ("Render…", MaterialsTab::Render),
            ] {
                if ui.button(label).clicked() {
                    reveal_materials(ui.ctx(), ed, Some(tab));
                }
            }
        }
        Workspace::Presentation => {
            if ui.button("Saved cameras…").clicked() {
                ed.show_saved_cameras = true;
            }
            crate::shot_camera::view_button(ui, ed);
            if ui.button("Render material…").clicked() {
                reveal_materials(ui.ctx(), ed, Some(MaterialsTab::Render));
            }
            presentation_actions(ui, ed);
        }
    }
}

fn presentation_actions(ui: &mut Ui, ed: &mut Editor) {
    if ui.button("References…").clicked() {
        ed.show_references = true;
    }
    if ui.button("Export screenshot…").clicked() {
        ed.open_screenshot_export();
    }
}

pub(super) fn brush_tabs(ui: &mut Ui, ed: &mut Editor) {
    let id = ui.make_persistent_id("atelier_brush_tab");
    let mut selected = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        for (index, label) in ["Brush", "Stroke", "Alpha"].iter().enumerate() {
            if tab_button(ui, label, index == selected, Sense::click()).clicked() {
                selected = index;
                ui.data_mut(|d| d.insert_temp(id, index));
            }
        }
    });
    ui.push_id(("atelier_brush", selected), |ui| match selected {
        1 => stroke_section(ui, ed),
        2 => alpha_section(ui, ed),
        _ => brush_section(ui, ed),
    });
}
