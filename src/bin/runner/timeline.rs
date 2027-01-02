// Native timeline. Measurements are in logical points at 100% scale.
struct Timeline {
    muted: std::collections::HashSet<String>,
    first: bool,
    script: bool,
    mark: Option<TextureHandle>,
    captions: bool,
    snap: bool,
    drag: Option<usize>,
    scroll: bool,
}
impl Timeline {
    fn new() -> Self {
        Self {
            muted: Default::default(),
            first: default_engine().is_none(),
            script: false,
            mark: None,
            captions: true,
            snap: false,
            drag: None,
            scroll: false,
        }
    }
    fn logo(&mut self, ui: &mut Ui, size: f32) {
        let tex = self.mark.get_or_insert_with(|| {
            ui.ctx().load_texture(
                "water",
                ColorImage::from_rgba_unmultiplied([256, 256], &icon().rgba),
                TextureOptions::LINEAR,
            )
        });
        ui.image((tex.id(), Vec2::splat(size)));
    }
}
fn default_engine() -> Option<usize> {
    load::<usize>("DefaultEngine.json").filter(|v| matches!(v, 0 | 3))
}
fn new_script() -> Project {
    let mut p = Project::default();
    let b = &mut p.blocks[0];
    if let Some(model) = default_engine() {
        b.source.model = model
    }
    if b.source.model == 3 {
        return p;
    }
    choose_available(b);
    if b.source.model == 3 && default_engine() == Some(0) {
        b.source.model = 0
    }
    p
}
fn pause_hint(ui: &mut Ui) {
    hint(
        ui,
        "Pause after",
        "Adds silence after this clip, before the next spoken clip. For example, 0.6 s leaves a short breath. Set it to 0 for no added gap. It has no effect after the final clip.",
    )
}
// Windows uses Segoe MDL2. The Mac bundle includes Material Icons.
fn glyph(code: char) -> char {
    #[cfg(windows)]
    return code;
    #[cfg(target_os = "macos")]
    match code {
        '\u{e720}' => '\u{e029}',
        '\u{e77b}' => '\u{e7fd}',
        '\u{e892}' => '\u{e045}',
        '\u{e893}' => '\u{e044}',
        '\u{e768}' => '\u{e037}',
        '\u{e769}' => '\u{e034}',
        '\u{e71a}' => '\u{e047}',
        '\u{e896}' => '\u{e2c4}',
        '\u{e710}' => '\u{e145}',
        '\u{e8c6}' => '\u{e14e}',
        '\u{e718}' => '\u{f10d}',
        '\u{e7a7}' => '\u{e166}',
        '\u{e7a6}' => '\u{e15a}',
        '\u{e74e}' => '\u{e161}',
        '\u{e8a3}' => '\u{ea10}',
        '\u{e8a4}' => '\u{e8ff}',
        '\u{e71f}' => '\u{e900}',
        '\u{e8d2}' => '\u{e8e2}',
        '\u{e76b}' => '\u{e5cb}',
        '\u{e76c}' => '\u{e5cc}',
        '\u{e72e}' => '\u{e897}',
        '\u{e785}' => '\u{e898}',
        '\u{e72c}' => '\u{e5d5}',
        '\u{e9e9}' => '\u{e429}',
        '\u{e74f}' => '\u{e04f}',
        '\u{e767}' => '\u{e050}',
        '\u{e7b3}' => '\u{e8f4}',
        _ => code,
    }
}
fn symbol(code: char, size: f32) -> RichText {
    RichText::new(glyph(code)).font(FontId::new(size, FontFamily::Name("symbols".into())))
}
fn tool(ui: &mut Ui, code: char, label: &str, on: bool) -> bool {
    let r = ui.add_sized(
        [31., 31.],
        Button::new(symbol(code, 15.).color(shade(if on { LILAC } else { INK })))
            .fill(if on {
                shade(TINT)
            } else {
                Color32::TRANSPARENT
            })
            .corner_radius(5),
    );
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
    r.on_hover_text(label).clicked()
}
fn theme_switch(ui: &mut Ui, p: &mut LayoutPrefs) {
    for (i, name) in [(2, "System"), (1, "Light"), (0, "Dark")] {
        ui.selectable_value(&mut p.theme, i, name);
    }
}
impl Runner {
    fn set_default_engine(&mut self, model: usize) {
        if let Err(e) = store("DefaultEngine.json", &model) {
            self.say(e.to_string(), true);
            return;
        }
        let single = self.p.blocks.len() == 1;
        let b = &mut self.p.blocks[0];
        if single && b.text.trim().is_empty() && b.versions.is_empty() {
            b.source = Source {
                model,
                ..Default::default()
            };
            b.blend = 0;
            b.speaker.clear();
            if model == 0 {
                choose_available(b);
                if b.source.model == 3 {
                    b.source.model = 0
                }
            }
            self.dirty = Some(Instant::now());
        }
        self.timeline.first = false;
        self.page = 0;
        self.ready = available();
        self.say("Engine saved for new projects", false);
    }
    fn onboard(&mut self, ctx: &Context) {
        CentralPanel::default().frame(Frame::new().fill(shade(BG))).show(ctx,|ui|{
 let mid=ui.max_rect().center();
 let rect=Rect::from_center_size(mid,vec2(738.,460.));
 ui.scope_builder(UiBuilder::new().max_rect(rect),|ui|{
 ui.horizontal(|ui|{self.timeline.logo(ui,37.);ui.label(title("Neupane TTS",20.));ui.with_layout(Layout::right_to_left(Align::Center),|ui|theme_switch(ui,&mut self.d.prefs));});
 ui.add_space(32.);
 ui.label(title("Choose your starting voice engine",31.));
 ui.label(sub("This sets the default for new projects. You can switch engines on any clip."));
 ui.add_space(22.);
 ui.columns(2,|cols|{
 for (col,(model,name,info,desc,ready))in cols.iter_mut().zip([
 (0,"Kokoro","54 voices   /   Voice mixing","Choose accents, blend voices and narrate with multiple speakers.",kokoro_ready()),
 (3,"Pocket TTS","Alba   /   English","Start with one English voice that runs locally on your CPU.",pocket_ready())]){
 let ink=track_color(if model==0{0}else{1});
 boxy(shade(CARD),22).stroke(Stroke::new(1f32,shade(EDGE))).show(col,|ui|{
 ui.set_width(ui.available_width());
 ui.horizontal(|ui|{ui.label(symbol(if model==0{'\u{e720}'}else{'\u{e77b}'},21.).color(ink));ui.label(title(name,23.));});
 ui.label(title(info,15.).color(ink));ui.add_space(7.);
 ui.add_sized([ui.available_width(),54.],Label::new(desc).wrap().halign(Align::Min));
 ui.add_space(8.);
 ui.label(sub(if ready{"Ready on this computer"}else if model==0{"Model and voices   ·   354 MB"}else if pocket_files(&pocket_dir()){if cfg!(windows){"CPU helper   ·   43 MB"}else{"CPU helper   ·   48 MB"}}else if cfg!(windows){"Model, Alba and CPU helper   ·   177 MB"}else{"Model, Alba and CPU helper   ·   182 MB"}));
 ui.add_space(5.);
 let action=if ready{"Use"}else{"Download"};
 if btn(ui,&format!("{action} {name}"),ui.available_width(),true,!self.busy).clicked(){
 if ready{self.set_default_engine(model)}else{self.install(if model==3{Pack::Pocket}else{Pack::Kokoro})}
 }
 });
 }
 });
 ui.add_space(9.);
 if self.busy{ui.horizontal(|ui|{if ui.button("Cancel").clicked() && let Some(c)=&self.cancel{c.store(true,Ordering::Relaxed);}ui.spinner();ui.label(sub(&self.status));});}
 else{
 if ui.link(if self.ready{"Return to editor"}else{"Open without downloading"}).clicked(){self.timeline.first=false;self.page=if self.ready{0}else{4};}
 if self.err{ui.label(&self.status);}
 }
 });
 });
    }
    fn header(&mut self, ctx: &Context) {
        TopBottomPanel::top("brand")
            .exact_height(51.)
            .frame(
                Frame::new()
                    .fill(shade(BG))
                    .inner_margin(Margin::symmetric(17, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.;
                    ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                    ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
                    ui.spacing_mut().button_padding.x = 9.;
                    self.timeline.logo(ui, 32.);
                    if ui
                        .add(Button::new(title("Neupane TTS", 18.)).frame(false))
                        .on_hover_text("Workspace settings   F1")
                        .clicked()
                    {
                        self.open_tools(3)
                    }
                    ui.add_space(14.);
                    ui.menu_button("File", |ui| {
                        if ui.button("New project").clicked() {
                            self.replace(new_script());
                            ui.close_menu()
                        }
                        if ui.button("Projects and history").clicked() {
                            self.page = 1;
                            ui.close_menu()
                        }
                        if ui.button("Save project     Ctrl+S").clicked() {
                            self.save_as();
                            ui.close_menu()
                        }
                        if ui
                            .add_enabled(!self.busy, Button::new("Import script…"))
                            .clicked()
                        {
                            ui.close_menu();
                            if let Some(path) = file_dialog().pick_file() {
                                self.submit(
                                    Task::Import(
                                        path,
                                        self.p.clone(),
                                        self.p.blocks[self.selected].clone(),
                                    ),
                                    None,
                                )
                            }
                        }
                        ui.separator();
                        self.file_tools(ui);
                    });
                    ui.menu_button("Edit", |ui| {
                        if ui.button("Undo    Ctrl+Z").clicked() {
                            self.undo(false);
                            ui.close_menu()
                        }
                        if ui.button("Redo    Ctrl+Y").clicked() {
                            self.undo(true);
                            ui.close_menu()
                        }
                        if ui.button("Find and replace").clicked() {
                            self.page = 0;
                            self.open_tools(0);
                            ui.close_menu()
                        }
                        if ui.button("Dictionary").clicked() {
                            self.page = 2;
                            ui.close_menu()
                        }
                    });
                    ui.menu_button("View", |ui| {
                        for (script, name) in [(false, "Timeline"), (true, "Script view")] {
                            if ui
                                .selectable_label(
                                    self.page == 0 && script == self.timeline.script,
                                    name,
                                )
                                .clicked()
                            {
                                self.page = 0;
                                self.timeline.script = script;
                                ui.close_menu()
                            }
                        }
                        ui.checkbox(&mut self.timeline.captions, "Caption track");
                        ui.separator();
                        ui.label(sub("Theme"));
                        ui.horizontal(|ui| theme_switch(ui, &mut self.d.prefs));
                        if ui.button("Workspace settings    F1").clicked() {
                            self.open_tools(3);
                            ui.close_menu()
                        }
                    });
                    ui.menu_button("Track", |ui| self.clip_menu(ui));
                    self.studio_tools(ui);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().button_padding.x = 7.;
                        let nav = [
                            (0, "Timeline"),
                            (5, "Voices"),
                            (6, "Captions"),
                            (7, "Audio"),
                            (1, "Projects"),
                            (3, "Batch"),
                            (4, "Engine"),
                        ];
                        if self.d.prefs.collapsed || ui.available_width() < 532. {
                            ui.menu_button("Navigate", |ui| {
                                for (i, name) in nav {
                                    if ui.selectable_label(self.page == i, name).clicked() {
                                        self.page = i;
                                        if i == 0 {
                                            self.timeline.script = false
                                        }
                                        ui.close_menu()
                                    }
                                }
                            });
                            if self.page != 0 || self.timeline.script {
                                if ui.link("Timeline").clicked() {
                                    self.page = 0;
                                    self.timeline.script = false
                                }
                            }
                        } else {
                            for (i, name) in nav.into_iter().rev() {
                                if ui
                                    .selectable_label(
                                        self.page == i && !(i == 0 && self.timeline.script),
                                        name,
                                    )
                                    .clicked()
                                {
                                    self.page = i;
                                    if i == 0 {
                                        self.timeline.script = false
                                    }
                                }
                            }
                        }
                    });
                });
            });
    }
    fn clip_menu(&mut self, ui: &mut Ui) {
        for (name, op) in [
            ("Add clip", "add"),
            ("Split at cursor    Ctrl+B", "cursor"),
            ("Split paragraphs", "split"),
            ("Insert at cursor", "insert"),
            ("Duplicate", "copy"),
            ("Merge with next", "merge"),
            ("Move up", "up"),
            ("Move down", "down"),
            ("Compare takes", "takes"),
            ("Delete", "delete"),
        ] {
            if ui.button(name).clicked() {
                self.page = 0;
                self.change(self.selected, op);
                self.timeline.scroll = true;
                ui.close_menu()
            }
        }
    }

    fn select_clip(&mut self, i: usize) {
        if i != self.selected {
            self.selection.clear();
            self.w.cursor = 0;
            self.selected = i;
            self.scroll_to = true
        }
    }
    fn arrange(&mut self, ui: &mut Ui) {
        let r = ui.available_rect_before_wrap();
        let w = r.width();
        let h = r.height();
        let bar = Rect::from_min_size(r.min, vec2(w, 65.));
        ui.painter().rect_filled(bar, 0, shade(CARD));
        ui.scope_builder(
            UiBuilder::new().max_rect(bar.shrink2(vec2(21., 0.))),
            |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    ui.add_sized(
                        [w * 0.275, 37.],
                        TextEdit::singleline(&mut self.p.title)
                            .hint_text("Untitled narration")
                            .frame(false)
                            .font(font(22.)),
                    );
                    let t = self.take.clone();
                    let seconds = t.as_ref().map_or(0., |v| v.seconds());
                    if tool(ui, '\u{e892}', "Back 5 seconds", false) {
                        self.seek_by(-5.)
                    }
                    let playing = self.playing();
                    let can_listen = self.d.monitor.is_some() || t.is_some();
                    let label = self.playback_label();
                    let r = ui.add_enabled(
                        can_listen,
                        Button::new(
                            symbol(if playing { '\u{e769}' } else { '\u{e768}' }, 19.)
                                .color(shade(DARK)),
                        )
                        .min_size(Vec2::splat(41.))
                        .corner_radius(8)
                        .fill(shade(LILAC)),
                    );
                    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, can_listen, label));
                    if r.on_hover_text(format!("{label}   Ctrl+Space")).clicked() {
                        self.toggle_playback();
                    }
                    if tool(ui, '\u{e893}', "Forward 5 seconds", false) {
                        self.seek_by(5.)
                    }
                    if tool(ui, '\u{e71a}', "Stop and rewind", false) {
                        self.stop_all();
                        self.pos = 0.;
                    }
                    ui.add_space(6.);
                    if let Some(live) = &self.d.monitor {
                        ui.label(title(live.label(), 16.));
                    } else {
                        ui.label(
                            RichText::new(timecode(self.pos))
                                .monospace()
                                .size(19.)
                                .color(shade(LILAC)),
                        );
                        ui.label(sub(format!("/  {}", clock(seconds))));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if action_icon(
                            ui,
                            "Export",
                            '\u{e896}',
                            97.,
                            t.is_some() && !self.busy,
                            false,
                        )
                        .clicked()
                        {
                            self.export(&self.format.clone())
                        }
                        ComboBox::from_id_salt("timeline-format")
                            .width(74.)
                            .selected_text(self.format.to_uppercase())
                            .show_ui(ui, |ui| {
                                for name in ["wav", "mp3", "flac", "srt", "vtt", "json"] {
                                    ui.selectable_value(
                                        &mut self.format,
                                        name.into(),
                                        name.to_uppercase(),
                                    );
                                }
                            });
                        if btn(
                            ui,
                            if !self.ready { "Setup" } else { "Generate all" },
                            119.,
                            true,
                            !self.busy
                                && (!self.ready
                                    || self.p.blocks.iter().any(|b| !b.text.trim().is_empty())),
                        )
                        .on_hover_text(if self.ready {
                            "Generate full narration   Ctrl+Enter"
                        } else {
                            "Open engine downloads"
                        })
                        .clicked()
                        {
                            self.render(false, false, None)
                        }
                    });
                });
            },
        );
        let toolbar = Rect::from_min_size(r.min + vec2(16., 65.), vec2(w - 32., 48.));
        ui.scope_builder(UiBuilder::new().max_rect(toolbar), |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                if tool(ui, '\u{e710}', "Add clip", false) {
                    self.change(self.selected, "add");
                    self.timeline.scroll = true
                }
                if tool(ui, '\u{e8c6}', "Split at the text cursor   Ctrl+B", false) {
                    self.change(self.selected, "cursor")
                }
                if tool(
                    ui,
                    '\u{e718}',
                    "Snap playhead to nearest clip boundary",
                    self.timeline.snap,
                ) {
                    self.timeline.snap = !self.timeline.snap
                }
                ui.separator();
                if tool(ui, '\u{e7a7}', "Undo", false) {
                    self.undo(false)
                }
                if tool(ui, '\u{e7a6}', "Redo", false) {
                    self.undo(true)
                }
                if tool(ui, '\u{e74e}', "Save project", false) {
                    self.save_as()
                }
                ui.separator();
                if ui
                    .button("Script view")
                    .on_hover_text("Edit and reorder all blocks")
                    .clicked()
                {
                    self.timeline.script = true;
                    self.scroll_to = true
                }
                ui.separator();
                self.live_toggle(ui);
                if self.preview {
                    if self.w.full.is_some() && ui.link("Full track").clicked() {
                        self.stop();
                        self.take = self.w.full.clone();
                        self.pos = 0.;
                        self.preview = false;
                        self.d.reset_audio()
                    } else {
                        ui.label(sub("Preview"));
                    }
                } else if w >= 1000.
                    && self
                        .w
                        .full
                        .as_ref()
                        .is_none_or(|t| !self.p.speech_eq(&t.project))
                {
                    ui.label(sub("Estimated timing"));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tool(ui, '\u{e8a3}', "Fit timeline", false) {
                        self.d.zoom = 1.
                    }
                    if tool(ui, '\u{e8a4}', "Zoom in", false) {
                        self.d.zoom = (self.d.zoom * 1.5).min(12.);
                        self.timeline.scroll = true
                    }
                    ui.spacing_mut().slider_width = 100.;
                    ui.spacing_mut().interact_size.y = 17.;
                    if ui
                        .add(Slider::new(&mut self.d.zoom, 1.0..=12.).show_value(false))
                        .on_hover_text("Timeline zoom")
                        .changed()
                    {
                        self.timeline.scroll = true
                    }
                    if tool(ui, '\u{e71f}', "Zoom out", false) {
                        self.d.zoom = (self.d.zoom / 1.5).max(1.);
                        self.timeline.scroll = true
                    }
                });
            });
        });
        let track_h = ((h - 128.) * 0.49).clamp(158., (h - 318.).max(158.));
        let tr = Rect::from_min_size(r.min + vec2(0., 113.), vec2(w, track_h));
        self.tracks(ui, tr);
        let base = tr.bottom() + 15.;
        let rh = (r.bottom() - base - 4.).max(176.);
        let right = self.d.prefs.side.clamp(300., w * 0.46);
        let grip = Rect::from_min_size(pos2(r.right() - right - 32., base), vec2(14., rh));
        let drag = ui
            .interact(grip, Id::new("track divider"), Sense::drag())
            .on_hover_cursor(CursorIcon::ResizeHorizontal);
        if drag.dragged() {
            self.d.prefs.side = (right - drag.drag_delta().x).clamp(300., w * 0.46)
        }
        let left = Rect::from_min_size(pos2(r.left() + 18., base), vec2(w - right - 50., rh));
        let side = Rect::from_min_size(pos2(grip.right(), base), vec2(right, rh));
        for area in [left, side] {
            ui.painter().rect_filled(area, 9, shade(CARD));
        }
        self.script_card(ui, left.shrink2(vec2(17., 12.)));
        self.settings_card(ui, side.shrink2(vec2(15., 10.)));
    }
    fn script_card(&mut self, ui: &mut Ui, r: Rect) {
        let i = self.selected;
        let count = self.p.blocks.len();
        let locked = self.p.blocks[i].locked;
        ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
            ui.set_clip_rect(r.expand(2.));
            ui.horizontal(|ui| {
                ui.label(symbol('\u{e8d2}', 16.).color(shade(SUB)));
                ui.label(title("Script", 17.));
                if tool(ui, '\u{e76b}', "Previous clip", false) {
                    self.select_clip(i.saturating_sub(1));
                    self.timeline.scroll = true
                }
                ui.label(sub(format!("{:02}  /  {:02}", i + 1, count)));
                if tool(ui, '\u{e76c}', "Next clip", false) {
                    self.select_clip((i + 1).min(count - 1));
                    self.timeline.scroll = true
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.menu_button("More", |ui| self.clip_menu(ui));
                    if tool(
                        ui,
                        if locked { '\u{e72e}' } else { '\u{e785}' },
                        if locked {
                            "Unlock take"
                        } else {
                            "Approve current take"
                        },
                        locked,
                    ) {
                        let b = &mut self.p.blocks[i];
                        if locked
                            || b.version()
                                .is_some_and(|v| b.matches(v, &self.p.dictionary))
                        {
                            b.locked = !locked
                        } else {
                            self.say("Render the clip before approving its audio.", true)
                        }
                    }
                });
            });
            let i = self.selected;
            let edit = Rect::from_min_max(
                r.left_top() + vec2(0., 39.),
                r.right_bottom() - vec2(0., 48.),
            );
            ui.scope_builder(UiBuilder::new().max_rect(edit), |ui| {
                ui.set_clip_rect(edit);
                ScrollArea::vertical()
                    .id_salt(("script", i, self.rev))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let b = &mut self.p.blocks[i];
                        let split = b.text.is_empty() && count == 1;
                        let out = TextEdit::multiline(&mut b.text)
                            .id_salt(("line", b.id.clone(), self.rev))
                            .desired_width(f32::INFINITY)
                            .desired_rows(4)
                            .interactive(!b.locked)
                            .font(FontId::proportional(self.d.prefs.size + 2.))
                            .frame(false)
                            .hint_text(
                                RichText::new("Write or paste narration here…\nSeparate clips with a blank line.").color(shade(SUB)),
                            )
                            .show(ui);
                        out.response.widget_info(|| {
                            WidgetInfo::labeled(
                                WidgetType::TextEdit,
                                !b.locked,
                                format!("Narration clip {}", i + 1),
                            )
                        });
                        if out.response.has_focus()
                            && let Some(range) = out.cursor_range
                        {
                            self.w.cursor = range.primary.ccursor.index;
                            let [a, z] = range.sorted_cursors();
                            self.selection = b
                                .text
                                .chars()
                                .skip(a.ccursor.index)
                                .take(z.ccursor.index - a.ccursor.index)
                                .collect()
                        }
                        if split
                            && out.response.changed()
                            && b.text.replace("\r\n", "\n").contains("\n\n")
                            && ui.input(|i| {
                                i.events.iter().any(|e| matches!(e, EventInput::Paste(_)))
                            })
                        {
                            self.change(i, "split")
                        }
                    });
            });
            ui.scope_builder(
                UiBuilder::new().max_rect(Rect::from_min_size(
                    pos2(r.left(), r.bottom() - 40.),
                    vec2(r.width(), 40.),
                )),
                |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.;
                        let b = &self.p.blocks[i];
                        let has_text = !b.text.trim().is_empty();
                        let locked = b.locked;
                        let rendered = b
                            .version()
                            .is_some_and(|v| b.matches(v, &self.p.dictionary));
                        if ui
                            .selectable_label(
                                self.w.tab == 1,
                                format!("Takes  {}", b.versions.len()),
                            )
                            .clicked()
                        {
                            self.w.tab = if self.w.tab == 1 { 0 } else { 1 }
                        }
                        if r.width() > 530.
                            && rendered
                            && let Some(c) = b.version().and_then(|v| v.cues.last())
                        {
                            ui.label(sub(format!("{:.2} s", c.end as f32 / 24000.)));
                        }
                        if ui.selectable_label(self.w.tab == 2, "Timing").clicked() {
                            self.w.tab = if self.w.tab == 2 { 0 } else { 2 }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if action_icon(
                                ui,
                                if rendered {
                                    "Regenerate clip"
                                } else {
                                    "Render clip"
                                },
                                '\u{e72c}',
                                149.,
                                !self.busy && !locked && has_text,
                                true,
                            )
                            .clicked()
                            {
                                self.render(true, true, None)
                            }
                            if btn(ui, "Preview", 81., false, !self.busy)
                                .on_hover_text("Preview your selection or the first sentence")
                                .clicked()
                            {
                                self.render(true, false, None)
                            }
                        });
                    });
                },
            );
        });
    }
    fn settings_card(&mut self, ui: &mut Ui, r: Rect) {
        ui.scope_builder(UiBuilder::new().max_rect(r),|ui|{
 ui.set_clip_rect(r);
 ui.spacing_mut().item_spacing.y=5.;
 ui.horizontal(|ui|{
 ui.label(symbol('\u{e9e9}',16.).color(shade(SUB)));
 ui.label(title(match self.w.tab{1=>"Clip takes",2=>"Timing",3=>"Voice & language",_=>"Clip settings"},17.));
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{if ui.link(if self.w.tab==0{"Voice mixer"}else{"Back"}).clicked(){self.w.tab=if self.w.tab==0{3}else{0}}});
 });
 ScrollArea::vertical().id_salt(("clip-settings",self.w.tab)).auto_shrink([false,false]).show(ui,|ui|{
 ui.set_width(ui.available_width());
 match self.w.tab{1=>self.takes(ui),2=>self.timing(ui),3=>self.inspector(ui),_=>{
 let b=&mut self.p.blocks[self.selected];if b.locked{ui.label(sub("Approved take. Unlock to edit."));return}
 let before=b.style();
 let w=ui.available_width();
 ui.horizontal(|ui|{
 ComboBox::from_id_salt("quick-engine").width(w-35.).selected_text(title(if b.source.model==3{"Alba   /   Pocket TTS".into()}else{format!("{}   /   {}",before.name(),MODELS[b.source.model])},15.)).show_ui(ui,|ui|{
 model_options(ui,b);
 ui.separator();
 if b.source.model!=3{for n in &self.names{if ui.selectable_label(*n==b.voice,pretty(n)).clicked(){b.voice=n.clone();b.blend=0;b.source.mix.clear();ui.close_menu()}}}
 });
 hint(ui,"Engine and voice","FP32 is the standard Kokoro model. FP16 and INT8 are smaller CPU models. Pocket TTS uses Alba. Choose Voice mixer for pronunciation, weights and more settings.");
 });
 for(name,value,min,max,unit)in [("Speed",&mut b.speed,0.65,1.5,"×"),("Pause after",&mut b.gap,0.,10.," s")]{
 Frame::new().fill(shade(BG)).corner_radius(5).inner_margin(Margin::symmetric(9,3)).show(ui,|ui|{
 ui.horizontal(|ui|{
 ui.spacing_mut().item_spacing.x=3.;
 ui.add_sized([78.,25.],Label::new(name).halign(Align::Min));
 if name=="Pause after"{pause_hint(ui)}else{hint(ui,"Speed","1× is the original speed. Pocket TTS also changes pitch when you change speed.")}
 ui.spacing_mut().slider_width=(w-202.).max(41.);
 let mut candidate=*value;ui.spacing_mut().interact_size.y=16.; if ui.add(Slider::new(&mut candidate,min..=max).show_value(false)).changed(){*value=candidate}
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{let mut val=*value;if ui.add(DragValue::new(&mut val).range(min..=max).speed(0.01).suffix(unit).fixed_decimals(2)).changed(){*value=val}});
 });
 });
 }
 if b.style()!=before{b.speaker.clear()}
 if !b.source.lang.is_empty(){ui.label(sub(format!("Language   /   {}",b.source.lang)));}
 }}
 });
 });
    }

    fn tracks(&mut self, ui: &mut Ui, r: Rect) {
        let t = self.take.clone();
        let valid = t
            .as_ref()
            .filter(|v| !self.preview && v.project.speech_eq(&self.p));
        let model = Arrangement::new(&self.p, valid.map(AsRef::as_ref));
        let dur = model.duration;
        let gutter = (r.width() * 0.155).clamp(144., 180.);
        let cap = 43.;
        let row = ((r.height() - 34. - cap) / model.voices.len() as f32).clamp(55., 95.);
        let width = ((r.width() - gutter - 22.) * self.d.zoom).max(80.);
        let mut select = None;
        let mut reorder = None;
        let mut seek = None;
        let mut mute = None;
        ui.painter().rect_filled(r, 0, shade(CARD));
        ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
            ui.set_clip_rect(r);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ScrollArea::both()
                .id_salt("timeline tracks")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (canvas, _) = ui.allocate_exact_size(
                        vec2(
                            gutter + width + 20.,
                            (34. + row * model.voices.len() as f32 + cap).max(r.height() - 1.),
                        ),
                        Sense::hover(),
                    );
                    let origin = canvas.left() + gutter;
                    let left = r.left() + gutter;
                    let top = canvas.top() + 30.;
                    let painter = ui
                        .painter()
                        .with_clip_rect(Rect::from_min_max(pos2(left, r.top()), r.right_bottom()));
                    let scale = width / dur;
                    let x = |seconds: f32| origin + seconds * scale;
                    let snap = |time: f32| {
                        if self.timeline.snap {
                            model
                                .clips
                                .iter()
                                .flat_map(|c| [c.start, c.end])
                                .min_by(|a, b| (time - a).abs().total_cmp(&(time - b).abs()))
                                .unwrap_or(time)
                        } else {
                            time
                        }
                    };
                    let response = ui.interact(
                        Rect::from_min_max(pos2(left, canvas.top()), pos2(r.right(), top)),
                        Id::new("time ruler"),
                        Sense::click_and_drag(),
                    );
                    if (response.clicked() || response.dragged())
                        && let Some(pt) = response.interact_pointer_pos()
                    {
                        seek = Some(snap(((pt.x - origin) / scale).clamp(0., dur)))
                    }
                    response.on_hover_text(
                        "Seek on the ruler. Shift sets the loop start. Ctrl sets the end.",
                    );
                    let approx = 86. / scale;
                    let unit = 10f32.powf(approx.log10().floor());
                    let step = [1., 2., 5., 10.]
                        .into_iter()
                        .map(|n| n * unit)
                        .find(|n| *n >= approx)
                        .unwrap_or(1.);
                    let mut tick = 0;
                    while tick as f32 * step / 4. <= dur && tick < 2000 {
                        let time = tick as f32 * step / 4.;
                        let px = x(time);
                        if px >= left && px < r.right() {
                            painter.vline(
                                px,
                                top..=canvas.bottom(),
                                Stroke::new(
                                    1f32,
                                    if tick % 4 == 0 {
                                        shade(EDGE)
                                    } else {
                                        shade(BG)
                                    },
                                ),
                            );
                            if tick % 4 == 0 && px + 53. < r.right() {
                                let label = if step >= 1. {
                                    clock(time.round())
                                } else {
                                    format!("{time:.2}s")
                                };
                                painter.text(
                                    pos2(px + 4., top - 15.),
                                    Align2::LEFT_CENTER,
                                    label,
                                    FontId::monospace(12.),
                                    shade(SUB),
                                );
                            }
                        }
                        tick += 1;
                    }
                    let captions = top + model.voices.len() as f32 * row;
                    for (i, (name, engine)) in model.voices.iter().enumerate() {
                        let y = top + row * i as f32;
                        let color = track_color(i);
                        ui.painter()
                            .hline(r.x_range(), y, Stroke::new(1f32, shade(EDGE)));
                        ui.painter().rect_filled(
                            Rect::from_min_size(pos2(r.left(), y + 5.), vec2(4., row - 10.)),
                            2,
                            color,
                        );
                        let head =
                            Rect::from_min_size(pos2(r.left() + 17., y), vec2(gutter - 61., row));
                        let ink = ui.painter().with_clip_rect(head.intersect(r));
                        if head.intersects(r) {
                            let first = model.clips.iter().position(|c| c.lane == i).unwrap();
                            let id = lane_key(&self.p.blocks[first]);
                            let muted = self.timeline.muted.contains(&id);
                            let area = Rect::from_center_size(
                                pos2(left - 23., head.center().y),
                                Vec2::splat(31.),
                            );
                            ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                                if tool(
                                    ui,
                                    if muted { '\u{e74f}' } else { '\u{e767}' },
                                    if muted {
                                        "Unmute playback"
                                    } else {
                                        "Mute playback only · Exports include all voices"
                                    },
                                    muted,
                                ) {
                                    mute = Some(id)
                                }
                            });
                        }
                        ink.text(
                            pos2(head.left(), head.center().y - 10.),
                            Align2::LEFT_CENTER,
                            name,
                            font(15.),
                            shade(INK),
                        );
                        ink.text(
                            pos2(head.left(), head.center().y + 11.),
                            Align2::LEFT_CENTER,
                            engine,
                            FontId::proportional(13.),
                            shade(SUB),
                        );
                        if ui
                            .interact(head, Id::new(("voice row", i)), Sense::click())
                            .on_hover_text("Select first clip on this voice track")
                            .clicked()
                        {
                            select = model.clips.iter().position(|c| c.lane == i);
                            self.timeline.scroll = true
                        }
                    }
                    {
                        ui.painter()
                            .hline(r.x_range(), captions, Stroke::new(1f32, shade(EDGE)));
                        let label = Rect::from_min_size(
                            pos2(r.left() + 17., captions),
                            vec2(gutter - 58., cap),
                        );
                        ui.painter().text(
                            label.left_center(),
                            Align2::LEFT_CENTER,
                            "Captions",
                            font(15.),
                            track_color(2),
                        );
                        let area = Rect::from_center_size(
                            pos2(left - 23., label.center().y),
                            Vec2::splat(31.),
                        );
                        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                            if tool(
                                ui,
                                '\u{e7b3}',
                                "Show or hide caption text",
                                !self.timeline.captions,
                            ) {
                                self.timeline.captions = !self.timeline.captions
                            }
                        });
                        if ui
                            .interact(label, Id::new("captions link"), Sense::click())
                            .on_hover_text("Edit and export subtitles")
                            .clicked()
                        {
                            self.page = 6
                        }
                    }
                    let mut drop_target = None;
                    for (i, clip) in model.clips.iter().enumerate() {
                        let y = top + clip.lane as f32 * row;
                        let rect = Rect::from_min_max(
                            pos2(x(clip.start), y + 5.),
                            pos2((x(clip.end) - 2.).max(x(clip.start) + 1.), y + row - 5.),
                        );
                        if self.timeline.scroll && self.selected == i {
                            ui.scroll_to_rect(rect, Some(Align::Center));
                            self.timeline.scroll = false
                        }
                        if rect.right() < left || rect.left() > r.right() {
                            continue;
                        }
                        let b = &self.p.blocks[i];
                        let color = track_color(clip.lane);
                        let active = i == self.selected;
                        let hit = rect.intersect(painter.clip_rect());
                        if hit.is_positive() {
                            let res =
                                ui.interact(hit, Id::new(("clip", &b.id)), Sense::click_and_drag());
                            if res.clicked() {
                                select = Some(i);
                                if valid.is_some() {
                                    seek = Some(clip.start)
                                }
                            }

                            if res.drag_started() {
                                self.timeline.drag = Some(i)
                            }
                            if let Some(from) = self.timeline.drag
                                && from != i
                                && ui.rect_contains_pointer(hit)
                            {
                                drop_target = Some(i)
                            }
                            let lit = active || res.hovered();
                            res.widget_info(|| {
                                WidgetInfo::labeled(
                                    WidgetType::Button,
                                    true,
                                    format!(
                                        "Clip {} {}",
                                        i + 1,
                                        b.text.chars().take(60).collect::<String>()
                                    ),
                                )
                            });
                            res.on_hover_cursor(CursorIcon::Grab).on_hover_text(format!(
                                "Clip {}   ·   {:.2} s\n{}\nDrag to reorder",
                                i + 1,
                                clip.end - clip.start,
                                b.text.chars().take(170).collect::<String>()
                            ));
                            painter.rect_filled(
                                rect,
                                5,
                                shade(CARD).lerp_to_gamma(color, if lit { 0.21 } else { 0.13 }),
                            );
                            if lit {
                                painter.rect_stroke(
                                    rect,
                                    5,
                                    Stroke::new(1.35f32, color),
                                    StrokeKind::Inside,
                                );
                            }
                            let body = painter
                                .with_clip_rect(rect.shrink(3.).intersect(painter.clip_rect()));
                            let name = if b.text.trim().is_empty() {
                                "Empty clip".into()
                            } else {
                                b.text
                                    .split_whitespace()
                                    .take(6)
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            };
                            fitted(
                                &body,
                                rect.min + vec2(8., 4.),
                                rect.width() - 16.,
                                format!("{:02}   {name}", i + 1),
                                font(13.),
                                color,
                            );
                            let center = rect.center().y + 10.;
                            if let Some(audio) = valid {
                                draw_peaks(
                                    &body,
                                    rect,
                                    center,
                                    &audio.peaks,
                                    clip.start,
                                    clip.end,
                                    color,
                                );
                            } else if rect.height() > 42. {
                                body.text(
                                    pos2(rect.left() + 9., center + 2.),
                                    Align2::LEFT_CENTER,
                                    if b.text.trim().is_empty() {
                                        "Type below to begin".into()
                                    } else {
                                        format!(
                                            "{}    ·    {:.1} s",
                                            if b.version()
                                                .is_some_and(|v| b.matches(v, &self.p.dictionary))
                                            {
                                                "Take ready"
                                            } else {
                                                "Draft"
                                            },
                                            clip.end - clip.start
                                        )
                                    },
                                    FontId::proportional(13.),
                                    color,
                                );
                            }
                        }
                        if self.timeline.captions && valid.is_none() {
                            paint_caption(&painter, x(clip.start), x(clip.end), captions, &b.text)
                        }
                    }
                    if let Some(to) = drop_target {
                        painter.vline(
                            x(model.clips[to].start),
                            top..=canvas.bottom(),
                            Stroke::new(3f32, shade(LILAC)),
                        );
                        if ui.input(|i| i.pointer.any_released()) {
                            reorder = self.timeline.drag.map(|from| (from, to))
                        }
                    }
                    if ui.input(|i| i.pointer.any_released() || !i.pointer.primary_down()) {
                        self.timeline.drag = None
                    }
                    if self.timeline.captions
                        && let Some(audio) = valid
                    {
                        let cues = if !self.p.captions.is_empty()
                            && valid_edits(&audio.cues, &self.p.captions)
                        {
                            &self.p.captions
                        } else {
                            &audio.cues
                        };
                        for c in cues {
                            paint_caption(
                                &painter,
                                x(c.start as f32 / 24000.),
                                x(c.end as f32 / 24000.),
                                captions,
                                &c.text,
                            )
                        }
                    }
                    if let Some(audio) = &t {
                        for mark in [self.d.start, self.d.end] {
                            if mark > 0. {
                                painter.vline(
                                    x(mark / audio.seconds().max(0.001) * dur),
                                    top..=canvas.bottom(),
                                    Stroke::new(2f32, shade(LILAC)),
                                );
                            }
                        }
                        let px = x(self.pos / audio.seconds().max(0.001) * dur);
                        painter.vline(
                            px,
                            (top - 4.)..=canvas.bottom(),
                            Stroke::new(1.6f32, shade(INK)),
                        );
                        painter.rect_filled(
                            Rect::from_center_size(pos2(px, top - 4.), vec2(10., 9.)),
                            2,
                            shade(INK),
                        );
                    }
                });
        });
        if let Some(id) = mute {
            if !self.timeline.muted.remove(&id) {
                self.timeline.muted.insert(id);
            }
            if self.player.is_some() {
                self.play()
            }
        }
        if let Some(i) = select {
            self.select_clip(i)
        }
        if let Some((from, to)) = reorder
            && from < self.p.blocks.len()
        {
            let b = self.p.blocks.remove(from);
            self.p.blocks.insert(to, b);
            self.select_clip(to);
            self.rev += 1;
        }
        if let Some(time) = seek
            && let Some(audio) = t
        {
            let at = (time / dur * audio.seconds()).clamp(0., audio.seconds());
            let mods = ui.input(|i| i.modifiers);
            if mods.shift {
                self.d.start = at.min((audio.seconds() - 0.01).max(0.));
                if self.d.end <= self.d.start {
                    self.d.end = audio.seconds()
                }
            } else if mods.ctrl {
                self.d.end = at;
                if self.d.start >= at {
                    self.d.start = 0.
                }
            } else {
                self.seek_by(at - self.pos)
            }
        }
    }
}
fn draw_peaks(p: &Painter, r: Rect, y: f32, peaks: &[f32], start: f32, end: f32, color: Color32) {
    let bars = ((r.width() - 16.) / 3.) as usize;
    for k in 0..bars {
        let x = r.left() + 8. + k as f32 * 3.;
        if x < p.clip_rect().left() || x > p.clip_rect().right() {
            continue;
        }
        let at = |idx| ((start + (end - start) * idx as f32 / bars as f32) * 50.) as usize;
        let amp = peaks
            .get(at(k)..at(k + 1).max(at(k) + 1).min(peaks.len()))
            .unwrap_or_default()
            .iter()
            .copied()
            .fold(0f32, f32::max);
        let half = (amp * (r.height() - 28.) * 0.48).max(1.);
        p.vline(x, y - half..=y + half, Stroke::new(1.8f32, color));
    }
}
fn paint_caption(p: &Painter, x: f32, end: f32, y: f32, text: &str) {
    if end < p.clip_rect().left() || x > p.clip_rect().right() {
        return;
    }
    let r = Rect::from_min_size(pos2(x, y + 5.), vec2((end - x - 3.).max(1.), 32.));
    let c = track_color(2);
    p.rect_filled(r, 4, shade(CARD).lerp_to_gamma(c, 0.13));
    if r.width() > 12. {
        fitted(
            p,
            r.min + vec2(7., 7.),
            r.width() - 14.,
            text.lines()
                .next()
                .unwrap_or_default()
                .chars()
                .take(140)
                .collect(),
            FontId::proportional(13.),
            c,
        );
    }
}
fn timecode(t: f32) -> String {
    format!(
        "{:02}:{:02}.{:03}",
        (t / 60.) as u32,
        t as u32 % 60,
        (t * 1000.) as u32 % 1000
    )
}
fn track_color(i: usize) -> Color32 {
    match (i % 3, LIGHT.get()) {
        (0, _) => shade(LILAC),
        (1, true) => Color32::from_rgb(140, 63, 6),
        (1, false) => Color32::from_rgb(255, 178, 85),
        (_, true) => Color32::from_rgb(103, 52, 172),
        (_, false) => Color32::from_rgb(198, 157, 255),
    }
}
struct Segment {
    lane: usize,
    start: f32,
    end: f32,
}
struct Arrangement {
    voices: Vec<(String, String)>,
    clips: Vec<Segment>,
    duration: f32,
}
impl Arrangement {
    fn new(project: &Project, take: Option<&Take>) -> Self {
        let mut times = std::collections::HashMap::new();
        if let Some(audio) = take {
            for c in &audio.cues {
                let interval = times.entry(c.block.as_str()).or_insert((c.start, c.end));
                interval.1 = c.end;
            }
        }
        let mut voices = vec![];
        let mut lanes = std::collections::HashMap::new();
        let mut cursor = 0f32;
        let mut clips = vec![];
        for b in &project.blocks {
            let style = b.style();
            let id = lane_key(b);
            let lane = *lanes.entry(id).or_insert_with(|| {
                let name = if b.source.model == 3 {
                    "Alba".to_string()
                } else {
                    style.name()
                };
                voices.push((name, MODELS[b.source.model].into()));
                voices.len() - 1
            });
            let (start, end) = if let Some(&(a, z)) = times.get(b.id.as_str()) {
                (a as f32 / 24000., z as f32 / 24000.)
            } else if take.is_some() {
                (cursor, cursor)
            } else {
                let len = b
                    .version()
                    .filter(|v| b.matches(v, &project.dictionary))
                    .and_then(|v| v.cues.last())
                    .map_or_else(
                        || {
                            if b.text.trim().is_empty() {
                                2.
                            } else {
                                (b.text.split_whitespace().count() as f32 * 0.4 / b.speed).max(0.6)
                            }
                        },
                        |c| c.end as f32 / 24000.,
                    );
                (cursor, cursor + len)
            };
            clips.push(Segment { lane, start, end });
            cursor = end + b.gap;
        }
        let duration = take
            .map_or_else(|| clips.last().map_or(1., |c| c.end), Take::seconds)
            .max(0.01);
        Self {
            voices,
            clips,
            duration,
        }
    }
}

