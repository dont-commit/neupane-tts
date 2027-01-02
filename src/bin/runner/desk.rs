thread_local! {
    static LIGHT : std::cell::Cell < bool >= const { std::cell::Cell::new(false) };
}
fn shade(c: Color32) -> Color32 {
    if !LIGHT.get() {
        return c;
    }
    let rgb = match c {
        BG => [231,237,242],
        CARD => [255, 255, 255],
        EDGE => [196,209,219],
        INK => [19,36,54],
        SUB => [75,96,113],
        LILAC => [0,101,139],
        DARK => [255, 255, 255],
        SOFT => [235,241,246],
        TINT => [194,235,252],
        GREEN => [13, 113, 83],
        _ => return c,
    };
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct LayoutPrefs {
    theme: u8,
    compact: bool,
    collapsed: bool,
    motion: bool,
    size: f32,
    side: f32,
    window: Option<[f32; 4]>,
    pins: Vec<PathBuf>,
    notify: bool,
    stream: bool,
    alpha: bool,
}
impl Default for LayoutPrefs {
    fn default() -> Self {
        Self {
            theme: 2,
            compact: false,
            collapsed: false,
            motion: true,
            size: 18.,
            side: 316.,
            window: None,
            pins: vec![],
            notify: false,
            stream: false,
            alpha: false,
        }
    }
}
// Keep the output device alive while queued audio finishes after rendering.
struct LivePlayback {
    sink: Sink,
    _device: Option<OutputStream>,
    chunks: Option<Receiver<Vec<i16>>>,
}
impl LivePlayback {
    fn drain(&self) {
        if let Some(rx) = &self.chunks {
            while let Ok(samples) = rx.try_recv() {
                if !samples.is_empty() {
                    self.sink.append(SamplesBuffer::new(1, 24000, samples));
                }
            }
        }
    }

    fn finished(&self) -> bool {
        self.chunks.is_none() && self.sink.empty()
    }

    fn label(&self) -> &'static str {
        if self.sink.is_paused() {
            "Audio paused"
        } else if self.sink.empty() {
            "Waiting for audio"
        } else {
            "Listening"
        }
    }
}

