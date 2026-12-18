//! Left vertical tab rail with workspaces, collapsible tab groups, drag reorder, and audio mute.
use super::icons::{self, Icon};
use super::theme::Palette;
use super::widgets::paint_site_badge;
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Id, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2,
};

const GROUP_COLORS: [Color32; 5] = [
    Color32::from_rgb(0x25, 0x63, 0xeb),
    Color32::from_rgb(0x05, 0x96, 0x69),
    Color32::from_rgb(0xd9, 0x77, 0x06),
    Color32::from_rgb(0x93, 0x33, 0xea),
    Color32::from_rgb(0xdc, 0x26, 0x26),
];

pub fn group_color(idx: u8) -> Color32 {
    GROUP_COLORS[(idx as usize) % GROUP_COLORS.len()]
}

pub fn show(
    ui: &mut Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    width: f32,
    cmds: &mut Vec<UiCommand>,
) {
    let collapsed = snap.vertical_collapsed || width < 100.0;
    egui::Panel::left("vertical-tabs")
        .exact_size(width)
        .frame(Frame::NONE.fill(p.strip_bg))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter()
                .vline(rect.max.x - 0.5, rect.y_range(), Stroke::new(1.0, p.border));

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                let toggle_lbl = if collapsed { ">" } else { "< Tabs" };
                if ui
                    .add(egui::Button::new(RichText::new(toggle_lbl).size(12.0)))
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    cmds.push(UiCommand::ToggleVerticalCollapsed);
                }
                if !collapsed
                    && ui
                        .add(egui::Button::new(RichText::new("+ New").size(12.0)))
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                {
                    cmds.push(UiCommand::NewTab);
                }
            });
            ui.add_space(6.0);

            ScrollArea::vertical()
                .id_salt("vstrip-scroll")
                .max_height((ui.available_height() - 68.0).max(80.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let vis_tabs: Vec<(usize, &super::TabSummary)> = snap
                        .tabs
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| t.workspace_id == snap.active_workspace)
                        .collect();

                    for &(global_idx, t) in &vis_tabs {
                        if let Some(gid) = &t.group_id {
                            if let Some(g) = snap.tab_groups.iter().find(|g| &g.id == gid) {
                                if g.collapsed && t.id != snap.active_tab_id {
                                    continue;
                                }
                            }
                        }
                        let (row_r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width() - 8.0, 32.0),
                            Sense::hover(),
                        );
                        let row_r = row_r.translate(Vec2::new(4.0, 0.0));
                        let resp = ui.interact(
                            row_r,
                            Id::unique(("vt", t.id)),
                            Sense::click_and_drag(),
                        );
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let active = t.id == snap.active_tab_id || snap.split_tab_id == Some(t.id);
                        let fill = if active {
                            p.toolbar_bg
                        } else if resp.hovered() {
                            p.tab_hover
                        } else {
                            Color32::TRANSPARENT
                        };
                        if fill != Color32::TRANSPARENT {
                            ui.painter().rect_filled(row_r, CornerRadius::same(6), fill);
                        }
                        if let Some(gid) = &t.group_id {
                            if let Some(g) = snap.tab_groups.iter().find(|g| &g.id == gid) {
                                ui.painter().rect_filled(
                                    Rect::from_min_size(
                                        Pos2::new(row_r.min.x, row_r.min.y + 4.0),
                                        Vec2::new(3.0, row_r.height() - 8.0),
                                    ),
                                    CornerRadius::same(1),
                                    group_color(g.color),
                                );
                            }
                        }
                        if let Some(cid) = t.container_color() {
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    Pos2::new(row_r.min.x + 3.0, row_r.max.y - 2.0),
                                    Vec2::new(row_r.width() - 6.0, 2.0),
                                ),
                                CornerRadius::same(1),
                                cid,
                            );
                        }

                        let badge_c = Pos2::new(
                            if collapsed { row_r.center().x } else { row_r.min.x + 18.0 },
                            row_r.center().y,
                        );
                        paint_site_badge(
                            ui.painter(),
                            &st.favicons,
                            &t.url,
                            &t.title,
                            badge_c,
                            8.0,
                            p,
                        );
                        if !collapsed {
                            let close_r = Rect::from_center_size(
                                Pos2::new(row_r.max.x - 14.0, row_r.center().y),
                                Vec2::splat(18.0),
                            );
                            let clip = Rect::from_min_max(
                                Pos2::new(badge_c.x + 14.0, row_r.min.y),
                                Pos2::new(close_r.min.x - 4.0, row_r.max.y),
                            );
                            let title = if t.title.is_empty() { "New Tab" } else { &t.title };
                            ui.painter().with_clip_rect(clip).text(
                                Pos2::new(clip.min.x, row_r.center().y),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(12.5),
                                if active { p.text } else { p.muted },
                            );
                            let mut close_clicked = false;
                            if !t.pinned {
                                let cr = ui.interact(
                                    close_r,
                                    Id::unique(("vt-x", t.id)),
                                    Sense::click(),
                                );
                                if cr.hovered() {
                                    ui.painter().circle_filled(close_r.center(), 8.0, p.hover);
                                }
                                icons::paint(
                                    ui,
                                    Icon::Close,
                                    Rect::from_center_size(close_r.center(), Vec2::splat(11.0)),
                                    p.muted,
                                );
                                close_clicked = cr.clicked();
                            }
                            if close_clicked || resp.middle_clicked() {
                                cmds.push(UiCommand::CloseTab { id: t.id });
                            } else if resp.drag_started() {
                                st.drag_tab_id = Some(t.id);
                            } else if st.drag_tab_id.is_some_and(|d| d != t.id)
                                && resp.hovered()
                                && ui.input(|i| i.pointer.any_released())
                            {
                                if let Some(from_id) = st.drag_tab_id.take() {
                                    cmds.push(UiCommand::MoveTab {
                                        id: from_id,
                                        to_index: global_idx,
                                    });
                                }
                            } else if resp.secondary_clicked() {
                                if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                                    st.tab_menu = Some((t.id, pos));
                                    st.tab_menu_focus_seen = false;
                                }
                            } else if resp.clicked() {
                                cmds.push(UiCommand::SwitchTab { id: t.id });
                            }
                        } else if resp.clicked() {
                            cmds.push(UiCommand::SwitchTab { id: t.id });
                        }
                    }
                    if st.drag_tab_id.is_some() && ui.input(|i| i.pointer.any_released()) {
                        st.drag_tab_id = None;
                    }
                });

            // Workspaces & Tab Groups footer
            ui.add_space(6.0);
            if !collapsed && !snap.tab_groups.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(6.0);
                    for g in &snap.tab_groups {
                        let c = group_color(g.color);
                        if ui.add(egui::Button::new(RichText::new("\u{25cf}").color(c)).small())
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text("Cycle group color")
                            .clicked()
                        {
                            cmds.push(UiCommand::CycleTabGroupColor { id: g.id.clone() });
                        }
                        let is_editing = st.group_editing.as_ref().is_some_and(|(gid, _)| gid == &g.id);
                        if is_editing {
                            let mut finish = false;
                            if let Some((ref gid, ref mut buf)) = st.group_editing {
                                let r = ui.add(egui::TextEdit::singleline(buf).desired_width(72.0));
                                if r.lost_focus() {
                                    if !buf.trim().is_empty() {
                                        cmds.push(UiCommand::RenameTabGroup { id: gid.clone(), name: buf.trim().to_string() });
                                    }
                                    finish = true;
                                }
                            }
                            if finish {
                                st.group_editing = None;
                            }
                        } else {
                            let resp = ui.add(egui::Button::new(RichText::new(&g.name).size(11.0)).small())
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text("Click to collapse · Right-click to rename");
                            if resp.clicked() {
                                cmds.push(UiCommand::ToggleGroupCollapse { id: g.id.clone() });
                            } else if resp.secondary_clicked() {
                                st.group_editing = Some((g.id.clone(), g.name.clone()));
                            }
                        }
                    }
                });
                ui.add_space(4.0);
            }
            if !collapsed {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(6.0);
                    for w in &snap.workspaces {
                        let active = w.id == snap.active_workspace;
                        let lbl = RichText::new(&w.name).size(11.5);
                        let btn = if active {
                            egui::Button::new(lbl.color(Color32::WHITE)).fill(p.accent)
                        } else {
                            egui::Button::new(lbl)
                        };
                        if ui
                            .add(btn)
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                            && !active
                        {
                            cmds.push(UiCommand::SwitchWorkspace { id: w.id.clone() });
                        }
                    }
                    if ui
                        .add(egui::Button::new(RichText::new("+").size(11.5)))
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text("Create workspace")
                        .clicked()
                    {
                        cmds.push(UiCommand::CreateWorkspace);
                    }
                });
            }
        });
}