fn lane_key(b: &Block) -> String {
    if b.source.model == 3 {
        "pocket".into()
    } else if !b.source.mix.is_empty() {
        format!("{:?}", b.source)
    } else if b.blend == 0 {
        format!("{:?}:{}", b.source, b.voice)
    } else {
        format!("{:?}:{}:{}:{}", b.source, b.voice, b.second, b.blend)
    }
}
fn monitor_pcm(
    t: &Take,
    muted: &std::collections::HashSet<String>,
    start: usize,
    end: usize,
) -> Vec<i16> {
    let mut pcm = t.pcm[start..end].to_vec();
    if !muted.is_empty() {
        let ids: std::collections::HashSet<_> = t
            .project
            .blocks
            .iter()
            .filter(|b| muted.contains(&lane_key(b)))
            .map(|b| b.id.as_str())
            .collect();
        for c in &t.cues {
            if ids.contains(c.block.as_str()) {
                let from = c.start.clamp(start, end) - start;
                let to = c.end.clamp(start, end) - start;
                if from < to {
                    pcm[from..to].fill(0)
                }
            }
        }
    }
    pcm
}
fn fitted(p: &Painter, at: Pos2, width: f32, text: String, font: FontId, color: Color32) {
    if width < 13. {
        return;
    }
    let mut job = text::LayoutJob::simple_singleline(text, font, color);
    job.wrap = text::TextWrapping::truncate_at_width(width);
    let line = p.layout_job(job);
    p.galley(at, line, color);
}
fn action_icon(
    ui: &mut Ui,
    name: &str,
    code: char,
    width: f32,
    enabled: bool,
    primary: bool,
) -> Response {
    let (r, response) = ui.allocate_exact_size(
        vec2(width, 38.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    let mut bg = shade(if primary { LILAC } else { INK });
    let fg = if enabled {
        shade(if primary { DARK } else { BG })
    } else {
        shade(SUB)
    };
    if !enabled {
        bg = shade(SOFT)
    } else if response.hovered() {
        bg = bg.gamma_multiply(0.88)
    }
    ui.painter().rect_filled(r, 6, bg);
    if response.has_focus() {
        ui.painter().rect_stroke(
            r.expand(2.),
            7,
            Stroke::new(2f32, shade(LILAC)),
            StrokeKind::Outside,
        );
    }
    ui.painter().text(
        pos2(r.left() + 18., r.center().y),
        Align2::CENTER_CENTER,
        glyph(code),
        FontId::new(15., FontFamily::Name("symbols".into())),
        fg,
    );
    ui.painter().text(
        r.center() + vec2(11., 0.),
        Align2::CENTER_CENTER,
        name,
        font(14.),
        fg,
    );
    response.on_hover_cursor(if enabled {
        CursorIcon::PointingHand
    } else {
        CursorIcon::Default
    })
}