#[derive(Default)]
struct Desk {
    prefs: LayoutPrefs,
    focus: bool,
    tools: bool,
    tool: usize,
    find: String,
    replace: String,
    case: bool,
    rules: Rules,
    search: String,
    rename: Option<(PathBuf, String)>,
    drop_files: Vec<PathBuf>,
    voice_set: Vec<String>,
    voice: String,
    zoom: f32,
    speed: f32,
    start: f32,
    end: f32,
    looping: bool,
    monitor: Option<LivePlayback>,
    full_render: bool,
    chapter: bool,
    raw: bool,
    style: Option<(bool, bool, bool)>,
    diagnose: bool,
    word_list: Vec<String>,
}
impl Desk {
    fn new() -> Self {
        Self {
            prefs: load("Workspace.json").unwrap_or_default(),
            speed: 1.,
            zoom: 1.,
            voice: "af_heart".into(),
            ..Default::default()
        }
    }
    fn configure(&mut self, ctx: &Context) {
        let p = &mut self.prefs;
        let light = match p.theme {
            1 => true,
            2 => ctx.system_theme() == Some(Theme::Light),
            _ => false,
        };
        LIGHT.set(light);
        let key = (light, p.compact, p.motion);
        if self.style != Some(key) {
            self.style = Some(key);
            ctx.set_theme(if light { Theme::Light } else { Theme::Dark });
            ctx.all_styles_mut(|s| {
                s.animation_time = if p.motion { 0.14 } else { 0. };
                s.spacing.item_spacing = if p.compact {
                    vec2(6., 4.)
                } else {
                    vec2(9., 8.)
                };
                s.spacing.button_padding = if p.compact {
                    vec2(7., 4.)
                } else {
                    vec2(10., 6.)
                };
                let v = &mut s.visuals;
                *v = if light {
                    Visuals::light()
                } else {
                    Visuals::dark()
                };
                v.panel_fill = shade(BG);
                v.window_fill = shade(CARD);
                v.extreme_bg_color = if light {
                    shade(SOFT)
                } else {
                    Color32::from_rgb(34,45,57)
                };
                v.selection.bg_fill = shade(TINT);
                v.selection.stroke = Stroke::new(1.0f32, shade(LILAC));
                v.override_text_color = Some(shade(INK));
                v.hyperlink_color = shade(LILAC);
                v.widgets.noninteractive.bg_stroke = Stroke::new(1.0f32, shade(EDGE));
                v.widgets.noninteractive.fg_stroke.color = shade(SUB);
                v.widgets.inactive.bg_fill = if light{Color32::from_rgb(168,191,207)}else{Color32::from_rgb(59,79,95)};
                v.widgets.inactive.weak_bg_fill = shade(SOFT);
                v.widgets.inactive.fg_stroke.color = shade(INK);
                v.widgets.hovered.bg_fill = shade(TINT);
                v.widgets.hovered.weak_bg_fill = shade(TINT);
                v.widgets.hovered.bg_stroke = Stroke::new(1.0f32, shade(LILAC));
                v.widgets.active.bg_fill = shade(LILAC);
                v.widgets.active.fg_stroke.color = shade(DARK);
                v.widgets.inactive.fg_stroke.width = 2.;
                v.widgets.active.weak_bg_fill = shade(TINT);
                v.slider_trailing_fill = true;
                v.widgets.inactive.corner_radius = CornerRadius::same(7);
            });
        }
        if !self.focus {
            ctx.input(|i| {
                let v = i.viewport();
                if v.maximized != Some(true)
                    && v.minimized != Some(true)
                    && v.fullscreen != Some(true)
                    && let (Some(pos), Some(r)) = (v.outer_rect, v.inner_rect)
                    && pos.min.is_finite()
                    && r.width() >= 930.
                    && r.height() >= 600.
                {
                    p.window = Some([pos.left(), pos.top(), r.width(), r.height()]);
                }
            });
        }
    }
    fn reset_audio(&mut self) {
        self.start = 0.;
        self.end = 0.;
        self.looping = false;
        self.raw = false;
        self.zoom = 1.;
    }
}
fn supported_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Portable project", &["kokoro"])
}
fn result_msg(r: Res<()>) -> (String, bool) {
    match r {
        Ok(_) => ("Saved portable project".into(), false),
        Err(e) => (e.to_string(), true),
    }
}
fn diagnostics(ready: bool, gpu: bool, threads: usize) -> String {
    format!(
        "Neupane TTS 1.5.0 RC 2\nLast synthesis = {}\n{}\n{}\n{}\nEngine available = {ready}\nDirectML = {gpu}\nThreads = {threads}\nOutput device detected = {}",
        BACKEND.lock().unwrap().clone(),
        monitor(),
        fs::read_to_string(data_dir().join("Benchmark.txt")).unwrap_or_default(),
        if cfg!(windows) { "Windows x64" } else { "macOS" },
        rodio::cpal::traits::HostTrait::default_output_device(&rodio::cpal::default_host())
            .is_some()
    )
}
impl Runner {
    fn toggle_focus(&mut self, ctx: &Context) {
        self.d.focus = !self.d.focus;
        self.d.tools = false;
        self.page = 0;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.d.focus));
    }
    fn events12(&mut self, ctx: &Context) {
        self.d.configure(ctx);
        if let Some(live) = &self.d.monitor {
            live.drain();
            if live.finished() {
                self.d.monitor = None;
            } else if !live.sink.is_paused() {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }
        if !self.busy {
            let files = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect::<Vec<_>>()
            });
            if !files.is_empty() {
                self.d.drop_files = files;
            }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11))
            || (self.d.focus && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)))
        {
            self.toggle_focus(ctx)
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F) || i.consume_key(Modifiers::COMMAND, Key::F)) {
            self.d.tools = true;
            self.d.tool = 0;
            self.page = 0;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.d.tools = true;
            self.d.tool = 3;
        }
        for (i, k) in [
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Num4,
            Key::Num5,
            Key::Num6,
            Key::Num7,
            Key::Num8,
        ]
        .into_iter()
        .enumerate()
        {
            if !self.d.focus && ctx.input_mut(|input| input.consume_key(Modifiers::ALT, k)) {
                self.page = [0, 5, 6, 7, 1, 2, 3, 4][i];
            }
        }
    }
    fn open_tools(&mut self, index: usize) {
        self.d.tools = true;
        self.d.tool = index;
        if index == 1 {
            self.d.rules = self.p.blocks[self.selected].rules.clone();
        }
    }
    fn tools_window(&mut self, ctx: &Context) {
        if !self.d.drop_files.is_empty() {
            Window::new("Import scripts")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!(
                        "{} files. Keep the current script?",
                        self.d.drop_files.len()
                    ));
                    ui.horizontal(|ui| {
                        for (label, append) in [("Append", true), ("Replace", false)] {
                            if ui.button(label).clicked() {
                                let files = std::mem::take(&mut self.d.drop_files);
                                match archive::import_files(
                                    &files,
                                    &self.p,
                                    &self.p.blocks[self.selected],
                                    append,
                                ) {
                                    Ok(p) if append => {
                                        self.p = p;
                                        self.page = 0;
                                        self.rev += 1;
                                    }
                                    Ok(p) => self.replace(p),
                                    Err(e) => self.say(e.to_string(), true),
                                }
                            }
                        }
                        if ui.button("Cancel").clicked() {
                            self.d.drop_files.clear()
                        }
                    });
                });
        }
        if let Some((path, mut text)) = self.d.rename.clone() {
            Window::new("Rename project")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.text_edit_singleline(&mut text);
                    self.d.rename = Some((path.clone(), text.clone()));
                    if ui.button("Save name").clicked() {
                        match archive::project_copy(&path, &text, false) {
                            Ok(new) => {
                                for f in &mut self.d.prefs.pins {
                                    if f == &path {
                                        *f = new.clone();
                                    }
                                }
                                self.project_files = paths("Projects");
                                self.d.rename = None;
                            }
                            Err(e) => self.say(e.to_string(), true),
                        }
                    }
                    if ui.link("Cancel").clicked() {
                        self.d.rename = None;
                    }
                });
        }
        if !self.d.tools {
            return;
        }
        let mut open = true;
        Window::new("Studio tools")
            .frame(Frame::window(&ctx.style()).inner_margin(16))
            .open(&mut open)
            .collapsible(false)
            .default_width(565.)
            .max_width(680.)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(
                ctx,
                |ui| {
                    ui.horizontal(|ui| {
                        for (i, name) in [
                            "Find & replace",
                            "Reading",
                            "Spelling",
                            "Workspace",
                        ]
                            .iter()
                            .enumerate()
                        {
                            if ui.selectable_label(self.d.tool == i, *name).clicked() {
                                self.open_tools(i)
                            }
                        }
                    });
                    ui.separator();
                    ScrollArea::vertical()
                        .max_height(365.)
                        .show(
                            ui,
                            |ui| match self.d.tool {
                                0 => {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            TextEdit::singleline(&mut self.d.find)
                                                .hint_text("Find")
                                                .desired_width(178.),
                                        );
                                        ui.add(
                                            TextEdit::singleline(&mut self.d.replace)
                                                .hint_text("Replace with")
                                                .desired_width(178.),
                                        );
                                        ui.checkbox(&mut self.d.case, "Match case");
                                    });
                                    let hits = script::search(
                                            &self.p,
                                            &self.d.find,
                                            self.d.case,
                                        )
                                        .unwrap_or_default();
                                    let n = hits
                                        .iter()
                                        .filter(|h| !self.p.blocks[h.0].locked)
                                        .map(|h| h.1)
                                        .sum::<usize>();
                                    if btn(
                                            ui,
                                            &format!("Replace {n} matches"),
                                            170.,
                                            true,
                                            n > 0,
                                        )
                                        .clicked()
                                    {
                                        if let Err(e) = script::replace_all(
                                            &mut self.p,
                                            &self.d.find,
                                            &self.d.replace,
                                            self.d.case,
                                        ) {
                                            self.say(e.to_string(), true)
                                        }
                                        self.rev += 1;
                                    }
                                    ui.label(
                                        sub("Approved lines stay locked. Undo with Ctrl+Z."),
                                    );
                                    for (i, count, preview) in hits {
                                        ui.separator();
                                        if ui
                                            .link(
                                                format!(
                                                    "Block {:02}   ·   {count} matches{}", i + 1, if self.p
                                                    .blocks[i].locked { "   ·   Locked" } else { "" }
                                                ),
                                            )
                                            .clicked()
                                        {
                                            self.selected = i;
                                            self.scroll_to = true;
                                            self.page = 0;
                                            self.d.tools = false;
                                        }
                                        ui.label(preview);
                                    }
                                }
                                1 => {
                                    let i = self.selected;
                                    ui.label(
                                        title(format!("Spoken text   ·   Block {:02}", i + 1), 17.),
                                    );
                                    let r = &mut self.d.rules;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.checkbox(&mut r.clean, "Clean text");
                                        ui.checkbox(&mut r.numbers, "Numbers");
                                        ui.checkbox(&mut r.money, "Currency");
                                        ui.checkbox(&mut r.dates, "ISO dates");
                                        ui.checkbox(&mut r.letters, "Spell capitals");
                                    });
                                    ui.label(
                                        sub(
                                            "Cleanup removes links, Markdown, symbols and extra spaces from speech. Captions keep the script. Dictionary entries take priority.",
                                        ),
                                    );
                                    let mut b = self.p.blocks[i].clone();
                                    b.rules = r.clone();
                                    ui.label(sub("Script"));
                                    ui.label(&b.text);
                                    ui.label(sub("Reading"));
                                    match script::lines(&b, &self.p.dictionary) {
                                        Ok(lines) => {
                                            for (_, t, n) in lines {
                                                if n > 0 {
                                                    ui.label(sub(format!("Pause   {:.2}s", n as f32 / 24000.)));
                                                }
                                                ui.label(t);
                                            }
                                        }
                                        Err(e) => {
                                            ui.label(e.to_string());
                                        }
                                    }
                                    ui.horizontal(|ui| {
                                        if btn(ui, "Apply to block", 145., true, !b.locked)
                                            .clicked()
                                        {
                                            self.p.blocks[i].rules = r.clone();
                                            self.d.tools = false;
                                        }
                                        if ui.button("Apply to unlocked blocks").clicked() {
                                            for b in &mut self.p.blocks {
                                                if !b.locked {
                                                    b.rules = r.clone();
                                                }
                                            }
                                            self.d.tools = false;
                                        }
                                    });
                                }
                                2 => {
                                    if ui.button("Check English spelling").clicked() {
                                        self.d.word_list = script::spelling(&self.p);
                                        if self.d.word_list.is_empty() {
                                            self.say("No unknown words found", false)
                                        }
                                    }
                                    ui.label(
                                        sub(
                                            "Unknown words may be names. Choose a word to review its matches.",
                                        ),
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        for word in &self.d.word_list {
                                            if ui.button(word).clicked() {
                                                self.d.find = word.clone();
                                                self.d.case = false;
                                                self.d.tool = 0;
                                            }
                                        }
                                    });
                                }
                                _ => {
                                    let p = &mut self.d.prefs;
                                    ui.horizontal(|ui| {
                                        ui.label("Theme");
                                        for (i, name) in ["Dark", "Light", "System"]
                                            .iter()
                                            .enumerate()
                                        {
                                            ui.selectable_value(&mut p.theme, i as u8, *name);
                                        }
                                    });
                                    ui.add(
                                        Slider::new(&mut p.size, 14.0..=30.).text("Script size"),
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        ui.checkbox(&mut p.compact, "Compact");
                                        ui.checkbox(&mut p.collapsed, "Collapse navigation");
                                        ui.checkbox(&mut p.motion, "Transitions");
                                    });
                                    if ui.button("Focus writing    F11").clicked() {
                                        self.toggle_focus(ctx);
                                        self.d.tools = false;
                                    }
                                    ui.separator();
                                    ui.label(title("Keyboard shortcuts", 17.));
                                    ui.add_space(4.);
                                    Grid::new("help")
                                        .num_columns(4)
                                        .spacing(vec2(17., 6.))
                                        .show(
                                            ui,
                                            |ui| {
                                                for [key, action, key2, action2] in [
                                                    ["Ctrl+F", "Find", "Ctrl+S", "Save"],
                                                    ["Ctrl+B", "Split", "Ctrl+I", "Insert"],
                                                    ["Ctrl+M", "Merge", "Alt+Up / Down", "Move block"],
                                                    ["Ctrl+Z / Y", "Undo / redo", "Ctrl+Enter", "Generate"],
                                                    [
                                                        "Ctrl+Space",
                                                        "Play / pause",
                                                        "Alt+Left / Right",
                                                        "Jump 5s",
                                                    ],
                                                    ["Alt+1–8", "Switch views", "F11", "Focus"],
                                                    ["F1", "Workspace", "Esc", "Exit focus"],
                                                ] {
                                                    ui.label(title(key, 14.));
                                                    ui.label(sub(action));
                                                    ui.label(title(key2, 14.));
                                                    ui.label(sub(action2));
                                                    ui.end_row();
                                                }
                                            },
                                        );
                                    ui.add_space(8.);
                                }
                            },
                        );
                },
            );
        self.d.tools &= open;
    }
}
impl Runner {
    fn live_toggle(&mut self, ui: &mut Ui) {
        let mut enabled = self.d.prefs.stream;
        if ui.checkbox(&mut enabled, "Listen during generation")
            .on_hover_text("Hear each part as it finishes. Pause or resume listening with Ctrl+Space. Generation continues.")
            .changed()
        {
            self.d.prefs.stream = enabled;
            if !enabled {
                self.end_live();
            } else if self.d.full_render {
                self.start_live();
            }
        }
    }

