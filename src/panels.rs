use super::*;

pub(super) fn duration(days: f64) -> String {
    let a = days.abs();
    if a >= 1e6 * YEAR {
        format!("{:.2} 百万年", days / YEAR / 1e6)
    } else if a >= YEAR {
        format!("{:.2} 年", days / YEAR)
    } else if a >= 1. {
        format!("{:.2} 天", days)
    } else if a >= 1. / 24. {
        format!("{:.2} 小时", days * 24.)
    } else if a >= 1. / 1440. {
        format!("{:.2} 分钟", days * 1440.)
    } else {
        format!("{:.2} 秒", days * 86400.)
    }
}
fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(11.).color(MUTED));
}
fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.);
    ui.label(RichText::new(text).size(13.).strong());
    ui.add_space(2.);
}

fn number(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("numbers".into()))
}
fn chrome() -> egui::Frame {
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(Stroke::new(1_f32, EDGE))
}
fn card() -> egui::Frame {
    egui::Frame::NONE
        .fill(CARD)
        .stroke(Stroke::new(1_f32, EDGE))
        .corner_radius(11)
        .inner_margin(13)
}
fn segment(ui: &mut egui::Ui, label: &str, active: bool, width: f32) -> egui::Response {
    let color = if active { TEAL } else { MUTED };
    ui.add_sized(
        [width, 34.],
        egui::Button::new(RichText::new(label).color(color))
            .fill(if active {
                Color32::from_rgb(21, 50, 61)
            } else {
                CONTROL
            })
            .stroke(Stroke::new(
                1_f32,
                if active {
                    Color32::from_rgb(46, 101, 110)
                } else {
                    EDGE
                },
            )),
    )
}
fn stack(ui: &mut egui::Ui, width: f32, height: f32, contents: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, height),
        egui::Layout::top_down(egui::Align::Min),
        contents,
    );
}
fn rule(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(1., 49.), egui::Sense::hover());
    ui.painter().line_segment(
        [r.center_top(), r.center_bottom()],
        Stroke::new(1_f32, EDGE),
    );
}
fn icon(ui: &mut egui::Ui, kind: &str, label: &str, active: bool, size: f32) -> egui::Response {
    let solid = kind == "play" || kind == "pause";
    let r = ui
        .add(
            egui::Button::new("")
                .min_size(Vec2::splat(size))
                .fill(if solid {
                    if active {
                        Color32::from_rgb(37, 102, 105)
                    } else {
                        TEAL
                    }
                } else if active {
                    Color32::from_rgb(22, 49, 61)
                } else {
                    CONTROL
                })
                .stroke(Stroke::new(
                    1_f32,
                    if active {
                        Color32::from_rgb(47, 103, 112)
                    } else {
                        EDGE
                    },
                )),
        )
        .on_hover_text(label);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let p = ui.painter();
    let c = r.rect.center();
    let color = if solid && !active {
        BASE
    } else if active || r.hovered() {
        TEAL
    } else {
        MUTED
    };
    let stroke = Stroke::new(1.5_f32, color);
    let q = |x, y| c + Vec2::new(x, y);
    match kind {
        "play" => {
            p.add(egui::Shape::convex_polygon(
                vec![q(-6., -9.), q(8., 0.), q(-6., 9.)],
                color,
                Stroke::NONE,
            ));
        }
        "pause" => {
            for x in [-5., 2.] {
                p.rect_filled(
                    egui::Rect::from_min_size(q(x, -9.), Vec2::new(4., 18.)),
                    1.,
                    INK,
                );
            }
        }
        "left" | "right" => {
            p.rect_stroke(
                egui::Rect::from_center_size(c, Vec2::new(15., 13.)),
                1.,
                stroke,
                egui::StrokeKind::Inside,
            );
            let x = if kind == "left" { -3. } else { 3. };
            p.line_segment([q(x, -6.), q(x, 6.)], stroke);
        }
        "center" => {
            p.circle_stroke(c, 6., stroke);
            for (x, y) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
                p.line_segment([q(x * 5., y * 5.), q(x * 9., y * 9.)], stroke);
            }
        }
        "plus" | "minus" => {
            p.line_segment([q(-6., 0.), q(6., 0.)], stroke);
            if kind == "plus" {
                p.line_segment([q(0., -6.), q(0., 6.)], stroke);
            }
        }
        "fit" => {
            for (x, y) in [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)] {
                p.add(egui::Shape::line(
                    vec![q(x * 3., y * 7.), q(x * 7., y * 7.), q(x * 7., y * 3.)],
                    stroke,
                ));
            }
        }
        "reset" => {
            p.add(egui::Shape::line(
                (0..21)
                    .map(|i| {
                        let a = 1.1 + i as f32 * 0.245;
                        q(6. * a.cos(), 6. * a.sin())
                    })
                    .collect(),
                stroke,
            ));
            p.add(egui::Shape::line(
                vec![q(-5., -7.), q(-6., -2.), q(-1., -2.)],
                stroke,
            ));
        }
        _ => {}
    }
    r
}
fn switch(ui: &mut egui::Ui, label: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (pill, r) = ui.allocate_exact_size(Vec2::new(35., 20.), egui::Sense::click());
            ui.painter().rect(
                pill,
                10.,
                if *value {
                    Color32::from_rgb(31, 89, 94)
                } else {
                    CONTROL
                },
                Stroke::new(
                    1_f32,
                    if r.hovered() {
                        TEAL
                    } else if *value {
                        Color32::from_rgb(55, 117, 120)
                    } else {
                        EDGE
                    },
                ),
                egui::StrokeKind::Inside,
            );
            r.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *value, label)
            });
            if r.clicked() {
                *value = !*value;
            }
            ui.painter().circle_filled(
                r.rect.center() + Vec2::new(if *value { 8. } else { -8. }, 0.),
                5.,
                if *value { TEAL } else { MUTED },
            );
        });
    });
    ui.separator();
}
fn stat(ui: &mut egui::Ui, label: &str, value: &str, unit: &str) {
    card().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        caption(ui, label);
        ui.horizontal(|ui| {
            ui.label(RichText::new(value).font(number(28.)).color(INK));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                caption(ui, unit)
            });
        });
    });
    ui.add_space(6.);
}
impl Explorer {
    pub(super) fn top(&mut self, ctx: &egui::Context) {
        let compact = ctx.screen_rect().width() < 1220.;
        if compact != self.compact {
            self.compact = compact;
            self.compact_catalog = false;
            self.compact_inspector = false;
        }
        egui::TopBottomPanel::top("header")
            .exact_height(82.)
            .frame(chrome().inner_margin(egui::Margin::symmetric(if compact { 15 } else { 23 }, 0)))
            .show(ctx, |ui| {
                let tight = ui.available_width() < 850.;
                ui.horizontal_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(40.), egui::Sense::hover());
                    ui.painter().image(
                        self.app_icon.id(),
                        r,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1., 1.)),
                        Color32::WHITE,
                    );
                    stack(
                        ui,
                        if compact { 137. } else { 146. },
                        if compact { 28. } else { 45. },
                        |ui| {
                            ui.label(RichText::new("星心说").size(21.).strong().color(INK));
                            if !compact {
                                ui.label(
                                    RichText::new("stellar frames")
                                        .size(8.)
                                        .color(MUTED),
                                );
                            }
                        },
                    );
                    ui.add_space(if compact { 6. } else { 41. });
                    let mut scene = self.scene;
                    self.open_screenshot_popup(ui, "scene");
                    let selector = egui::ComboBox::from_id_salt("scene")
                        .width(if tight { 100. } else { 128. })
                        .selected_text(
                            RichText::new(["太阳系", "银河"][scene])
                                .strong()
                                .color(TEAL),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut scene, 0, "太阳系");
                            ui.selectable_value(&mut scene, 1, "银河");
                        });
                    selector.response.on_hover_text("切换星系");
                    if scene != self.scene {
                        self.switch_scene(scene);
                    }
                    rule(ui);
                    if ui.available_width() > 415. {
                        caption(ui, "参考原点");
                    }
                    let mut origin = self.s().origin;
                    self.open_screenshot_popup(ui, "reference");
                    egui::ComboBox::from_id_salt("reference")
                        .width(if tight {
                            120.
                        } else if compact {
                            155.
                        } else {
                            212.
                        })
                        .selected_text(
                            RichText::new(format!("⊙  {}", name(&self.bodies, origin)))
                                .strong()
                                .color(TEAL),
                        )
                        .height(460.)
                        .show_ui(ui, |ui| {
                            ui.spacing_mut().interact_size.y = 25.;
                            ui.spacing_mut().item_spacing.y = 4.;
                            ui.label(RichText::new("选择参考原点").strong().color(INK));
                            caption(ui, "切换原点只改变坐标参考系与初始取景");
                            ui.separator();
                            ui.selectable_value(&mut origin, GALAXY, "银河中心");
                            for i in self.catalog_ids(false) {
                                let b = &self.bodies[i];
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("•").color(view::color(b.color)));
                                    ui.selectable_value(&mut origin, i, &b.name);
                                });
                            }
                        });
                    if origin != self.s().origin {
                        self.set_origin(origin);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("•••", |ui| {
                            if ui.button("回到参考原点").clicked() {
                                self.focus(self.s().origin);
                                ui.close_menu();
                            }
                            if ui.button("重置视角").clicked() {
                                self.reset_camera();
                                ui.close_menu();
                            }
                            ui.separator();
                            ui.checkbox(&mut self.show_grid, "网格");
                            ui.checkbox(&mut self.show_axes, "坐标轴");
                            ui.checkbox(&mut self.show_labels, "天体名称");
                            ui.checkbox(&mut self.show_tracks, "显示轨迹");
                            if self.compact {
                                ui.menu_button("教学引导", |ui| self.guide_menu(ui));
                            }
                            ui.separator();
                            if ui.button("模型与素材说明").clicked() {
                                self.help = true;
                                ui.close_menu();
                            }
                            caption(ui, concat!("版本 ", env!("CARGO_PKG_VERSION")));
                        })
                        .response
                        .on_hover_text("更多");
                        let right = if compact {
                            self.compact_inspector
                        } else {
                            self.show_inspector
                        };
                        if icon(ui, "right", "显示或收起天体详情", right, 38.).clicked() {
                            if compact {
                                self.compact_inspector = !right;
                                self.compact_catalog = false;
                            } else {
                                self.show_inspector = !right;
                            }
                        }
                        let left = if compact {
                            self.compact_catalog
                        } else {
                            self.show_catalog
                        };
                        if icon(ui, "left", "显示或收起天体目录", left, 38.).clicked() {
                            if compact {
                                self.compact_catalog = !left;
                                self.compact_inspector = false;
                            } else {
                                self.show_catalog = !left;
                            }
                        }
                        if !compact {
                            ui.menu_button("教学引导", |ui| self.guide_menu(ui));
                        }
                    });
                });
            });
    }
    fn open_screenshot_popup(&self, ui: &egui::Ui, name: &str) {
        if self.screenshot.is_some() && self.screenshot_popup == Some(name) && self.viewport_sized {
            let popup = ui.make_persistent_id(egui::Id::new(name)).with("popup");
            ui.memory_mut(|m| m.open_popup(popup));
        }
    }
    fn guide_menu(&mut self, ui: &mut egui::Ui) {
        for (i, t) in ["太阳与地球", "地球与月球", "太阳与银河"]
            .iter()
            .enumerate()
        {
            if ui.button(*t).clicked() {
                self.guide(i);
                ui.close_menu();
            }
        }
    }
    fn catalog_ids(&self, filtered: bool) -> Vec<usize> {
        self.bodies
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                (!filtered || b.name.contains(self.search.trim()))
                    && (self.scene == 1 || b.kind != "教学示意对象" || !filtered)
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub(super) fn left(&mut self, ctx: &egui::Context) {
        if !(if self.compact {
            self.compact_catalog
        } else {
            self.show_catalog
        }) {
            return;
        }
        egui::SidePanel::left("objects")
            .exact_width(262.)
            .resizable(false)
            .frame(chrome().inner_margin(egui::Margin::symmetric(18, 17)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("天体目录").size(21.).strong().color(INK));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        caption(
                            ui,
                            if self.scene == 0 {
                                "太阳系"
                            } else {
                                "银河"
                            },
                        )
                    });
                });
                ui.add_space(7.);
                ui.add_sized(
                    [ui.available_width(), 36.],
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("搜索天体")
                        .margin(egui::Margin::symmetric(11, 7)),
                );
                egui::ComboBox::from_id_salt("catalog_track_menu")
                    .width(ui.available_width())
                    .selected_text("轨迹选择")
                    .show_ui(ui, |ui| {
                        if ui.button("显示场景轨迹").clicked() {
                            let galaxy = self.scene == 1;
                            self.sm().trails = self
                                .bodies
                                .iter()
                                .map(|b| {
                                    if galaxy {
                                        b.kind == "教学示意对象" || b.name == "太阳"
                                    } else {
                                        b.kind != "教学示意对象"
                                    }
                                })
                                .collect();
                            self.show_tracks = true;
                            ui.memory_mut(|m| m.close_popup());
                        }
                        if ui.button("隐藏全部轨迹").clicked() {
                            self.sm().trails.fill(false);
                            ui.memory_mut(|m| m.close_popup());
                        }
                    });
                ui.add_space(5.);
                let ids = self.catalog_ids(true);
                let max = (ui.available_height() - 36.).max(0.);
                egui::ScrollArea::vertical()
                    .id_salt("catalog_scroll")
                    .max_height(max)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut any = false;
                        if self.scene == 1 && "银河模型中心".contains(self.search.trim()) {
                            any = true;
                            if ui
                                .selectable_label(
                                    self.s().selected == GALAXY,
                                    "银河中心 · 参考预设",
                                )
                                .clicked()
                            {
                                self.sm().selected = GALAXY;
                            }
                        }
                        for kind in ["恒星", "行星", "彗星", "小行星", "矮行星", "卫星", "教学示意对象", "性能测试对象"]
                        {
                            let group: Vec<_> = ids
                                .iter()
                                .copied()
                                .filter(|&i| self.bodies[i].kind == kind)
                                .collect();
                            if group.is_empty() {
                                continue;
                            }
                            any = true;
                            ui.add_space(7.);
                            ui.horizontal(|ui| {
                                caption(ui, kind);
                                let (line, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width().max(0.), 1.),
                                    egui::Sense::hover(),
                                );
                                ui.painter().line_segment(
                                    [line.left_center(), line.right_center()],
                                    Stroke::new(1_f32, EDGE),
                                );
                            });
                            for i in group {
                                let selected = self.s().selected == i;
                                let origin = self.s().origin == i;
                                let c = view::color(self.bodies[i].color);
                                let (row, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 34.),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect(
                                    row,
                                    7.,
                                    if selected {
                                        Color32::from_rgb(24, 44, 61)
                                    } else {
                                        PANEL
                                    },
                                    if selected {
                                        Stroke::new(1_f32, EDGE)
                                    } else {
                                        Stroke::NONE
                                    },
                                    egui::StrokeKind::Inside,
                                );
                                if selected {
                                    ui.painter().line_segment(
                                        [
                                            row.left_top() + Vec2::new(2., 7.),
                                            row.left_bottom() + Vec2::new(2., -7.),
                                        ],
                                        Stroke::new(2_f32, c),
                                    );
                                }
                                ui.painter().circle_filled(
                                    row.left_center() + Vec2::new(12., 0.),
                                    4.,
                                    c,
                                );
                                let hit =
                                    egui::Rect::from_min_max(row.min, row.max - Vec2::new(31., 0.));
                                let select = ui.interact(
                                    hit,
                                    ui.id().with(("select-body", i)),
                                    egui::Sense::click(),
                                );
                                let label = &self.bodies[i].name;
                                select.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::WidgetType::SelectableLabel,
                                        true,
                                        selected,
                                        label,
                                    )
                                });
                                ui.painter().text(
                                    row.left_center() + Vec2::new(26., 0.),
                                    egui::Align2::LEFT_CENTER,
                                    label,
                                    egui::FontId::proportional(14.),
                                    if selected || select.hovered() {
                                        INK
                                    } else {
                                        MUTED
                                    },
                                );
                                if origin {
                                    let badge = egui::Rect::from_center_size(
                                        row.right_center() + Vec2::new(-57., 0.),
                                        Vec2::new(42., 22.),
                                    );
                                    ui.painter().rect_filled(
                                        badge,
                                        5.,
                                        Color32::from_rgb(23, 52, 62),
                                    );
                                    ui.painter().text(
                                        badge.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "原点",
                                        egui::FontId::proportional(11.),
                                        TEAL,
                                    );
                                }
                                let enabled = self.s().trails[i];
                                let target = egui::Rect::from_center_size(
                                    row.right_center() + Vec2::new(-16., 0.),
                                    Vec2::splat(28.),
                                );
                                let check = ui
                                    .interact(
                                        target,
                                        ui.id().with(("track-body", i)),
                                        egui::Sense::click(),
                                    )
                                    .on_hover_text("显示该天体的轨迹");
                                check.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::WidgetType::Checkbox,
                                        true,
                                        enabled,
                                        "显示该天体的轨迹",
                                    )
                                });
                                let box_rect =
                                    egui::Rect::from_center_size(target.center(), Vec2::splat(16.));
                                ui.painter().rect(
                                    box_rect,
                                    3.,
                                    if enabled {
                                        Color32::from_rgb(32, 78, 87)
                                    } else {
                                        PANEL
                                    },
                                    Stroke::new(
                                        1_f32,
                                        if check.hovered() {
                                            TEAL
                                        } else {
                                            Color32::from_rgb(57, 81, 104)
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                if enabled {
                                    let c = target.center();
                                    ui.painter().add(egui::Shape::line(
                                        vec![
                                            c + Vec2::new(-4., 0.),
                                            c + Vec2::new(-1., 3.),
                                            c + Vec2::new(4., -3.),
                                        ],
                                        Stroke::new(1.2_f32, TEAL),
                                    ));
                                }
                                if select.clicked() {
                                    self.sm().selected = i;
                                }
                                if check.clicked() {
                                    self.sm().trails[i] = !enabled;
                                }
                            }
                        }
                        if !any {
                            caption(ui, "没有匹配的天体");
                        }
                    });
                ui.separator();
                let count = if self.show_tracks {
                    self.s()
                        .trails
                        .iter()
                        .enumerate()
                        .filter(|&(i, v)| *v && (self.s().spatial() || i != self.s().origin))
                        .count()
                } else {
                    0
                };
                ui.label(
                    RichText::new(format!("•  已启用 {count} 条轨迹"))
                        .color(TEAL)
                        .size(12.),
                );
            });
    }
    pub(super) fn right(&mut self, ctx: &egui::Context) {
        if !(if self.compact {
            self.compact_inspector
        } else {
            self.show_inspector
        }) {
            return;
        }
        egui::SidePanel::right("inspector")
            .default_width(338.)
            .width_range(270.0..=410.0)
            .frame(chrome().inner_margin(egui::Margin::symmetric(19, 17)))
            .show(ctx, |ui| {
                ui.label(RichText::new("天体详情").size(21.).strong().color(INK));
                ui.add_space(8.);
                let id = self.s().selected;
                card().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(
                        RichText::new(name(&self.bodies, id))
                            .size(23.)
                            .strong()
                            .color(INK),
                    );
                    let kind = self
                        .bodies
                        .get(id)
                        .map_or("参考预设 · 非物理天体", |b| b.kind);
                    caption(
                        ui,
                        &if id == self.s().origin {
                            format!("{kind} · 当前原点")
                        } else {
                            kind.into()
                        },
                    );
                    if let Some(body) = self.bodies.get(id) {
                        let texture = self.textures.get(ctx, &body.name);
                        let height = if self.compact { 105. } else { 143. };
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), height),
                            egui::Sense::hover(),
                        );
                        let mut cam = Camera::new(false);
                        cam.pitch = 0.18;
                        cam.yaw = 0.8;
                        view::sphere(
                            &ui.painter_at(rect),
                            rect.center(),
                            height * 0.47,
                            body,
                            self.s().time,
                            &cam,
                            texture,
                        );
                        ui.interact(rect, ui.id().with("texture-caption"), egui::Sense::hover())
                            .on_hover_text(if body.name == "金星" {
                                "雷达表面合成图 · 非可见光云层"
                            } else if texture.is_some() {
                                "2K 影像纹理 · Solar System Scope"
                            } else {
                                "暂无影像纹理 · 示意外观"
                            });
                    }
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized(
                                [(ui.available_width() - 95.).max(80.), 35.],
                                egui::Button::new("放大观察"),
                            )
                            .clicked()
                        {
                            self.near_selected();
                        }
                        egui::ComboBox::from_id_salt("body_actions")
                            .width(82.)
                            .selected_text("操作")
                            .show_ui(ui, |ui| {
                                if ui
                                    .add_enabled(
                                        id != self.s().origin,
                                        egui::Button::new("设为参考原点"),
                                    )
                                    .clicked()
                                {
                                    self.set_origin(id);
                                    ui.memory_mut(|m| m.close_popup());
                                }
                                if ui.button("仅跟随镜头").clicked() {
                                    self.focus(id);
                                    ui.memory_mut(|m| m.close_popup());
                                }
                            });
                    });
                });
                ui.add_space(9.);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 2. * ui.spacing().item_spacing.x) / 3.;
                    for (idx, title) in ["天体详情", "天体数据", "显示"].into_iter().enumerate()
                    {
                        let active = idx == self.inspector_tab;
                        let r = ui.add_sized(
                            [w, 35.],
                            egui::Button::new(RichText::new(title).color(if active {
                                TEAL
                            } else {
                                MUTED
                            }))
                            .frame(false),
                        );
                        if active {
                            ui.painter().line_segment(
                                [r.rect.left_bottom(), r.rect.right_bottom()],
                                Stroke::new(2_f32, TEAL),
                            );
                        }
                        if r.clicked() {
                            self.inspector_tab = idx;
                        }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt(("inspector_content", self.inspector_tab))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.inspector_tab {
                        0 => self.body_description(ui, id),
                        1 => self.data_panel(ui, id),
                        _ => self.display_panel(ui, ctx),
                    });
            });
    }
    fn body_description(&mut self, ui: &mut egui::Ui, id: usize) {
        section(ui, "天体概况");
        if let Some(body) = self.bodies.get(id) {
            let (description, source) = crate::body_info::overview(&body.name);
            ui.label(RichText::new(description).size(14.).color(INK));
            ui.add_space(10.);
            if body.kind != "教学示意对象" && body.kind != "性能测试对象" {
                metric(ui, "模型半径", format!("{:.1} km", body.radius_km));
                metric(ui, "公转周期", duration(body.orbit.period));
                metric(
                    ui,
                    "模型母天体",
                    body.parent
                        .map_or_else(|| "银河模型中心".into(), |id| name(&self.bodies, id).into()),
                );
            }
            if let Some(url) = source {
                ui.hyperlink_to("资料来源：NASA Science", url);
            }
            let origin = self.s().origin;
            let period = body.orbit.period;
            if body.parent.unwrap_or(GALAXY) == origin
                && id != origin
                && !self.s().spatial()
                && self.s().window < period
            {
                ui.add_space(8.);
                caption(ui, "当前历史时长不足一个公转周期。");
                if ui
                    .button(format!("显示一周 · {}", duration(period)))
                    .clicked()
                {
                    let s = self.sm();
                    s.window = period.min(MAX_HISTORY);
                    if s.live {
                        s.tail_window = s.window;
                    } else {
                        s.history_window = s.window;
                    }
                    s.trails[id] = true;
                    self.show_tracks = true;
                    self.request_history(self.trajectory_key());
                    if self.canvas_rect.is_positive() {
                        self.fit_history(self.canvas_rect);
                    }
                }
            } else if !self.s().spatial()
                && id != origin
                && body.parent.is_some()
                && self
                    .bodies
                    .get(origin)
                    .is_some_and(|o| o.parent == body.parent)
            {
                caption(
                    ui,
                    "这是两个绕行天体之间的相对轨迹。延长时间可观察更多回环，首尾通常不会重合。",
                );
            }
        } else {
            ui.label("银河中心在程序中是一个参考原点，用于观察太阳和示踪星相对银河的运动。它不是一颗星球。");
        }
    }
    fn data_panel(&mut self, ui: &mut egui::Ui, id: usize) {
        let state = relative(&self.bodies, id, self.s().origin, self.s().time);
        ui.label(
            RichText::new(format!("相对 {}", name(&self.bodies, self.s().origin)))
                .strong()
                .color(TEAL),
        );
        let distance = distance_text(state.p.norm());
        let (value, unit) = distance.split_once(' ').unwrap_or((&distance, ""));
        stat(ui, "相对距离", value, unit);
        stat(
            ui,
            "相对速度",
            &format!("{:.3}", state.v.norm() * AU_KM / 86400.),
            "km/s",
        );
        if let Some(b) = self.bodies.get(id) {
            metric(ui, "自转周期", duration(b.spin.abs()));
            if b.spin < 0. {
                caption(ui, "自转方向：逆向");
            }
            metric(ui, "公转周期", duration(b.orbit.period));
            if matches!(b.kind, "彗星" | "小行星" | "矮行星") {
                metric(ui, "轨道偏心率", format!("{:.4}", b.orbit.e));
                metric(ui, "轨道倾角（黄道）", format!("{:.2}°", b.orbit.inclination.to_degrees()));
                metric(ui, "近日距", distance_text(b.orbit.a * (1. - b.orbit.e)));
                metric(ui, "远日距", distance_text(b.orbit.a * (1. + b.orbit.e)));
            }
            metric(
                ui,
                "模型母天体",
                b.parent
                    .map_or_else(|| "银河模型中心".into(), |p| name(&self.bodies, p).into()),
            );
        }
        egui::CollapsingHeader::new("相对坐标及数据来源").show(ui, |ui| {
            for (axis, value) in [("X", state.p.0), ("Y", state.p.1), ("Z", state.p.2)] {
                ui.label(RichText::new(format!("{axis}  {value:.9} AU")).font(number(14.)));
            }
            if let Some(b) = self.bodies.get(id) {
                caption(ui, b.source);
            }
        });
        switch(ui, "相对速度箭头", &mut self.show_velocity);
        if self.show_velocity {
            ui.add(
                egui::Slider::new(&mut self.velocity_scale, 0.1..=5.)
                    .logarithmic(true)
                    .text("箭头缩放"),
            );
            caption(ui, "箭头采用独立比例，不适用距离标尺。");
        }
    }
    fn track_panel(&mut self, ui: &mut egui::Ui, id: usize) {
        section(ui, "轨迹控制");
        switch(ui, "显示轨迹", &mut self.show_tracks);
        if let Some(value) = self.sm().trails.get_mut(id) {
            switch(ui, "当前所选对象", value);
        }
        section(ui, "尾迹 / 相对历史长度");
        let mut window = self.s().window;
        if ui
            .add(
                egui::DragValue::new(&mut window)
                    .speed(1.)
                    .range(0.001..=1e9 * YEAR)
                    .suffix(" 天"),
            )
            .on_hover_text("自定义历史窗口；双击输入数值")
            .changed()
        {
            self.sm().window = window;
        }
        section(ui, "采样上限");
        egui::ComboBox::from_id_salt("sampling_budget")
            .selected_text(format!("{} 点 / 条", self.budget))
            .show_ui(ui, |ui| {
                for n in [4096, 8192, 16384, 32768] {
                    ui.selectable_value(&mut self.budget, n, format!("{n} 点"));
                }
            });
        if let Some(batch) = &self.batch {
            let relevant = |t: &&Track| self.s().trails[t.id];
            let dots = batch
                .tracks
                .iter()
                .filter(relevant)
                .filter(|t| !t.connectable)
                .count();
            let limited = batch
                .tracks
                .iter()
                .filter(relevant)
                .filter(|t| t.limited)
                .count();
            metric(
                ui,
                "采样点数",
                batch
                    .tracks
                    .iter()
                    .map(|t| t.points.len() + t.recent.as_ref().map_or(0, |(_, r)| r.points.len()))
                    .sum::<usize>()
                    .to_string(),
            );
            if dots > 0 || limited > 0 {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(57, 43, 32))
                    .stroke(Stroke::new(1_f32, Color32::from_rgb(110, 78, 46)))
                    .inner_margin(10)
                    .corner_radius(8)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(if dots > 0 {
                                format!("长时段概览 · {dots} 条近期连线")
                            } else {
                                "部分轨迹细节受限".into()
                            })
                            .color(WARNING)
                            .strong(),
                        );
                        caption(ui, "较早采样仅作概览；缩短时间窗可查看更多连续细节。");
                    });
                let recommended = batch
                    .tracks
                    .iter()
                    .filter(relevant)
                    .filter(|t| t.limited)
                    .map(|t| t.recommended_window)
                    .fold(self.s().window, f64::min)
                    .max(0.001);
                if ui
                    .button(format!("调整为 {}", duration(recommended)))
                    .clicked()
                {
                    self.sm().window = recommended;
                }
            }
        }
        caption(ui, "暗 → 亮为旧 → 新。轨迹只覆盖滑条所选的历史区间。");
    }
    fn display_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        switch(ui, "XY 平面网格", &mut self.show_grid);
        switch(ui, "固定方向坐标轴", &mut self.show_axes);
        switch(ui, "参考原点标记", &mut self.show_origin);
        switch(ui, "天体名称", &mut self.show_labels);
        switch(ui, "主小行星带（太阳系近景）", &mut self.show_asteroids);
        if self.s().cam.perspective {
            let previous = self.s().galactic_tracks;
            switch(ui, "3D 轨迹保留银河运动", &mut self.sm().galactic_tracks);
            if previous != self.s().galactic_tracks {
                self.sm().cam.pan = V3::default();
            }
            caption(ui, "关闭时，3D 仍可旋转观察当前参考系的相对轨迹。");
        }
        ui.add_space(8.);
        metric(ui, "界面缩放", format!("{:.0}%", self.ui_scale * 100.));
        ui.spacing_mut().slider_width = ui.available_width().max(80.);
        if ui
            .add(
                egui::Slider::new(&mut self.ui_scale, 0.65..=1.2)
                    .step_by(0.05)
                    .show_value(false),
            )
            .changed()
        {
            ctx.set_zoom_factor(self.ui_scale);
        }
        caption(ui, "65% – 120% · 尊重 Windows DPI");
        egui::CollapsingHeader::new("高级轨迹设置").show(ui, |ui| {
            self.track_panel(ui, self.s().selected);
        });
    }
    pub(super) fn bottom(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("time")
            .exact_height(102.)
            .frame(chrome().inner_margin(egui::Margin::symmetric(
                if self.compact { 14 } else { 23 },
                0,
            )))
            .show(ctx, |ui| {
                let tight = ui.available_width() < 930.;
                ui.horizontal_centered(|ui| {
                    let playing = self.s().playing;
                    if icon(
                        ui,
                        if playing { "pause" } else { "play" },
                        if playing {
                            "暂停（空格）"
                        } else {
                            "播放（空格）"
                        },
                        playing,
                        if tight { 44. } else { 54. },
                    )
                    .clicked()
                    {
                        self.sm().playing = !playing;
                    }
                    if !tight {
                        stack(ui, 68., 51., |ui| {
                            ui.label(
                                RichText::new(if playing { "播放中" } else { "已暂停" })
                                    .strong()
                                    .color(INK),
                            );
                            caption(ui, "空格键");
                        });
                    }
                    rule(ui);
                    stack(
                        ui,
                        if tight {
                            158.
                        } else if self.compact {
                            184.
                        } else {
                            204.
                        },
                        56.,
                        |ui| {
                            caption(ui, "轨迹模式");
                            ui.horizontal(|ui| {
                                let width = if tight {
                                    75.
                                } else if self.compact {
                                    88.
                                } else {
                                    98.
                                };
                                let full = segment(ui, "历史轨迹", !self.s().live, width)
                                    .on_hover_text("显示滑条指定的实际历史区间；不补造闭合线");
                                self.mode_rects[0] = full.rect;
                                if full.clicked() {
                                    self.start_full();
                                }
                                let live = segment(ui, "实时尾迹", self.s().live, width)
                                    .on_hover_text("只保留当前模型时刻之前指定长度的尾迹");
                                self.mode_rects[1] = live.rect;
                                if live.clicked() {
                                    self.start_live();
                                }
                            });
                        },
                    );
                    stack(
                        ui,
                        if tight {
                            78.
                        } else if self.compact {
                            90.
                        } else {
                            124.
                        },
                        56.,
                        |ui| {
                            caption(ui, "每秒推进");
                            let mut speed = self.s().speed;
                            egui::ComboBox::from_id_salt("speed")
                                .width(if tight {
                                    78.
                                } else if self.compact {
                                    90.
                                } else {
                                    124.
                                })
                                .selected_text(duration(speed))
                                .show_ui(ui, |ui| {
                                    for v in if self.scene == 0 {
                                        vec![1. / 86400., 1. / 24., 1., 7., 30., YEAR]
                                    } else {
                                        vec![1., 1e4 * YEAR, 1e5 * YEAR, 1e6 * YEAR]
                                    } {
                                        ui.selectable_value(
                                            &mut speed,
                                            v,
                                            if v == 1. / 86400. {
                                                "1 秒（现实速率）".into()
                                            } else {
                                                duration(v)
                                            },
                                        );
                                    }
                                });
                            self.sm().speed = speed;
                        },
                    );
                    self.history_slider(
                        ui,
                        if tight {
                            158.
                        } else if self.compact {
                            220.
                        } else {
                            315.
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(
                                if tight {
                                    125.
                                } else if self.compact {
                                    175.
                                } else {
                                    250.
                                },
                                55.,
                            ),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                caption(ui, "模型时间");
                                let (factor, unit) = if self.scene == 1 {
                                    (YEAR, "年")
                                } else {
                                    (1., "天")
                                };
                                let mut time = self.s().time / factor;
                                ui.horizontal(|ui| {
                                    ui.style_mut().override_font_id =
                                        Some(number(if self.compact { 24. } else { 30. }));
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut time)
                                                .speed(if factor == 1. { 0.25 } else { 0.01 })
                                                .min_decimals(2)
                                                .max_decimals(5),
                                        )
                                        .on_hover_text("拖动调整；单击编辑模型时间")
                                        .changed()
                                    {
                                        self.seek(time * factor);
                                    }
                                    caption(ui, unit);
                                });
                            },
                        );
                        rule(ui);
                    });
                });
            });
    }
    fn history_slider(&mut self, ui: &mut egui::Ui, width: f32) -> egui::Response {
        let baseline = history_slider_baseline(self.scene == 1);
        ui.allocate_ui_with_layout(
            Vec2::new(width, 56.),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let s = self.sm();
                while s.slider_max <= s.window && s.slider_max < MAX_HISTORY {
                    s.slider_max = (s.slider_max * 10.).min(MAX_HISTORY);
                    if s.slider_max >= MAX_HISTORY {
                        break;
                    }
                }
                ui.horizontal(|ui| {
                    caption(ui, "轨迹长度");
                    ui.label(RichText::new(duration(s.window)).color(TEAL));
                });
                let mut ratio = (s.window / s.slider_max).min(1.);
                let held = ui.input(|i| i.pointer.primary_down());
                ui.spacing_mut().slider_width = (width - 8.).max(80.);
                let slider = ui
                    .add_enabled(
                        !s.slider_latched || !held,
                        egui::Slider::new(&mut ratio, 0.0..=1.0)
                            .show_value(false)
                            .smart_aim(false),
                    )
                    .on_hover_text(format!(
                        "当前上限 {}。右端扩容十倍，拖到 0 恢复初始量程。",
                        duration(s.slider_max)
                    ));
                if slider.changed() && !s.slider_latched {
                    let (window, max) = if ratio <= 0. {
                        (0., baseline)
                    } else {
                        history_slider_end((ratio * s.slider_max).max(0.001), s.slider_max)
                    };
                    s.slider_latched = max != s.slider_max && held;
                    s.slider_max = max;
                    s.window = window;
                    if s.live {
                        s.tail_window = window;
                    } else {
                        s.history_window = window;
                    }
                    ui.ctx().request_repaint();
                }
                if !held {
                    if s.slider_latched {
                        ui.ctx().request_repaint();
                    }
                    s.slider_latched = false;
                }
                slider
            },
        )
        .inner
    }
    pub(super) fn viewport_hud(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let s = self.s();
        let insufficient = self.show_tracks
            && self.batch.as_ref().is_some_and(|batch| {
                batch
                    .tracks
                    .iter()
                    .any(|track| s.trails[track.id] && !track.connectable)
            });
        let status = if s.window == 0. {
            Some(("轨迹长度为 0 · 拖动滑条显示轨迹", MUTED))
        } else if insufficient {
            Some(("长时段概览 · 近期为连续线，较早部分仅供参考", WARNING))
        } else if !self.show_tracks {
            Some(("轨迹已隐藏", MUTED))
        } else if !s
            .trails
            .iter()
            .enumerate()
            .any(|(id, enabled)| *enabled && (s.spatial() || id != s.origin))
        {
            Some(("尚未开启天体轨迹", MUTED))
        } else if self.busy && self.batch.as_ref().is_none_or(|batch| !batch.complete) {
            Some(("轨迹正在细化…", MUTED))
        } else {
            None
        };
        let p = ui.painter_at(rect);
        if let Some((label, color)) = status {
            p.text(
                rect.left_bottom() + Vec2::new(24., -79.),
                egui::Align2::LEFT_BOTTOM,
                label,
                egui::FontId::proportional(12.),
                color,
            );
        }
        let hud_w = rect.intersect(egui::Rect::from_min_size(
            rect.right_top() + Vec2::new(-174., 26.),
            Vec2::new(152., 40.),
        ));
        {
            let ui = &mut ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("camera_top")
                    .max_rect(hud_w)
                    .layout(egui::Layout::right_to_left(egui::Align::Min)),
            );
            if icon(ui, "reset", "重置视角", false, 36.).clicked() {
                self.reset_camera();
            }
            if icon(ui, "center", "回到参考原点", false, 36.).clicked() {
                self.focus(self.s().origin);
            }
            let active = self.s().cam.perspective;
            if segment(ui, "3D", active, 46.)
                .on_hover_text(if active {
                    "退出 3D，返回原参考系的历史轨迹"
                } else {
                    "查看含银河运动的三维历史轨迹；拖动或使用方向立方体"
                })
                .clicked()
            {
                let cam = &mut self.sm().cam;
                cam.perspective = !active;
                cam.pan = V3::default();
            }
        }
        if self.s().cam.perspective {
            let cube = egui::Rect::from_min_size(
                rect.right_top() + Vec2::new(-134., 72.),
                Vec2::splat(112.),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("orientation_cube")
                    .max_rect(cube)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            view::orientation_cube(&mut child, &mut self.sm().cam);
            if self.scene == 1 {
                let button = egui::Rect::from_min_size(
                    rect.right_top() + Vec2::new(-134., 190.),
                    Vec2::new(112., 32.),
                );
                let mut controls = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("galactic_center_camera")
                        .max_rect(button)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                if controls
                    .add_sized(button.size(), egui::Button::new("定位银河中心"))
                    .on_hover_text("镜头定位到银河中心，并恢复银河总览；参考原点不变")
                    .clicked()
                {
                    self.focus_galactic_center();
                }
            }
        }
        let controls = egui::Rect::from_min_size(
            rect.right_bottom() + Vec2::new(-62., -175.),
            Vec2::new(38., 130.),
        );
        {
            let ui = &mut ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("camera_zoom")
                    .max_rect(controls)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            if icon(ui, "plus", "放大画布", false, 36.).clicked() {
                let c = &mut self.sm().cam;
                c.zoom = (c.zoom / 1.25).max(1e-7);
            }
            if icon(ui, "minus", "缩小画布", false, 36.).clicked() {
                let c = &mut self.sm().cam;
                c.zoom = (c.zoom * 1.25).min(1e11);
            }
            if icon(ui, "fit", "适合视窗：同时显示已启用的整段历史", false, 36.).clicked()
            {
                self.fit_history(rect);
            }
        }
        p.text(
            rect.left_bottom() + Vec2::new(24., -17.),
            egui::Align2::LEFT_BOTTOM,
            "拖动旋转 · 滚轮缩放 · Shift + 拖动平移",
            egui::FontId::proportional(12.),
            MUTED,
        );
        p.text(
            rect.right_bottom() + Vec2::new(-24., -17.),
            egui::Align2::RIGHT_BOTTOM,
            if self.s().cam.perspective {
                if self.s().spatial() {
                    "3D · 保留银河运动 · 标尺取焦平面"
                } else {
                    "3D · 参考系相对轨迹 · 标尺取焦平面"
                }
            } else {
                "星体尺寸已放大，中心距离按比例"
            },
            egui::FontId::proportional(12.),
            MUTED,
        );
    }
    pub(super) fn guide_panel(&mut self, ui: &mut egui::Ui) {
        self.guide_rect = None;
        let Some(id) = self.guide else { return };
        let (title,text,origins)=match id {
            0=>("01 太阳与地球","保持暂停，切换太阳和地球原点：距离不变，坐标和历史轨迹改变。播放几年，观察火星的相对回环。",[0,3]),
            1=>("02 地球与月球","切换地球和月球原点：中心保持静止，球面的标记仍随自转变化。历史轨迹使用各历史时刻的原点位置。",[3,9]),
            _=>("03 太阳与银河","切换银河模型中心与太阳原点，比较示踪星的相对运动。地月尺度远小于银河尺度，可选中后放大附近。",[GALAXY,0]),
        };
        let output = egui::Frame::NONE
            .fill(Color32::from_rgb(17, 42, 55))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(32, 75, 78)))
            .corner_radius(7)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).strong().color(TEAL));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("退出引导").clicked() {
                            self.guide = None;
                        }
                    });
                });
                ui.label(RichText::new(text).size(12.));
                ui.horizontal_wrapped(|ui| {
                    for origin in origins {
                        if ui
                            .selectable_label(
                                self.s().origin == origin,
                                format!("以{}为原点", name(&self.bodies, origin)),
                            )
                            .clicked()
                        {
                            self.set_origin(origin);
                        }
                    }
                    if ui
                        .small_button(if self.s().playing {
                            "暂停观察"
                        } else {
                            "开始观察"
                        })
                        .clicked()
                    {
                        self.sm().playing = !self.s().playing;
                    }
                });
            });
        self.guide_rect = Some(output.response.rect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slider_pointer_at_the_end_expands_only_once_per_press() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        fn frame(app: &mut Explorer, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::Rect {
            let mut hit = egui::Rect::NOTHING;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(800., 600.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        hit = app.history_slider(ui, 315.).rect;
                    });
                },
            );
            hit
        }
        let rect = frame(&mut app, &ctx, vec![]);
        let end = rect.right_center() - Vec2::new(2., 0.);
        let button = |pressed| egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(end), button(true)],
        );
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
        frame(&mut app, &ctx, vec![button(false)]);
        assert_eq!(app.s().slider_max, 100. * YEAR);
        assert_eq!(app.s().window, 10. * YEAR);
        frame(&mut app, &ctx, vec![button(true)]);
        frame(&mut app, &ctx, vec![button(false)]);
        assert_eq!(app.s().slider_max, 1000. * YEAR);
        assert_eq!(app.s().window, 100. * YEAR);
        let zero = rect.left_center() + Vec2::new(2., 0.);
        let left = |pressed| egui::Event::PointerButton {
            pos: zero,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut app,
            &ctx,
            vec![egui::Event::PointerMoved(zero), left(true)],
        );
        frame(&mut app, &ctx, vec![left(false)]);
        assert_eq!(app.s().slider_max, 10. * YEAR);
        assert_eq!(app.s().window, 0.);
        assert!(app.trajectory_key().objects.is_empty());
    }
}
