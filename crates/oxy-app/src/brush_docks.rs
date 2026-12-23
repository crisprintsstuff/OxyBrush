//! Move only the label. Slider tracks and numeric fields keep their normal input.
use super::*;
use crate::custom_layout::{Control, Dock};

const EDGES: [(Dock, &str); 4] =
    [(Dock::Left, "Dock left"), (Dock::Right, "Dock right"), (Dock::Top, "Dock top"), (Dock::Bottom, "Dock bottom")];

pub(super) fn grouped(ui: &mut Ui, ed: &mut Editor) {
    for control in Control::ALL {
        if ed.custom_layout.sliders.dock(control).is_none() {
            slider(ui, ed, control, None);
        }
    }
}

pub(super) fn rows(ui: &mut Ui, ed: &mut Editor) {
    for dock in [Dock::Top, Dock::Bottom] {
        if !ed.custom_layout.sliders.has(dock) {
            continue;
        }
        let panel = if dock == Dock::Top {
            egui::Panel::top("top_brush_sliders")
        } else {
            egui::Panel::bottom("bottom_brush_sliders")
        };
        panel.resizable(false).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().slider_width = if ed.layout == UiLayout::Touch { 180.0 } else { 140.0 };
                let docks = ed.custom_layout.sliders.clone();
                for control in docks.controls(dock) {
                    slider(ui, ed, control, Some(dock));
                }
            });
        });
    }
}

pub(super) fn sidebar(ui: &mut Ui, ed: &mut Editor, side: PanelSide) {
    let dock = side.into();
    if !ed.custom_layout.sliders.has(dock) {
        return;
    }
    let docks = ed.custom_layout.sliders.clone();
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 60.0).clamp(40.0, 210.0);
        for control in docks.controls(dock) {
            slider(ui, ed, control, Some(dock));
        }
        ui.separator();
    });
}

fn slider(ui: &mut Ui, ed: &mut Editor, control: Control, dock: Option<Dock>) {
    let smooth = ed.brush_roles().shift;
    let label = match control {
        Control::Size => "Size",
        Control::Strength if smooth => "Smooth Strength",
        Control::Strength => "Strength",
        Control::FocalShift => "Focal shift",
    };
    reserve_brush_slider_room(ui, label);
    let caption = RichText::new(label);
    let caption = if dock.is_some() { caption.strong() } else { caption.weak() };
    let handle = ui
        .add(egui::Label::new(caption).selectable(false).sense(egui::Sense::click_and_drag()))
        .on_hover_cursor(egui::CursorIcon::Grab)
        .on_hover_text("Drag to an edge or onto another slider label. Right-click for placement options.");
    handle.dnd_set_drag_payload(control);
    if handle.dnd_hover_payload::<Control>().is_some_and(|from| *from != control) {
        ui.painter().vline(handle.rect.left() - 2.0, handle.rect.y_range(), ui.visuals().selection.stroke);
        if let Some(from) = handle.dnd_release_payload::<Control>() {
            ed.custom_layout.sliders.place(*from, dock, Some(control));
            ui.ctx().request_repaint();
        }
    }
    handle.context_menu(|ui| {
        for (edge, text) in EDGES {
            if ui.selectable_label(dock == Some(edge), text).clicked() {
                ed.custom_layout.sliders.place(control, Some(edge), None);
                ed.show_panels = true;
                ui.close();
            }
        }
        if dock.is_some() && ui.button("Return to quick bar").clicked() {
            ed.custom_layout.sliders.place(control, None, None);
            ui.close();
        }
    });

    let (slider, tip) = match control {
        Control::Size => (size_slider(ed), Cmd::Radius.tip()),
        Control::Strength => {
            let k = if smooth { BrushKind::Smooth } else { ed.brush_kind };
            let tip = if smooth { "Smoothing intensity when holding Shift".into() } else { Cmd::Strength.tip() };
            (strength_slider(ed, k), tip)
        }
        Control::FocalShift => {
            (egui::Slider::new(&mut ed.focal_shift, -1.0..=1.0).max_decimals(2), plain::FOCAL_SHIFT.into())
        }
    };
    tips::hover(ui.add(crate::widgets::Bar(slider.trailing_fill(true))), tip).labelled_by(handle.id);
}

pub(super) fn targets(ctx: &egui::Context, ed: &mut Editor) {
    let Some(control) = egui::DragAndDrop::payload::<Control>(ctx) else { return };
    let rect = ctx.content_rect();
    let w = (rect.width() * 0.16).clamp(72.0, 192.0);
    let h = (rect.height() * 0.12).clamp(45.0, 98.0);
    let painter =
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("brush_dock_targets")));
    let style = ctx.global_style();
    let visuals = &style.visuals;
    for (dock, label) in EDGES {
        let target = match dock {
            Dock::Left => rect.with_max_x(rect.left() + w).with_min_y(rect.top() + h).with_max_y(rect.bottom() - h),
            Dock::Right => rect.with_min_x(rect.right() - w).with_min_y(rect.top() + h).with_max_y(rect.bottom() - h),
            Dock::Top => rect.with_max_y(rect.top() + h),
            Dock::Bottom => rect.with_min_y(rect.bottom() - h),
        };
        let hovered = ctx.pointer_hover_pos().is_some_and(|p| target.contains(p));
        let fill = if hovered { visuals.selection.bg_fill } else { visuals.panel_fill };
        painter.rect(
            target.shrink(3.0),
            6.0,
            fill.gamma_multiply(0.78),
            visuals.selection.stroke,
            egui::StrokeKind::Inside,
        );
        painter.text(
            target.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::TextStyle::Button.resolve(&style),
            visuals.text_color(),
        );
        if hovered && ctx.input(|i| i.pointer.primary_released()) {
            egui::DragAndDrop::clear_payload(ctx);
            ed.custom_layout.sliders.place(*control, Some(dock), None);
            ed.show_panels = true;
            ctx.request_repaint();
        }
    }
}
fn reserve_brush_slider_room(ui: &mut Ui, label: &str) {
    if ui.layout().main_wrap() {
        let font = egui::TextStyle::Body.resolve(ui.style());
        let label_width = ui.fonts_mut(|fonts| fonts.layout_no_wrap(label.to_owned(), font, Color32::WHITE).size().x);
        let spacing = ui.spacing();
        let width =
            label_width + spacing.slider_width + spacing.interact_size.x.max(42.0) + 3.0 * spacing.item_spacing.x;
        if ui.available_size_before_wrap().x < width {
            ui.end_row();
        }
    }
}
