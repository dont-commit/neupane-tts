// Editor state separate from the serializable project.
struct Work {
    edits: Edits,
    skip_record: bool,
    lib: Library,
    control: Arc<Control>,
    cursor: usize,
    started: Option<Instant>,
    batch: bool,
    failed: String,
    full: Option<Arc<Take>>,
    tab: usize,
    query: String,
    region: String,
    gender: String,
    list: usize,
    preset: String,
    speaker: String,
    first: usize,
    last: usize,
    folder: PathBuf,
    recover: bool,
    job: bool,
    drag: Option<usize>,
    versions: Vec<PathBuf>,
    usage: [u64; 3],
    usage_at: Option<Instant>,
    legacy: bool,
    paused_for: Duration,
    paused_at: Option<Instant>,
}
impl Work {
    fn new() -> Self {
        let lib = Library::load();
        let root = data_dir();
        let draft = root.join("Draft.json");
        let broken = draft.exists() && Project::load(&draft).is_err();
        let recover = root.join("Session").exists() || broken;
        if broken {
            let _ = backup(&draft);
        }
        let _ = fs::write(root.join("Session"), "active");
        let mut q: Queue = load("Queue.json").unwrap_or_default();
        for f in &mut q.rows {
            if f.state == "Rendering" {
                f.state = "Pending".into()
            }
        }
        let control = Arc::new(Control {
            queue: std::sync::Mutex::new(q),
            ..Default::default()
        });
        Self {
            folder: lib.dir.clone(),
            edits: Edits::default(),
            skip_record: false,
            lib,
            control,
            cursor: 0,
            started: None,
            batch: false,
            failed: String::new(),
            full: None,
            tab: 0,
            query: String::new(),
            region: "All".into(),
            gender: "All".into(),
            list: 0,
            preset: String::new(),
            speaker: String::new(),
            first: 1,
            last: 1,
            recover,
            job: root.join("Interrupted.json").exists(),
            drag: None,
            versions: paths("Recovery"),
            usage: [0; 3],
            usage_at: None,
            legacy: broken,
            paused_for: Duration::ZERO,
            paused_at: None,
        }
    }
    fn start(&mut self, batch: bool) {
        self.started = Some(Instant::now());
        self.batch = batch;
        self.failed.clear();
        self.control.fraction.store(0, Ordering::Relaxed);
        self.paused_for = Duration::ZERO;
        self.paused_at = None;
        self.control.paused.store(false, Ordering::Relaxed);
        *self.control.current.lock().unwrap() = Default::default();
    }
    fn progress(&self) -> Option<String> {
        let since = self.started?;
        let elapsed = self
            .paused_at
            .unwrap_or_else(Instant::now)
            .duration_since(since)
            .saturating_sub(self.paused_for)
            .as_secs_f32();
        let (_, done, total) = self.control.current.lock().unwrap().clone();
        let mut f = (done as f32 + self.control.fraction.load(Ordering::Relaxed) as f32 / 10000.)
            / total.max(1) as f32;
        if self.batch {
            let q = self.control.queue.lock().unwrap();
            let completed = q
                .rows
                .iter()
                .filter(|r| r.state != "Pending" && r.state != "Rendering")
                .count();
            f = (completed as f32
                + if q.rows.iter().any(|r| r.state == "Rendering") {
                    f
                } else {
                    0.
                })
                / q.rows.len().max(1) as f32
        }
        let eta = if f > 0. {
            clock(elapsed * (1. - f) / f)
        } else {
            "—".into()
        };
        Some(format!(
            "{:.0}%   ·   {} elapsed   ·   {} left",
            f * 100.,
            clock(elapsed),
            eta
        ))
    }
}
impl Runner {
    fn undo(&mut self, redo: bool) {
        if self.w.edits.step(&mut self.p, redo) {
            self.w.skip_record = true;
            self.w.cursor = 0;
            self.selected = self.selected.min(self.p.blocks.len() - 1);
            self.rev += 1;
            self.selection.clear();
            self.scroll_to = true;
            self.dirty = Some(Instant::now())
        }
    }
    fn restore_prompt(&mut self, ctx: &Context) {
        if self.w.recover {
            Window::new("Recover your draft")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(420.);
                    ui.label(if self.w.legacy {
                        "The draft could not be read. A copy was kept in Recovery."
                    } else {
                        "The last session ended unexpectedly. Your latest autosave is open."
                    });
                    if ui.button("Continue with current draft").clicked() {
                        self.w.recover = false
                    }
                    let mut choice = None;
                    for (i, p) in self.w.versions.iter().enumerate() {
                        if let Ok(v) = Project::load(p) {
                            if ui
                                .button(format!(
                                    "{}   ·   {}   ·   {}",
                                    i + 1,
                                    v.name(),
                                    count(v.blocks.len(), "block")
                                ))
                                .on_hover_text(p.display().to_string())
                                .clicked()
                            {
                                choice = Some(v)
                            }
                        }
                    }
                    if let Some(v) = choice {
                        self.replace(v);
                        self.w.recover = false
                    }
                });
        } else if self.w.job && !self.busy && self.ready {
            Window::new("Interrupted render")
                .resizable(false)
                .collapsible(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Resume from the last completed speech chunk?");
                    ui.horizontal(|ui| {
                        if ui.button("Resume").clicked() {
                            self.w.job = false;
                            match Project::load(&data_dir().join("Interrupted.json")) {
                                Ok(p) => {
                                    if self.try_replace(p) { self.render(false, false, None); }
                                }
                                Err(e) => self.say(e.to_string(), true),
                            }
                        }
                        if ui.button("Dismiss").clicked() {
                            self.w.job = false;
                            let _ = fs::remove_file(data_dir().join("Interrupted.json"));
                        }
                    });
                });
        }
    }
    fn accept(&mut self, t: &Arc<Take>, preview: bool) {
        for generated in &t.project.blocks {
            if let Some(b) = self.p.blocks.iter_mut().find(|b| b.id == generated.id)
                && !b.locked
                && generated.versions.len() > b.versions.len()
                && let Some(v) = generated.version()
            {
                let previous = b.chosen;
                let matches = b.matches(v, &self.p.dictionary);
                b.add_version(v.clone());
                if !matches {
                    b.chosen = previous
                }
            }
        }
        if !preview {
            self.w.full = Some(t.clone());
            self.w.first = 1;
            self.w.last = t.project.blocks.len();
            self.p.captions = t.cues.clone();
            self.p.caption_key = t.project.caption_key.clone();
        }
        self.dirty = Some(Instant::now());
    }
    fn play_version(&mut self, v: &Version) {
        match v.read() {
            Ok(pcm) => {
                let mut t = Take {
                    pcm,
                    cues: v.cues.clone(),
                    name: "Take".into(),
                    ..Default::default()
                };
                t.finish(self.p.normalize);
                self.d.reset_audio();
                self.stop();
                self.pos = 0.;
                self.preview = true;
                self.take = Some(Arc::new(t));
                self.play();
            }
            Err(e) => self.say(e.to_string(), true),
        }
    }
    fn listen(&mut self, block: Block) {
        if self.busy || !self.ready {
            return;
        }
        let mut p = self.p.clone();
        p.blocks = vec![block];
        let c = Arc::default();
        self.submit(
            Task::Render(Render {
                p,
                config: self.config,
                force: false,
                preview: true,
                cancel: Arc::clone(&c),
                control: Arc::default(),
                batch: false,
            }),
            Some(c),
        );
    }
    fn seek_by(&mut self, seconds: f32) {
        if self.d.monitor.is_some() {
            return;
        }
        let playing = self.player.is_some();
        self.stop();
        if let Some(t) = &self.take {
            self.pos = (self.pos + seconds).clamp(0., t.seconds());
            if playing && self.pos < t.seconds() {
                self.play()
            }
        }
    }
    fn from_time(&mut self, n: usize) {
        if let Some(t) = self.w.full.clone() {
            self.d.reset_audio();
            self.take = Some(t);
            self.preview = false;
            self.pos = n as f32 / 24000.;
            self.play()
        }
    }
    fn keys(&mut self, ctx: &Context) {
        let ctrl = |k| ctx.input_mut(|i| {
            i.consume_key(Modifiers::CTRL, k)
                || (cfg!(target_os = "macos")
                    && !matches!(k, Key::M | Key::Space)
                    && i.consume_key(Modifiers::COMMAND, k))
        });
        if self.page == 0 && ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowUp)) {
            self.change(self.selected, "up")
        }
        if self.page == 0 && ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowDown)) {
            self.change(self.selected, "down")
        }
        if self.page == 0 && ctrl(Key::B) {
            self.change(self.selected, "cursor")
        }
        if self.page == 0 && ctrl(Key::I) {
            self.change(self.selected, "insert")
        }
        if self.page == 0 && ctrl(Key::M) {
            self.change(self.selected, "merge")
        }
        if ctrl(Key::Space) {
            self.toggle_playback();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowLeft)) {
            self.seek_by(-5.)
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowRight)) {
            self.seek_by(5.)
        }
        if self.page == 0 || self.page == 2 || self.page == 6 || self.page == 7 {
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::Z)
                || i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z))
                || ctrl(Key::Y)
            {
                self.undo(true)
            } else if ctrl(Key::Z) {
                self.undo(false)
            }
        }
    }
    fn takes(&mut self, ui: &mut Ui) {
        let i = self.selected;
        let b = self.p.blocks[i].clone();
        ui.horizontal(|ui| {
            ui.label(title(count(b.versions.len(), "take"), 16.));
            ui.label(sub(format!("Block {:02}", i + 1)));
        });
        if b.versions.is_empty() {
            ui.label(sub(
                "Render this block to save a take. Change the voice or pace to compare readings.",
            ));
        }
        if btn(
            ui,
            "Record another take",
            ui.available_width(),
            false,
            !b.locked && !b.text.trim().is_empty() && !self.busy,
        )
        .clicked()
        {
            self.render(true, true, None)
        }
        if b.version().is_some()
            && btn(
                ui,
                if b.locked {
                    "Unlock approved take"
                } else {
                    "Approve and lock"
                },
                ui.available_width(),
                false,
                !self.busy,
            )
            .clicked()
        {
            if let Some(v) = b.version() {
                if b.locked || b.matches(v, &self.p.dictionary) {
                    self.p.blocks[i].locked = !b.locked
                } else {
                    self.say("Select or render a matching take first.", true)
                }
            }
        }
        for (j, v) in b.versions.iter().enumerate().rev() {
            ui.push_id(j, |ui| {
                ui.separator();
                ui.label(title(
                    format!(
                        "Take {}   ·   {:.1}s",
                        j + 1,
                        v.cues.last().map_or(0., |c| c.end as f32 / 24000.)
                    ),
                    15.,
                ));
                ui.label(sub(format!("{}    {:.2}×", v.style.name(), v.style.speed)))
                    .on_hover_text(format!("{}\nDictionary\n{}", v.text, v.dict));
                ui.horizontal(|ui| {
                    if ui.button("Listen").clicked() {
                        self.play_version(v)
                    }
                    if ui
                        .add_enabled(
                            !b.locked,
                            Button::new(if b.chosen == Some(j) {
                                "Selected"
                            } else {
                                "Use take"
                            }),
                        )
                        .clicked()
                    {
                        self.p.blocks[i].choose(j);
                        if v.dict != self.p.dictionary {
                            self.p.blocks[i].locked = true;
                            self.say(
                                "Using the recorded dictionary. Unlock to use current rules.",
                                false,
                            )
                        }
                        self.rev += 1;
                    }
                });
            });
        }
    }
}