    fn listening(&mut self, ui: &mut Ui) {
        ui.label(title("Listening", 18.));
        let duration = self.take.as_ref().map_or(0., |t| t.seconds());
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    Slider::new(&mut self.d.speed, 0.5..=2.)
                        .step_by(0.05)
                        .suffix("×")
                        .text("Speed"),
                )
                .changed()
                && self.player.is_some()
            {
                self.play()
            }
            ui.add(
                Slider::new(&mut self.d.zoom, 1.0..=12.)
                    .suffix("×")
                    .text("Zoom"),
            );
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Set in").clicked() {
                self.d.start = self.pos;
            }
            ui.add(
                DragValue::new(&mut self.d.start)
                    .range(0.0..=duration)
                    .suffix("s"),
            );
            if ui.button("Set out").clicked() {
                self.d.end = self.pos;
            }
            ui.add(
                DragValue::new(&mut self.d.end)
                    .range(0.0..=duration)
                    .suffix("s"),
            );
            let valid = self.d.end > self.d.start;
            if !valid {
                self.d.looping = false;
            }
            if ui
                .add_enabled(valid, Checkbox::new(&mut self.d.looping, "Loop"))
                .changed()
                && self.player.is_some()
            {
                self.play()
            }
            if ui.add_enabled(valid, Button::new("Play range")).clicked() {
                self.pos = self.d.start;
                self.play_range(true)
            }
        });
        self.live_toggle(ui);
    }
    fn audio_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(title("Audio", 25.));
            for (i, name) in ["Mix & export", "Chapters"].iter().enumerate() {
                ui.selectable_value(&mut self.d.chapter, i == 1, *name);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if btn(
                    ui,
                    "Generate narration",
                    178.,
                    true,
                    !self.busy && self.ready,
                )
                .clicked()
                {
                    self.render(false, false, None)
                }
            });
        });
        ui.add_space(6.);
        if self.d.chapter {
            let Some(t) = self.w.full.clone().filter(|t| self.p.speech_eq(&t.project)) else {
                ui.label(sub("Generate the current script to time each chapter."));
                return;
            };
            ui.horizontal(|ui| {
                if ui.button("Copy YouTube timestamps").clicked() {
                    ui.ctx().copy_text(chapter_text(&self.p, &t.cues));
                    self.say("Chapters copied", false)
                }
                ui.label(sub(
                    "One chapter per spoken block. The first starts at 00:00.",
                ));
            });
            ScrollArea::vertical().show(ui, |ui| {
                for (i, (id, name, offset)) in chapters(&self.p, &t.cues).into_iter().enumerate() {
                    boxy(shade(CARD), 12).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if ui
                                .button(timestamp(if i == 0 { 0 } else { offset }))
                                .clicked()
                            {
                                self.from_time(offset)
                            }
                            let mut value = name;
                            if ui
                                .add(TextEdit::singleline(&mut value).desired_width(f32::INFINITY))
                                .changed()
                            {
                                self.p.chapters.insert(id, value);
                            }
                        });
                    });
                }
            });
            return;
        }
        ScrollArea::vertical().id_salt("mixer").show(ui, |ui| {
            ui.columns(2, |cols| {
                let ui = &mut cols[0];
                boxy(shade(CARD), 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let m = &mut self.p.master;
                    ui.horizontal(|ui| {
                        ui.label(title("Mastering", 18.));
                        ui.checkbox(&mut m.enabled, "Process track");
                    });
                    ui.horizontal_wrapped(|ui| {
                        for (i, name) in PRESETS.iter().enumerate() {
                            if ui
                                .selectable_label(*m == Master::preset(i), *name)
                                .clicked()
                            {
                                *m = Master::preset(i);
                            }
                        }
                    });
                    ui.separator();
                    ui.add_enabled_ui(m.enabled, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut m.normalize, "Target loudness");
                            ui.checkbox(&mut m.compressor, "Compress");
                            ui.checkbox(&mut m.trim, "Trim edges");hint(ui,"Loudness and peaks","LUFS measures perceived volume across the recording. −14 is a starting point for YouTube. dBTP limits estimated peaks between samples. Compression reduces the gap between soft and loud passages.");
                        });
                        ui.add(
                            Slider::new(&mut m.lufs, -30.0..=-9.)
                                .step_by(0.5)
                                .suffix(" LUFS")
                                .text("Target"),
                        );
                        ui.add(
                            Slider::new(&mut m.ceiling, -6.0..=-0.5)
                                .step_by(0.1)
                                .suffix(" dBTP")
                                .text("Peak limit"),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for (name, x) in [
                                ("Lead", &mut m.lead),
                                ("Tail", &mut m.tail),
                                ("Fade", &mut m.fade),
                            ] {
                                ui.label(sub(name));
                                ui.add(DragValue::new(x).range(0..=5000).suffix(" ms"));
                            }
                        });
                    });
                    ui.separator();
                    if let Some(t) = self.w.full.clone() {
                        ui.label(sub(format!("Before    {}", t.before.desc())));
                        ui.label(title(format!("After       {}", t.after.desc()), 16.));
                        if t.raw_track.is_some() {
                            ui.horizontal(|ui| {
                                for (raw, label) in
                                    [(true, "Listen raw"), (false, "Listen processed")]
                                {
                                    if ui.button(label).clicked() {
                                        self.stop();
                                        self.d.reset_audio();
                                        self.d.raw = raw;
                                        self.preview = raw;
                                        self.pos = 0.;
                                        self.take = if raw {
                                            let (pcm, cues) =
                                                t.raw_track.as_ref().unwrap().as_ref();
                                            let mut v = Take {
                                                pcm: pcm.clone(),
                                                cues: cues.clone(),
                                                name: format!("{} raw", t.name),
                                                ..Default::default()
                                            };
                                            v.finish(false);
                                            Some(Arc::new(v))
                                        } else {
                                            Some(t.clone())
                                        };
                                        self.play();
                                    }
                                }
                            });
                        }
                        if self.p.master != t.project.master {
                            ui.label(sub("Generate to apply new settings."));
                        }
                    } else {
                        ui.label(sub("Generate narration to compare loudness and true peak."));
                    }
                });
                let ui = &mut cols[1];
                boxy(shade(CARD), 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(title("Export quality", 18.));
                    let q = &mut self.p.quality;
                    ui.horizontal_wrapped(|ui| {
                        for (v, l) in [(24000, "24 kHz"), (44100, "44.1 kHz"), (48000, "48 kHz")] {
                            ui.selectable_value(&mut q.rate, v, l);
                        }
                        ui.separator();
                        ui.selectable_value(&mut q.stereo, false, "Mono");
                        ui.selectable_value(&mut q.stereo, true, "Stereo");
                    });
                    if q.rate == 24000 {
                        q.kbps = q.kbps.min(160);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(sub("MP3 kbps"));hint(ui,"Audio quality","kHz counts thousands of samples per second. Use 48 kHz for video. MP3 saves space. Higher kbps keeps more audio detail. WAV is uncompressed. FLAC compresses without losing detail.");
                        for k in [64, 96, 128, 160, 192, 256, 320] {
                            if k <= 160 || q.rate != 24000 {
                                ui.selectable_value(&mut q.kbps, k, k.to_string());
                            }
                        }
                    });
                    ui.label(sub(
                        "Kokoro generates 24 kHz mono. Stereo duplicates the narration.",
                    ));
                });
                ui.add_space(6.);
                boxy(shade(CARD), 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.listening(ui);
                });
            });
        });
    }
    fn insert_break(&mut self, tag: &str) {
        let b = &mut self.p.blocks[self.selected];
        if !b.locked {
            let off = b
                .text
                .char_indices()
                .nth(self.w.cursor)
                .map_or(b.text.len(), |x| x.0);
            b.text.insert_str(off, tag);
            self.w.cursor += tag.chars().count();
            self.rev += 1;
        }
    }
    fn studio_tools(&mut self, ui: &mut Ui) {
        ui.menu_button("Tools", |ui| {
            for (i, name) in [
                "Find & replace     Ctrl+F",
                "Reading & cleanup",
                "Check spelling",
                "Workspace     F1",
            ]
            .iter()
            .enumerate()
            {
                if ui.button(*name).clicked() {
                    self.open_tools(i);
                    ui.close_menu()
                }
            }
            ui.separator();
            for (name, tag) in [
                ("Pause 0.5 s", " [pause 0.5] "),
                ("Pause 1 s", " [pause 1] "),
                ("Scene break", " [scene] "),
            ] {
                if ui
                    .add_enabled(!self.p.blocks[self.selected].locked, Button::new(name))
                    .on_hover_text("Insert at cursor. Edit the seconds inside the brackets.")
                    .clicked()
                {
                    self.insert_break(tag);
                    ui.close_menu()
                }
            }
            if ui.button("Focus writing    F11").clicked() {
                self.toggle_focus(ui.ctx());
                ui.close_menu()
            }
        });
    }
    fn file_tools(&mut self, ui: &mut Ui) {
        if ui
            .button("Pack project")
            .on_hover_text("Save script, settings and selected takes together")
            .clicked()
            && let Some(path) = supported_dialog()
                .set_file_name(format!("{}.kokoro", self.p.name()))
                .save_file()
        {
            let (msg, err) = result_msg(archive::pack(&self.p, &path));
            self.say(msg, err)
        }
        if ui.button("Restore archive").clicked()
            && let Some(path) = supported_dialog().pick_file()
        {
            match archive::unpack(&path, &data_dir()) {
                Ok(p) => self.replace(p),
                Err(e) => self.say(e.to_string(), true),
            }
        }
    }
    fn batch_tools(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(sub("Voices"));
            ComboBox::from_id_salt("batch-voice")
                .width(190.)
                .height(230.)
                .selected_text(pretty(&self.d.voice))
                .show_ui(ui, |ui| {
                    for name in &self.names {
                        ui.selectable_value(&mut self.d.voice, name.clone(), pretty(name));
                    }
                });
            if ui.button("Add voice").clicked() && !self.d.voice_set.contains(&self.d.voice) {
                self.d.voice_set.push(self.d.voice.clone())
            }
            if self.d.voice_set.is_empty() {
                ui.label(sub("Uses the selected block by default."));
            }
            for name in self.d.voice_set.clone() {
                if ui.button(format!("{name} ×")).clicked() {
                    self.d.voice_set.retain(|v| v != &name)
                }
            }
            ui.checkbox(&mut self.d.prefs.notify, "Notify when done");
        });
    }
}
#[cfg(target_os = "macos")]
fn notify_batch() {
    std::thread::spawn(|| {
        let _ = command("/usr/bin/osascript")
            .args(["-e", r#"display notification "Batch finished. Open Batch to review results." with title "Neupane TTS""#])
            .status();
    });
}
#[cfg(windows)]
fn notify_batch() {
    std::thread::spawn(|| {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("powershell.exe")
            .creation_flags(0x08000000)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                r#"Add-Type -AssemblyName System.Windows.Forms;Add-Type -AssemblyName System.Drawing;$n=New-Object System.Windows.Forms.NotifyIcon;try{$n.Icon=[System.Drawing.SystemIcons]::Information;$n.Visible=$true;$n.ShowBalloonTip(4000,'Neupane TTS','Batch finished. Open Batch to review results.',[System.Windows.Forms.ToolTipIcon]::Info);Start-Sleep -Seconds 5}finally{$n.Dispose()}"#,
            ])
            .status();
    });
}
impl Runner {
    fn error_help(&mut self, ctx: &Context) {
        if !self.d.diagnose {
            return;
        }
        let mut open = true;
        Window::new("Resolve an issue")
            .open(&mut open)
            .collapsible(false)
            .show(
                ctx,
                |ui| {
                    ui.set_width(445.);
                    ui.label(&self.status);
                    ui.label(
                        sub(
                            "Check the selected voice, dictionary and output folder. For model errors, switch to CPU or repair the files under Engine.",
                        ),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Open Engine").clicked() {
                            self.page = 4;
                            self.d.diagnose = false;
                        }
                        if ui
                            .add_enabled(
                                !self.busy,
                                Button::new("Retry narration on CPU"),
                            )
                            .clicked()
                        {
                            self.config.gpu = false;
                            let _ = store("engine.json", &self.config);
                            self.render(false, false, None);
                            self.d.diagnose = false;
                        }
                    });
                    if ui
                        .button("Copy diagnostics")
                        .on_hover_text(
                            "Includes device and settings only. Excludes script, filenames and error text.",
                        )
                        .clicked()
                    {
                        ctx.copy_text(
                            diagnostics(self.ready, self.config.gpu, self.config.threads),
                        );
                        self.d.diagnose = false;
                    }
                },
            );
        self.d.diagnose &= open;
    }
}
#[cfg(target_os = "macos")]
fn restore_window(v: ViewportBuilder, _: f32, _: f32, w: f32, h: f32) -> ViewportBuilder {
    // Let macOS choose a visible display after docking or disconnecting a screen.
    v.with_inner_size([w.clamp(940., 1440.), h.clamp(610., 900.)])
}
#[cfg(windows)]
fn restore_window(mut v: ViewportBuilder, x: f32, y: f32, w: f32, h: f32) -> ViewportBuilder {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromPoint(p: i64, flags: u32) -> usize;
        fn GetDpiForSystem() -> u32;
        fn GetSystemMetrics(n: i32) -> i32;
    }
    let dpi = unsafe { GetDpiForSystem() } as f32 / 96.;
    let width = unsafe { GetSystemMetrics(0) } as f32 / dpi;
    let height = unsafe { GetSystemMetrics(1) } as f32 / dpi;
    v = v.with_inner_size([
        w.clamp(940., width.max(940.)),
        h.clamp(610., (height - 80.).max(610.)),
    ]);
    let px = ((x + 80.) * dpi) as i32;
    let py = ((y + 16.) * dpi) as i32;
    let p = (px as u32 as i64) | ((py as i64) << 32);
    if unsafe { MonitorFromPoint(p, 0) } != 0 {
        v = v.with_position([x, y]);
    }
    v
}
