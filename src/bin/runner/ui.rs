use super::*;
const SOFT: Color32 = Color32::from_rgb(38, 49, 62);
const GREEN: Color32 = Color32::from_rgb(134, 222, 190);
fn font(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("semibold".into()))
}
fn title(t: impl Into<String>, n: f32) -> RichText {
    RichText::new(t).font(font(n)).color(shade(INK))
}
fn sub(t: impl Into<String>) -> RichText {
    RichText::new(t).size(14.).color(shade(SUB))
}
fn boxy(c: Color32, r: i8) -> Frame {
    Frame::new().fill(c).corner_radius(12).inner_margin(r)
}
fn btn(ui: &mut Ui, text: &str, width: f32, primary: bool, enabled: bool) -> Response {
    let fg = if primary { shade(DARK) } else { shade(INK) };
    let bg = if primary { shade(LILAC) } else { shade(SOFT) };
    {
        let (r, response) = ui.allocate_exact_size(
            vec2(width, if primary { 41. } else { 33. }),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
        if response.has_focus() {
            ui.painter().rect_stroke(
                r.expand(2.),
                8,
                Stroke::new(2.0f32, shade(LILAC)),
                StrokeKind::Outside,
            );
        }
        let hover = enabled && (response.hovered() || response.has_focus());
        ui.painter().rect_filled(
            r,
            8,
            if !enabled {
                bg.gamma_multiply(0.42)
            } else if hover {
                bg.lerp_to_gamma(shade(INK), 0.14)
            } else {
                bg
            },
        );
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            text,
            font(14.),
            if enabled { fg } else { shade(SUB) },
        );
        if enabled {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        }
    }
}
fn confirm(text: &str) -> bool {
    rfd::MessageDialog::new()
        .set_title("Neupane TTS")
        .set_description(text)
        .set_buttons(rfd::MessageButtons::OkCancel)
        .show()
        == rfd::MessageDialogResult::Ok
}
fn file_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Scripts", &["txt", "md", "pdf", "docx", "epub"])
}
fn project_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Neupane TTS project", &["json"])
}
fn pick_voice(ui: &mut Ui, id: &str, value: &mut String, names: &[String]) {
    let width = ui.available_width();
    ComboBox::from_id_salt(id)
        .width(width)
        .height(265.)
        .selected_text(title(pretty(value), 15.))
        .show_ui(ui, |ui| {
            for n in names {
                ui.selectable_value(value, n.clone(), pretty(n));
            }
        });
}
fn icon() -> IconData {
    IconData {
        width: 256,
        height: 256,
        rgba: include_bytes!("../../../assets/water.rgba").to_vec(),
    }
}
fn project_label(key: &str) -> (Option<u128>, &str) {
    if let Some((prefix, name)) = key.split_once(" - ")
        && prefix.len() >= 18
        && let Ok(ns) = prefix.parse()
    {
        return (Some(ns), name);
    }
    (None, key)
}

fn project_age(file: &Path, time: Option<u128>) -> String {
    let age = match time {
        Some(ns) => super::data::stamp().saturating_sub(ns) / 1_000_000_000,
        None => match file.metadata().and_then(|m| m.modified()) {
            Ok(t) => u128::from(t.elapsed().unwrap_or_default().as_secs()),
            Err(_) => return String::new(),
        },
    };
    match age {
        0..=59 => "Just now".into(),
        60..=3599 => format!("{} min ago", age / 60),
        3600..=86399 => format!("{} h ago", age / 3600),
        _ => format!("{} d ago", age / 86400),
    }
}

fn paths(folder: &str) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(data_dir().join(folder))
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files.reverse();
    files
}
pub fn run() -> Res<()> {
    let mut viewport = ViewportBuilder::default()
        .with_icon(icon())
        .with_inner_size([1160., 700.])
        .with_min_inner_size([940., 610.]);
    if let Some([x, y, w, h]) = load::<LayoutPrefs>("Workspace.json").and_then(|p| p.window) {
        viewport = restore_window(viewport, x, y, w, h);
    }
    eframe::run_native(
        "Neupane TTS",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| {
            let ctx = &cc.egui_ctx;
            let mut fonts = FontDefinitions::default();
            #[cfg(target_os = "macos")]
            {
                let body = fonts.families[&FontFamily::Proportional].clone();
                fonts.families.insert(FontFamily::Name("semibold".into()), body);
                let data = fs::read(binary("../Resources/MaterialIcons-Regular.ttf"))?;
                fonts.font_data.insert("icons".into(), FontData::from_owned(data).into());
                fonts.families.insert(FontFamily::Name("symbols".into()), vec!["icons".into()]);
            }
            #[cfg(windows)]
            let dir = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("Fonts");
            #[cfg(windows)]
            for (name, family) in [
                ("segoeui", FontFamily::Proportional),
                ("segmdl2", FontFamily::Name("symbols".into())),
                ("seguisb", FontFamily::Name("semibold".into())),
            ] {
                let data = fs::read(dir.join(format!("{name}.ttf")))?;
                fonts
                    .font_data
                    .insert(name.to_owned(), FontData::from_owned(data).into());
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .insert(0, name.into());
            }
            ctx.set_fonts(fonts);
            ctx.set_theme(ThemePreference::System);
            ctx.all_styles_mut(|s| {
                s.visuals = Visuals::dark();
                s.spacing.item_spacing = vec2(9., 8.);
                s.spacing.button_padding = vec2(10., 6.);
                s.spacing.interact_size.y = 29.;
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(16.));
                s.text_styles.insert(TextStyle::Button, font(14.));
                let v = &mut s.visuals;
                v.panel_fill = shade(BG);
                v.window_fill = shade(CARD);
                v.extreme_bg_color = Color32::from_rgb(40, 40, 51);
                v.selection.bg_fill = shade(TINT);
                v.selection.stroke = Stroke::new(1.0f32, shade(LILAC));
                v.override_text_color = Some(shade(INK));
                v.widgets.noninteractive.bg_stroke = Stroke::new(1.0f32, shade(EDGE));
                v.widgets.noninteractive.fg_stroke.color = shade(SUB);
                v.widgets.inactive.weak_bg_fill = shade(SOFT);
                v.widgets.inactive.bg_fill = shade(LILAC);
                v.widgets.hovered.weak_bg_fill = shade(TINT);
                v.widgets.hovered.bg_stroke = Stroke::new(1.0f32, shade(LILAC));
                v.widgets.active.bg_fill = shade(LILAC);
                v.widgets.active.weak_bg_fill = shade(TINT);
                v.hyperlink_color = shade(LILAC);
                v.widgets.inactive.bg_fill = shade(SOFT);
                v.widgets.inactive.fg_stroke.color = shade(INK);
                v.widgets.hovered.bg_fill = shade(TINT);
                v.widgets.active.fg_stroke.color = shade(LILAC);
                v.slider_trailing_fill = true;
                v.widgets.inactive.corner_radius = CornerRadius::same(7);
            });
            let (tx, rx) = channel();
            let (out, events) = channel();
            let wake = ctx.clone();
            std::thread::Builder::new()
                .stack_size(16 * 1024 * 1024)
                .spawn(move || worker(rx, out, wake))?;
            let mut a = Runner::new(tx, events);
            if a.timeline.first {
                a.d.prefs.theme = 2;
            }
            if !a.ready {
                a.page = 4;
                a.say("Download Kokoro or Pocket TTS to start narrating.", false)
            }
            Ok(Box::new(a))
        }),
    )?;
    Ok(())
}
include!("workspace.rs");
include!("pages.rs");
include!("plus.rs");
include!("timeline.rs");
include!("desk.rs");
struct Runner {
    timeline: Timeline,
    d: Desk,
    w: Work,
    p: Project,
    selected: usize,
    selection: String,
    config: Config,
    page: usize,
    names: Vec<String>,
    draft: PathBuf,
    dirty: Option<Instant>,
    ready: bool,
    tx: Sender<Task>,
    rx: Receiver<Event>,
    busy: bool,
    closing: bool,
    cancel: Option<Arc<AtomicBool>>,
    status: String,
    err: bool,
    take: Option<Arc<Take>>,
    pos: f32,
    player: Option<(OutputStream, Sink)>,
    offset: f32,
    preview: bool,
    format: String,
    history: Vec<PathBuf>,
    project_files: Vec<PathBuf>,
    scroll_to: bool,
    rev: usize,
}
impl Runner {
    fn new(tx: Sender<Task>, rx: Receiver<Event>) -> Self {
        let draft = data_dir().join("Draft.json");
        let p = Project::load(&draft).unwrap_or_else(|_| {
            let old = data_dir().parent().unwrap().join("KokoroStudio/draft.json");
            if !draft.exists()
                && let Ok(bytes) = fs::read(old)
                && let Ok((title, text, adam, speed, gap)) =
                    serde_json::from_slice::<(String, String, bool, f32, f32)>(&bytes)
            {
                let b = Block {
                    voice: if adam { "am_adam" } else { "af_heart" }.into(),
                    speed,
                    gap,
                    ..Default::default()
                };
                let blocks = paragraphs(&text, &b);
                if !blocks.is_empty() {
                    return Project {
                        title,
                        blocks,
                        ..Default::default()
                    };
                }
            }
            new_script()
        });
        let config: Config = fs::read(data_dir().join("engine.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let config = Config { gpu: cfg!(windows) && config.gpu, ..config };
        Self {
            timeline: Timeline::new(),
            p,
            selected: 0,
            selection: String::new(),
            config,
            page: 0,
            names: voices(),
            draft,
            dirty: None,
            ready: available(),
            tx,
            rx,
            busy: false,
            closing: false,
            cancel: None,
            status: "Ctrl + Enter to generate".into(),
            err: false,
            take: None,
            pos: 0.,
            player: None,
            offset: 0.,
            preview: false,
            d: Desk::new(),
            w: Work::new(),
            format: Library::load().format,
            history: paths("History"),
            project_files: paths("Projects"),
            scroll_to: false,
            rev: 0,
        }
    }
    fn say(&mut self, s: impl Into<String>, err: bool) {
        self.status = s.into();
        self.err = err;
    }
    fn save(&mut self) {
        if self.dirty.is_some() {
            match backup(&self.draft).and_then(|_| self.p.write(&self.draft)) {
                Ok(_) => self.dirty = None,
                Err(e) => self.say(e.to_string(), true),
            }
        }
    }
    fn snapshot(&mut self) -> bool {
        let dir = data_dir().join("Projects");
        let file = dir.join(format!("{} - {}.json", stamp(), self.p.name()));
        if let Err(e) = fs::create_dir_all(dir)
            .map_err(|e| -> Box<dyn std::error::Error> { e.into() })
            .and_then(|_| self.p.write(&file))
        {
            self.say(e.to_string(), true);
            return false;
        }
        self.project_files = paths("Projects");
        true
    }
    fn replace(&mut self, p: Project) {
        self.try_replace(p);
    }
    fn try_replace(&mut self, p: Project) -> bool {
        if self.busy {
            self.say(
                "Finish or cancel the current task before opening a project.",
                true,
            );
            return false;
        }
        if self.p != p
            && self.p.blocks.iter().any(|b| !b.text.trim().is_empty())
            && !self.snapshot()
        {
            return false;
        }
        self.stop_all();
        self.d.reset_audio();
        self.w.full = None;
        self.timeline.muted.clear();
        self.w.edits = Edits::default();
        self.w.skip_record = true;
        self.w.cursor = 0;
        self.p = p;
        self.selected = 0;
        self.selection.clear();
        self.take = None;
        self.pos = 0.;
        self.preview = false;
        self.timeline.drag = None;
        self.timeline.scroll = false;
        self.page = 0;
        self.dirty = Some(Instant::now());
        self.rev += 1;
        self.scroll_to = true;
        self.say("Project opened", false);
        true
    }
    fn submit(&mut self, task: Task, cancel: Option<Arc<AtomicBool>>) {
        if self.busy {
            return;
        }
        self.cancel = cancel;
        self.busy = self.tx.send(task).is_ok();
        self.say(
            if self.busy {
                "Working…"
            } else {
                "Restart the app to reload the worker."
            },
            !self.busy,
        );
    }
    fn install(&mut self, pack: Pack) {
        let c = Arc::default();
        self.submit(Task::Install(pack, Arc::clone(&c)), Some(c))
    }
    fn render(&mut self, short: bool, force: bool, batch: Option<PathBuf>) {
        if self.busy {
            return;
        }
        if !self.ready {
            self.page = 4;
            return;
        }
        let mut p = self.p.clone();
        if short || batch.is_some() {
            let mut b = p.blocks[self.selected].clone();
            if short && !force {
                b = b.fresh();
                if !self.selection.is_empty() {
                    b.text = self.selection.clone()
                } else if b.text.trim().is_empty() {
                    b.text = "This is how I sound in Neupane TTS.".into()
                } else {
                    b.text = sentences(&b.text).into_iter().next().unwrap_or_default()
                }
            }
            p.blocks = vec![b];
        }
        let c = Arc::new(AtomicBool::new(false));
        if short && force && p.blocks[0].locked {
            return;
        }
        if !short && batch.is_none() {
            if let Err(e) = p.write(&data_dir().join("Interrupted.json")) {
                self.say(e.to_string(), true);
                return;
            }
        }
        self.stop_all();
        self.w.start(batch.is_some());
        self.d.full_render = !short && batch.is_none();
        if self.d.full_render && self.d.prefs.stream {
            self.start_live();
        }
        self.w.lib.remember(&p.blocks[0].voice);
        let _ = self.w.lib.save();
        let j = Render {
            control: self.w.control.clone(),
            batch: batch.is_some(),
            p,
            config: self.config,
            force,
            preview: short,
            cancel: c.clone(),
        };
        self.submit(
            if let Some(out) = batch {
                Task::Batch(j, vec![], out, self.format.clone())
            } else {
                Task::Render(j)
            },
            Some(c),
        )
    }
    fn start_live(&mut self) {
        self.stop_all();
        if let Ok((device, handle)) = OutputStream::try_default()
            && let Ok(sink) = Sink::try_new(&handle)
        {
            self.attach_live(sink, Some(device));
        } else {
            self.say("No playback device. Generation can continue.", true);
        }
    }
    fn attach_live(&mut self, sink: Sink, device: Option<OutputStream>) {
        sink.set_volume(self.w.lib.volume);
        let (tx, rx) = channel();
        *self.w.control.stream.lock().unwrap() = Some(tx);
        self.d.monitor = Some(LivePlayback {
            sink,
            _device: device,
            chunks: Some(rx),
        });
    }
    fn end_live(&mut self) {
        *self.w.control.stream.lock().unwrap() = None;
        self.d.monitor = None;
    }
    fn stop_all(&mut self) {
        self.end_live();
        self.stop();
    }
    fn toggle_playback(&mut self) {
        if let Some(live) = &self.d.monitor {
            if live.sink.is_paused() {
                live.sink.play();
            } else {
                live.sink.pause();
            }
        } else if self.player.is_some() {
            self.stop();
        } else if self.take.is_some() {
            self.play();
        }
    }
    fn playing(&self) -> bool {
        self.d
            .monitor
            .as_ref()
            .map_or(self.player.is_some(), |live| !live.sink.is_paused())
    }
    fn playback_label(&self) -> &'static str {
        match &self.d.monitor {
            Some(live) if live.sink.is_paused() => "Resume listening",
            Some(_) => "Pause listening",
            None if self.player.is_some() => "Pause",
            None => "Play",
        }
    }
    fn stop(&mut self) {
        self.player = None;
    }
    fn play(&mut self) {
        self.play_range(self.d.looping)
    }
    fn play_range(&mut self, range: bool) {
        self.stop_all();
        let Some(t) = &self.take else { return };
        if range && (self.pos < self.d.start || self.pos >= self.d.end) {
            self.pos = self.d.start;
        }
        if self.pos >= t.seconds() {
            self.pos = 0.;
        }
        if let Ok((s, h)) = OutputStream::try_default()
            && let Ok(sink) = Sink::try_new(&h)
        {
            let offset = ((self.pos * 24000.) as usize).min(t.pcm.len());
            let end = if range {
                ((self.d.end * 24000.) as usize).clamp(offset, t.pcm.len())
            } else {
                t.pcm.len()
            };
            sink.set_speed(self.d.speed);
            sink.append(SamplesBuffer::new(
                1,
                24000,
                monitor_pcm(t, &self.timeline.muted, offset, end),
            ));
            sink.set_volume(self.w.lib.volume);
            self.player = Some((s, sink));
            self.offset = self.pos;
        } else {
            self.say("No playback device. You can still export.", true)
        }
    }
    fn poll(&mut self, ctx: &Context) {
        while let Ok(ev) = self.rx.try_recv() {
            if !matches!(ev, Event::Progress(_)) {
                if self.w.started.take().is_some() {
                    if self.d.full_render {
                        self.d.full_render = false;
                        *self.w.control.stream.lock().unwrap() = None;
                        if matches!(ev, Event::Ready(_, false)) {
                            if let Some(live) = &mut self.d.monitor {
                                live.drain();
                                live.chunks = None;
                            }
                        } else {
                            self.d.monitor = None;
                        }
                    }
                    if self.w.batch && self.d.prefs.notify && matches!(ev, Event::Done(_)) {
                        notify_batch()
                    }
                    if matches!(& ev, Event::Error(msg) if msg != "Cancelled") {
                        self.w.failed = self.w.control.current.lock().unwrap().0.clone();
                    }
                    if !self.w.batch {
                        let _ = fs::remove_file(data_dir().join("Interrupted.json"));
                    }
                }
                self.busy = false;
                self.cancel = None;
                self.ready = available();
                if self.ready
                    && !self.timeline.first
                    && !matches!(&ev, Event::Error(_) | Event::Ready(..))
                    && self.p.blocks.len() == 1
                    && self.p.blocks[0].text.is_empty()
                    && self.p.blocks[0].versions.is_empty()
                {
                    choose_available(&mut self.p.blocks[0]);
                }
            }
            match ev {
                Event::Progress(s) => self.say(s, false),
                Event::Done(s) => self.say(s, false),
                Event::Installed(pack) => {
                    if self.timeline.first {
                        self.set_default_engine(if pack == Pack::Pocket { 3 } else { 0 });
                    } else {
                        self.say(
                            match pack {
                                Pack::Pocket => "Pocket TTS and Alba ready",
                                Pack::Languages => "Language helper installed",
                                Pack::Kokoro => "Kokoro and 54 voices verified",
                            },
                            false,
                        );
                    }
                }
                Event::Error(e) => self.say(e, true),
                Event::Imported(p) => self.replace(p),
                Event::Ready(t, preview) => {
                    self.stop();
                    self.pos = 0.;
                    self.d.reset_audio();
                    self.accept(&t, preview);
                    self.preview = preview;
                    self.history = paths("History");
                    self.say(
                        if preview {
                            "Preview · 24 kHz".into()
                        } else {
                            format!("Reused {}   ·   Saved in history", count(t.reused, "block"))
                        },
                        false,
                    );
                    self.take = Some(t);
                    if preview {
                        self.play()
                    }
                }
            }
        }
        if let Some((_, sink)) = &self.player {
            self.pos = self.offset + sink.get_pos().as_secs_f32();
            if sink.empty() {
                self.stop();
                if self.d.looping {
                    self.pos = self.d.start;
                    self.play()
                }
            }
            ctx.request_repaint_after(Duration::from_millis(33));
        }
        if self
            .dirty
            .is_some_and(|i| i.elapsed() > Duration::from_millis(550))
        {
            self.save()
        }
        if self.dirty.is_some() {
            ctx.request_repaint_after(Duration::from_millis(600))
        }
    }
    fn export(&mut self, ext: &str) {
        if let Some(t) = self.take.clone() {
            if !self.preview
                && !self.p.speech_eq(&t.project)
                && !confirm("Export the previous recording without your latest script edits?")
            {
                return;
            }
            if let Some(mut path) = rfd::FileDialog::new()
                .set_directory(&self.w.folder)
                .add_filter(ext.to_uppercase(), &[ext])
                .set_file_name(format!("{}.{}", t.name, ext))
                .save_file()
            {
                if path.extension().is_none() {
                    path.set_extension(ext);
                }
                if !path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(ext))
                {
                    self.say("Choose a filename matching the export format.", true);
                    return;
                }
                self.remember_folder(path.parent().unwrap().to_owned());
                let mut t = t;
                if t.project.quality != self.p.quality {
                    Arc::make_mut(&mut t).project.quality = self.p.quality;
                }
                if matches!(ext, "srt" | "vtt" | "json")
                    && !self.preview
                    && self.p.caption_key == t.project.caption_key
                    && self.p.captions != t.cues
                {
                    Arc::make_mut(&mut t).cues = self.p.captions.clone();
                }
                self.submit(Task::Export(t, path), None)
            }
        }
    }
}
impl Runner {
    fn status_line(&mut self, ui: &mut Ui) {
        let t = self.take.clone();
        let playable = t.is_some();
        ui.horizontal(|ui| {
            if self.err && ui.link("Help").clicked() {
                self.d.diagnose = true;
            }
            let msg = if !self.busy
                && !self.err
                && t.as_ref().is_some_and(|t| !t.project.speech_eq(&self.p))
                && !self.preview
            {
                "Previous take · Generate again to hear edits"
            } else {
                &self.status
            };
            if self.busy {
                ui.add(Spinner::new().size(13.).color(shade(LILAC)));
            }
            let detail = self
                .w
                .progress()
                .map(|s| format!("{s}    {msg}"))
                .unwrap_or_else(|| msg.to_string());
            let text = RichText::new(detail).size(13.).color(if self.err {
                if LIGHT.get() {
                    Color32::from_rgb(159, 34, 42)
                } else {
                    Color32::from_rgb(255, 166, 158)
                }
            } else {
                shade(SUB)
            });
            ui.add_sized(
                [ui.available_width() - 200., 18.],
                Label::new(text).truncate().halign(Align::Min),
            )
            .on_hover_text(&self.status);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.busy && self.cancel.is_some() {
                    if self.w.started.is_some() {
                        let paused = self.w.control.paused.load(Ordering::Relaxed);
                        let action = match (paused, self.d.monitor.is_some()) {
                            (true, true) => "Resume job",
                            (false, true) => "Pause job",
                            (true, false) => "Resume",
                            (false, false) => "Pause",
                        };
                        if ui
                            .link(action)
                            .on_hover_text("Pause or resume generation between chunks")
                            .clicked()
                        {
                            self.w.control.paused.store(!paused, Ordering::Relaxed);
                            if paused {
                                if let Some(t) = self.w.paused_at.take() {
                                    self.w.paused_for += t.elapsed();
                                }
                            } else {
                                self.w.paused_at = Some(Instant::now())
                            }
                        }
                    }
                    if ui.link("Cancel").clicked() {
                        if self.d.full_render {
                            self.end_live();
                        }
                        self.cancel.as_ref().unwrap().store(true, Ordering::Relaxed)
                    }
                } else if playable {
                    ui.spacing_mut().slider_width = 68.;
                    ui.spacing_mut().interact_size.y = 16.;
                    if ui
                        .add(Slider::new(&mut self.w.lib.volume, 0.0..=1.0).show_value(false))
                        .on_hover_text("Volume")
                        .changed()
                    {
                        if let Some((_, s)) = &self.player {
                            s.set_volume(self.w.lib.volume)
                        }
                        if let Some(live) = &self.d.monitor {
                            live.sink.set_volume(self.w.lib.volume)
                        }
                    }
                    ui.label(sub(if self.preview {
                        "Preview · 24 kHz"
                    } else {
                        "Full track"
                    }));
                }
            });
        });
    }
    fn transport(&mut self, ctx: &Context) {
        TopBottomPanel::bottom("audio")
            .exact_height(98.)
            .frame(
                Frame::new()
                    .fill(shade(CARD))
                    .inner_margin(Margin::symmetric(23, 9)),
            )
            .show(ctx, |ui| {
                let t = self.take.clone();
                let playable = t.is_some();
                let can_listen = playable || self.d.monitor.is_some();
                let label = self.playback_label();
                let duration = t.as_ref().map_or(0., |t| t.seconds());
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 48.),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let (r, act) = ui.allocate_exact_size(Vec2::splat(43.), Sense::click());
                        act.widget_info(|| {
                            WidgetInfo::labeled(WidgetType::Button, can_listen, label)
                        });
                        let c = r.center();
                        let paint = ui.painter();
                        paint.rect_filled(
                            r,
                            8,
                            if can_listen {
                                shade(LILAC)
                            } else {
                                Color32::from_rgb(78, 111, 129)
                            },
                        );
                        if self.playing() {
                            for dx in [-6., 2.] {
                                paint.rect_filled(
                                    Rect::from_min_size(c + vec2(dx, -7.), vec2(4., 14.)),
                                    1,
                                    shade(DARK),
                                );
                            }
                        } else {
                            paint.add(Shape::convex_polygon(
                                vec![c + vec2(-4., -8.), c + vec2(-4., 8.), c + vec2(9., 0.)],
                                shade(DARK),
                                Stroke::NONE,
                            ));
                        }
                        if can_listen
                            && act
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text(format!("{label}   Ctrl+Space"))
                                .clicked()
                        {
                            self.toggle_playback();
                        }
                        ui.add_space(7.);
                        if ui.small_button("Stop").clicked() {
                            self.stop_all();
                            self.pos = 0.;
                        }
                        if ui.small_button("−5s").clicked() {
                            self.seek_by(-5.)
                        }
                        if ui.small_button("+5s").clicked() {
                            self.seek_by(5.)
                        }
                        let (wave, seek) = ui.allocate_exact_size(
                            vec2((ui.available_width() - 330.).max(60.), 44.),
                            Sense::click_and_drag(),
                        );
                        let bars = (wave.width() / 4.) as usize;
                        let span = duration / self.d.zoom;
                        let from = (self.pos - span * 0.5).clamp(0., (duration - span).max(0.));
                        if span > 0. {
                            for mark in [self.d.start, self.d.end] {
                                if mark > 0. && mark >= from && mark <= from + span {
                                    ui.painter().vline(
                                        wave.left() + wave.width() * (mark - from) / span,
                                        wave.y_range(),
                                        Stroke::new(2.0f32, shade(LILAC)),
                                    );
                                }
                            }
                        }
                        seek.clone()
                            .on_hover_text("Seek • Shift-click to set in • Ctrl-click to set out");
                        for i in 0..bars {
                            let amp = if let Some(t) = &t {
                                let n = t.peaks.len();
                                let at = |j: usize| {
                                    (((from + span * j as f32 / bars as f32) / duration) * n as f32)
                                        as usize
                                };
                                t.peaks[at(i).min(n)..at(i + 1).min(n)]
                                    .iter()
                                    .copied()
                                    .fold(0f32, f32::max)
                            } else {
                                0.
                            };
                            let point = pos2(wave.left() + 4. * i as f32 + 1., wave.center().y);
                            ui.painter().rect_filled(
                                Rect::from_center_size(point, vec2(2.5, 3. + 39. * amp)),
                                1,
                                if duration > 0.
                                    && (self.pos - from) * bars as f32 > i as f32 * span
                                {
                                    shade(LILAC)
                                } else {
                                    Color32::from_rgb(103, 101, 126)
                                },
                            );
                        }
                        if playable
                            && self.d.monitor.is_none()
                            && let Some(p) = seek.interact_pointer_pos()
                        {
                            let resume = self.player.is_some();
                            self.stop();
                            self.pos =
                                from + span * ((p.x - wave.min.x) / wave.width()).clamp(0., 1.);
                            if ui.input(|i| i.modifiers.shift) {
                                self.d.start = self.pos;
                            }
                            if ui.input(|i| i.modifiers.ctrl) {
                                self.d.end = self.pos;
                            }
                            if resume && seek.clicked() {
                                self.play()
                            }
                        }
                        if let Some(live) = &self.d.monitor {
                            ui.label(sub(live.label()));
                        } else {
                            ui.label(sub(format!(
                                "{} / {}",
                                precise(self.pos),
                                precise(duration)
                            )));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if btn(ui, "Export", 86., false, playable && !self.busy).clicked() {
                                let ext = self.format.clone();
                                self.export(&ext)
                            }
                            ComboBox::from_id_salt("format")
                                .width(75.)
                                .selected_text(self.format.to_uppercase())
                                .show_ui(ui, |ui| {
                                    for f in ["wav", "mp3", "flac", "srt", "vtt", "json"] {
                                        ui.selectable_value(
                                            &mut self.format,
                                            f.to_string(),
                                            f.to_uppercase(),
                                        );
                                    }
                                });
                        });
                    },
                );
                self.status_line(ui);
            });
    }
    fn inspector(&mut self, ui: &mut Ui) {
        let width = ui.available_width();
        let id = self.selected;
        ui.spacing_mut().interact_size.y = 22.;
        ui.spacing_mut().item_spacing.y = 3.;
        ui.visuals_mut().selection.bg_fill = Color32::from_rgb(44, 141, 173);
        ui.visuals_mut().widgets.inactive.bg_fill = if LIGHT.get() {
            Color32::from_rgb(197, 218, 231)
        } else {
            Color32::from_rgb(63, 92, 111)
        };
        let b = &mut self.p.blocks[id];
        if b.locked {
            ui.label(title("Approved audio", 17.));
            ui.label(sub("Unlock in Takes to edit this recording."));
            if ui.button("View takes").clicked() {
                self.w.tab = 1;
            }
            return;
        }
        let before = b.clone();
        if ui.clip_rect().height() > 350. {
            ui.horizontal(|ui| {
                ui.label(title("Voice & pacing", 17.));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(sub(format!("Block {:02}", id + 1)));
                });
            });
        }
        source_panel(ui, b, &self.names);
        ui.add_space(2.);
        for (name, v, min, max, step, unit) in [
            ("Speed", &mut b.speed, 0.65, 1.5, 0.05, "×"),
            ("Pause after", &mut b.gap, 0., 5., 0.1, " s"),
        ] {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                ui.add_sized([78., 23.], Label::new(title(name, 14.)).halign(Align::Min));
                if unit == " s" {
                    pause_hint(ui);
                }
                ui.spacing_mut().slider_width =
                    (width - if unit == " s" { 174. } else { 150. }).max(40.);
                let mut v2 = *v;
                let r = ui.add(Slider::new(&mut v2, min..=max).show_value(false));
                if r.changed() {
                    *v = (v2 / step).round() * step;
                }
                if r.double_clicked() {
                    *v = if unit == "×" { 1. } else { 0.6 };
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        title(
                            if unit == "×" {
                                format!("{v:.2}{unit}")
                            } else {
                                format!("{v:.1}{unit}")
                            },
                            14.,
                        )
                        .color(shade(LILAC)),
                    );
                });
            });
        }
        if b.style() != before.style() {
            b.speaker.clear()
        }
        if *b != before {
            self.dirty = Some(Instant::now());
        }
        if ui.horizontal(|ui|{let changed=ui.checkbox(&mut self.p.normalize,"Normalize · −1 dB").changed();hint(ui,"Peak normalization","Scales the whole track to leave one decibel of headroom below digital clipping. Use Audio for a consistent perceived volume.");changed}).inner
        {
            self.dirty = Some(Instant::now());
        }
        let settings = b.clone();
        if self.p.blocks.len() > 1
            && ui.link("Apply to all blocks").clicked()
            && confirm("Replace voice, speed and pauses in all blocks?")
        {
            for b in &mut self.p.blocks {
                if !b.locked {
                    settings.style().apply(b);
                    b.gap = settings.gap;
                    b.speaker = settings.speaker.clone();
                }
            }
            self.dirty = Some(Instant::now());
        }
    }
    fn studio(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let h = ui.available_height();
        let side = self.d.prefs.side.clamp(278., (w - 560.).max(278.));
        let left = if self.d.focus { w } else { w - side - 20. };
        let start = ui.cursor().min;
        ui.scope_builder(
            UiBuilder::new().max_rect(Rect::from_min_size(start, vec2(left, h))),
            |ui| {
                ui.horizontal(|ui| {
                    let r = ui
                        .add_sized(
                            [left - 232., 39.],
                            TextEdit::singleline(&mut self.p.title)
                                .font(font(25.))
                                .hint_text("Untitled narration")
                                .frame(false)
                                .text_color(shade(INK)),
                        );
                    if r.changed() {
                        self.dirty = Some(Instant::now());
                    }
                    ui.with_layout(
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            if btn(ui, "Save project", 103., false, true).clicked() {
                                self.save_as()
                            }
                            if btn(ui, "Import", 75., false, !self.busy)
                                .on_hover_text("TXT, Markdown, DOCX, EPUB or PDF")
                                .clicked() && let Some(path) = file_dialog().pick_file()
                            {
                                self.submit(
                                    Task::Import(
                                        path,
                                        self.p.clone(),
                                        self.p.blocks[self.selected].clone(),
                                    ),
                                    None,
                                )
                            }
                        },
                    );
                });
                let words: usize = self
                    .p
                    .blocks
                    .iter()
                    .map(|b| b.text.split_whitespace().count())
                    .sum();
                let (_, dur) = self.duration_label(self.p.estimate().2);
                ui.horizontal(|ui| {
                    ui.label(
                        sub(
                            format!(
                                "{}    ·    {}    ·    {}", count(self.p.blocks.len(),
                                "block"), count(words, "word"),
                                format!("{} chars    ·    {dur}", self.p.blocks.iter()
                                .map(| b | b.text.chars().count()).sum::< usize > ())
                            ),
                        ),
                    );
                    ui.with_layout(
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            ui.label(
                                sub(
                                    if self.dirty.is_some() {
                                        "Saving…"
                                    } else {
                                        "Autosave on"
                                    },
                                ),
                            );
                        },
                    );
                });
                ui.add_space(3.);
                let avail = ui.available_height() - 48.;
                ScrollArea::vertical()
                    .id_salt(("blocks", self.rev))
                    .auto_shrink([false, false])
                    .max_height(avail)
                    .show(
                        ui,
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 12.;
                            let single = self.p.blocks.len() == 1;
                            let mut op = None;
                            let mut drop_at = None;
                            let active_job = self
                                .w
                                .control
                                .current
                                .lock()
                                .unwrap()
                                .clone();
                            let mut spoken_index = 0;
                            let play_id = self
                                .take
                                .as_ref()
                                .and_then(|t| {
                                    t.cues
                                        .iter()
                                        .find(|c| {
                                            self.player.is_some()
                                                && c.start <= (self.pos * 24000.) as usize
                                                && c.end > (self.pos * 24000.) as usize
                                        })
                                })
                                .map(|c| c.block.clone());
                            for i in 0..self.p.blocks.len() {
                                let b = &mut self.p.blocks[i];
                                let active = i == self.selected;
                                let playing = play_id.as_ref() == Some(&b.id);
                                let start = self
                                    .w
                                    .full
                                    .as_ref()
                                    .and_then(|t| t.cues.iter().find(|c| c.block == b.id))
                                    .map(|c| c.start);
                                if !b.text.trim().is_empty() {
                                    spoken_index += 1;
                                }
                                let status = if self.w.failed == b.id {
                                    "Failed"
                                } else if self.w.started.is_some() && !self.w.batch
                                    && active_job.0 == b.id
                                {
                                    "Rendering"
                                } else if b.locked {
                                    "Approved"
                                } else if self.w.started.is_some() && !self.w.batch
                                    && !b.text.trim().is_empty() && spoken_index <= active_job.1
                                {
                                    "Complete"
                                } else if b
                                    .version()
                                    .is_some_and(|v| b.matches(v, &self.p.dictionary))
                                {
                                    "Cached"
                                } else if self.w.started.is_some() && !self.w.batch
                                    && !b.text.trim().is_empty()
                                {
                                    "Queued"
                                } else if b.version().is_some() {
                                    "Changed"
                                } else {
                                    "Draft"
                                };
                                let desc = b
                                    .version().filter(|v|b.matches(v,&self.p.dictionary))
                                    .and_then(|v| v.cues.last())
                                    .map(|c| format!("{status}  {:.1}s", c.end as f32 / 24000.))
                                    .unwrap_or_else(|| status.to_string());
                                let frame = boxy(
                                        if playing { shade(TINT) } else { shade(CARD) },
                                        14,
                                    )
                                    .stroke(
                                        Stroke::new(
                                            1.0f32,
                                            if active { shade(LILAC) } else { shade(EDGE) },
                                        ),
                                    );
                                let card = ui
                                    .push_id(
                                        (self.rev, b.id.clone()),
                                        |ui| {
                                            frame
                                                .show(
                                                    ui,
                                                    |ui| {
                                                        ui.set_width(ui.available_width() - 2.);
                                                        ui.spacing_mut().item_spacing.y = 6.;
                                                        ui.horizontal(|ui| {
                                                            let (r, handle) = ui
                                                                .allocate_exact_size(vec2(15., 24.), Sense::drag());
                                                            for x in [-3., 3.] {
                                                                for y in [-6., 0., 6.] {
                                                                    ui.painter()
                                                                        .circle_filled(r.center() + vec2(x, y), 1.35, shade(SUB));
                                                                }
                                                            }
                                                            if handle.drag_started() {
                                                                self.w.drag = Some(i);
                                                            }
                                                            handle
                                                                .on_hover_cursor(CursorIcon::Grab)
                                                                .on_hover_text("Drag to reorder · Alt + Up / Down");
                                                            let name = if b.speaker.is_empty() {
                                                                b.style().name()
                                                            } else {
                                                                b.speaker.clone()
                                                            };
                                                            if ui
                                                                .add(
                                                                    Button::new(
                                                                            RichText::new(
                                                                                    format!(
                                                                                        "{:02}    {}", i + 1, name.chars().take(18).collect::<
                                                                                        String > ()
                                                                                    ),
                                                                                )
                                                                                .font(font(15.))
                                                                                .color(if active { shade(LILAC) } else { shade(INK) }),
                                                                        )
                                                                        .frame(false),
                                                                )
                                                                .clicked()
                                                            {
                                                                op = Some((i, "select"));
                                                            }
                                                            ui.label(sub(&desc))
                                                                .on_hover_text(
                                                                    format!("{:.2}×   ·   {:.1}s pause", b.speed, b.gap),
                                                                );
                                                            ui.with_layout(
                                                                Layout::right_to_left(Align::Center),
                                                                |ui| {
                                                                    ui.menu_button(
                                                                        "More",
                                                                        |ui| {
                                                                            for (a, label) in [
                                                                                ("takes", "Compare takes"),
                                                                                ("insert", "Insert at cursor   Ctrl+I"),
                                                                                ("cursor", "Split at cursor   Ctrl+B"),
                                                                                ("split", "Split paragraphs"),
                                                                                ("up", "Move up"),
                                                                                ("down", "Move down"),
                                                                                ("copy", "Duplicate"),
                                                                                ("merge", "Merge with next   Ctrl+M"),
                                                                                ("delete", "Delete block"),
                                                                            ] {
                                                                                if ui.button(label).clicked() {
                                                                                    op = Some((i, a));
                                                                                    ui.close_menu()
                                                                                }
                                                                            }
                                                                        },
                                                                    );
                                                                    if ui
                                                                        .add_enabled(
                                                                            !b.locked && !self.busy && self.ready
                                                                                && !b.text.trim().is_empty(),
                                                                            Button::new(sub("Render")).frame(false),
                                                                        )
                                                                        .on_hover_text("Record a new take of this block")
                                                                        .clicked()
                                                                    {
                                                                        op = Some((i, "render"));
                                                                    }
                                                                    if start.is_some() && ui.link("Play").clicked() {
                                                                        op = Some((i, "play"));
                                                                    }
                                                                },
                                                            );
                                                        });
                                                        let output = TextEdit::multiline(&mut b.text)
                                                            .interactive(!b.locked)
                                                            .frame(false)
                                                            .font(FontId::proportional(self.d.prefs.size))
                                                            .text_color(shade(INK))
                                                            .hint_text(
                                                                sub(
                                                                        if single {
                                                                            "Write, paste or drop your script here…\n\nLeave a blank line between blocks. Choose a voice, then generate your narration."
                                                                        } else {
                                                                            "Write or paste your narration here…"
                                                                        },
                                                                    )
                                                                    .size(17.),
                                                            )
                                                            .desired_rows(if single { 6 } else { 2 })
                                                            .desired_width(f32::INFINITY)
                                                            .show(ui);
                                                        output
                                                            .response
                                                            .widget_info(|| WidgetInfo::labeled(
                                                                WidgetType::TextEdit,
                                                                !b.locked,
                                                                format!("Narration block {}", i + 1),
                                                            ));
                                                        if output.response.has_focus() {
                                                            if !active {
                                                                op = Some((i, "select"));
                                                            }
                                                            if let Some(cursor) = output.cursor_range {
                                                                self.w.cursor = cursor.primary.ccursor.index;
                                                                let [a, z] = cursor.sorted_cursors();
                                                                self.selection = b
                                                                    .text
                                                                    .chars()
                                                                    .skip(a.ccursor.index)
                                                                    .take(z.ccursor.index - a.ccursor.index)
                                                                    .collect();
                                                            }
                                                        }
                                                        if output.response.changed() && b.text.contains("\n\n")
                                                            && ui
                                                                .input(|i| {
                                                                    i.events.iter().any(|ev| matches!(ev, EventInput::Paste(_)))
                                                                })
                                                        {
                                                            op = Some((i, "split"));
                                                        }
                                                    },
                                                )
                                        },
                                    )
                                    .inner;
                                if active && self.scroll_to {
                                    card.response.scroll_to_me(Some(Align::Center));
                                    self.scroll_to = false;
                                }
                                if self.w.drag.is_some()
                                    && ui.rect_contains_pointer(card.response.rect)
                                {
                                    drop_at = Some(i);
                                    ui.painter()
                                        .hline(
                                            card.response.rect.x_range(),
                                            card.response.rect.top(),
                                            Stroke::new(3.0f32, shade(LILAC)),
                                        );
                                }
                                if !active && card.response.hovered()
                                    && ui.input(|i| i.pointer.primary_clicked()) && op.is_none()
                                {
                                    op = Some((i, "select"));
                                }
                            }
                            if ui.input(|i| i.pointer.any_released())
                                && let Some(from) = self.w.drag.take()
                                && let Some(to) = drop_at && from != to
                            {
                                self.reorder(from, to)
                            }
                            if let Some((i, action)) = op {
                                self.change(i, action)
                            }
                        },
                    );
                ui.horizontal(|ui| {
                    if btn(ui, "Add block", 128., false, true).clicked() {
                        self.change(self.selected, "add")
                    }
                    if btn(ui, "Undo", 62., false, !self.w.edits.undo.is_empty())
                        .clicked()
                    {
                        self.undo(false)
                    }
                    if btn(ui, "Redo", 62., false, !self.w.edits.redo.is_empty())
                        .clicked()
                    {
                        self.undo(true)
                    }
                    self.studio_tools(ui);
                    if self.p.blocks.len() == 1 && self.p.blocks[0].text.is_empty()
                        && !self.p.blocks[0].locked && ui.link("Try a sample").clicked()
                    {
                        self.p.blocks[0].text = "How does a city sound before sunrise? [pause 0.6] Listen closely."
                            .into();
                        self.rev += 1;
                    }
                    if self.d.focus && ui.button("Exit focus   F11").clicked() {
                        self.toggle_focus(ui.ctx())
                    }
                    if self.p.blocks[self.selected].text.contains("\n\n")
                        && ui.link("Split paragraphs").clicked()
                    {
                        self.change(self.selected, "split")
                    }
                });
            },
        );
        if self.d.focus {
            return;
        }
        let grip = Rect::from_min_size(start + vec2(left + 3., 0.), vec2(14., h));
        let grip = ui
            .interact(grip, Id::new("pane"), Sense::drag())
            .on_hover_cursor(CursorIcon::ResizeHorizontal)
            .on_hover_text("Drag to resize the voice inspector");
        if grip.dragged() {
            self.d.prefs.side =
                (side - ui.input(|i| i.pointer.delta().x)).clamp(278., (w - 560.).max(278.));
        }
        if grip.hovered() || grip.dragged() {
            ui.painter().vline(
                grip.rect.center().x,
                grip.rect.y_range(),
                Stroke::new(1.0f32, shade(LILAC)),
            );
        }
        let side_rect = Rect::from_min_size(start + vec2(left + 20., 0.), vec2(side, h));
        ui.scope_builder(UiBuilder::new().max_rect(side_rect), |ui| {
            boxy(shade(CARD), 17).show(ui, |ui| {
                ui.set_width(side - 34.);
                ui.spacing_mut().scroll.floating = false;
                ui.spacing_mut().item_spacing.y = 6.;
                ui.horizontal(|ui| {
                    for (i, t) in ["Voice", "Takes", "Timing"].iter().enumerate() {
                        ui.selectable_value(&mut self.w.tab, i, *t);
                    }
                });
                ScrollArea::vertical()
                    .id_salt(("inspector", self.w.tab))
                    .scroll_bar_visibility(
                        eframe::egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                    )
                    .max_height(h - 161.)
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.w.tab {
                        1 => self.takes(ui),
                        2 => self.timing(ui),
                        _ => self.inspector(ui),
                    });
                ui.add_space(2.);
                if btn(
                    ui,
                    if self.selection.is_empty() {
                        "Preview voice"
                    } else {
                        "Preview selection"
                    },
                    ui.available_width(),
                    false,
                    !self.busy && self.ready,
                )
                .clicked()
                {
                    self.render(true, false, None)
                }
                let label = if !self.ready {
                    "Set up engine"
                } else if self.busy {
                    "Working…"
                } else {
                    "Generate narration"
                };
                if btn(
                    ui,
                    label,
                    ui.available_width(),
                    true,
                    !self.busy
                        && (!self.ready || self.p.blocks.iter().any(|b| !b.text.trim().is_empty())),
                )
                .on_hover_text("Ctrl + Enter · Reuses unchanged blocks")
                .clicked()
                {
                    self.render(false, false, None)
                }
            });
        });
    }
    fn change(&mut self, i: usize, op: &str) {
        if self.selected != i && op != "select" {
            self.w.cursor = 0;
            self.selection.clear()
        }
        self.selected = i;
        if op == "takes" {
            self.w.tab = 1;
            return;
        }
        if op == "play" {
            if let Some(n) = self
                .w
                .full
                .as_ref()
                .and_then(|t| t.cues.iter().find(|c| c.block == self.p.blocks[i].id))
                .map(|c| c.start)
            {
                self.from_time(n)
            }
            return;
        }
        if op != "select" {
            self.selection.clear()
        }
        if self.p.blocks[i].locked
            && matches!(op, "cursor" | "merge" | "delete" | "split" | "render")
        {
            self.say("Unlock this block first.", true);
            return;
        }
        let v = &mut self.p.blocks;
        let op = if op == "insert"
            && (v[i].locked || self.w.cursor == 0 || self.w.cursor >= v[i].text.chars().count())
        {
            "add"
        } else {
            op
        };
        match op {
            "select" => return,
            "render" => {
                self.render(true, true, None);
                return;
            }
            "up" if i > 0 => {
                v.swap(i, i - 1);
                self.selected -= 1;
            }
            "down" if i + 1 < v.len() => {
                v.swap(i, i + 1);
                self.selected += 1;
            }
            "cursor" | "insert" => {
                let at = v[i]
                    .text
                    .char_indices()
                    .nth(self.w.cursor)
                    .map_or(v[i].text.len(), |p| p.0);
                if at == 0 || at >= v[i].text.len() {
                    self.say("Place the cursor inside the text first.", true);
                    return;
                }
                let mut b = v[i].fresh();
                b.text = v[i].text.split_off(at).trim().to_string();
                v[i].text = v[i].text.trim().to_string();
                v.insert(i + 1, b);
                if op == "insert" {
                    let mut blank = v[i].fresh();
                    blank.text.clear();
                    v.insert(i + 1, blank);
                }
                self.selected += 1;
            }
            "split" => {
                let mut bs = paragraphs(&v[i].text, &v[i]);
                if bs.len() > 1 {
                    bs[0].id = v[i].id.clone();
                    bs[0].versions = v[i].versions.clone();
                    v.splice(i..=i, bs);
                } else {
                    self.say("Separate paragraphs with a blank line first.", false);
                    return;
                }
            }
            "copy" | "add" => {
                let mut b = if op == "add" {
                    v[i].fresh()
                } else {
                    v[i].clone()
                };
                b.id = uid();
                if op == "add" {
                    b.text.clear()
                }
                v.insert(i + 1, b);
                self.selected += 1;
            }
            "merge" if i + 1 < v.len() && !v[i + 1].locked => {
                let next = v.remove(i + 1);
                v[i].text.push(' ');
                v[i].text.push_str(&next.text);
                v[i].gap = next.gap;
            }
            "delete" if v[i].text.is_empty() || confirm("Delete this block?") => {
                v.remove(i);
                if v.is_empty() {
                    v.push(Block::default())
                }
                self.selected = i.min(v.len() - 1);
            }
            _ => return,
        }
        self.w.cursor = 0;
        self.rev += 1;
        self.scroll_to = true;
        self.dirty = Some(Instant::now());
    }
}
use super::engine::Event;
use eframe::egui::Event as EventInput;
fn count(n: usize, unit: &str) -> String {
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}
fn precise(t: f32) -> String {
    if t < 60. {
        format!("{:.2}s", t)
    } else {
        clock(t.round())
    }
}
impl Runner {
    fn duration_label(&self, estimate: f32) -> (f32, String) {
        if let Some(t) = self
            .w
            .full
            .as_ref()
            .filter(|t| self.p.speech_eq(&t.project))
        {
            (t.seconds(), format!("{} rendered", precise(t.seconds())))
        } else {
            (estimate, format!("{} estimated", precise(estimate)))
        }
    }
}
fn clock(t: f32) -> String {
    format!("{}:{:02}", t as usize / 60, t as usize % 60)
}
impl Runner {
    fn save_as(&mut self) {
        if let Some(p) = project_dialog()
            .set_file_name(format!("{}.json", self.p.name()))
            .save_file()
        {
            match self.p.write(&p) {
                Ok(()) => {
                    if self.snapshot() {
                        self.say("Project saved", false)
                    }
                }
                Err(e) => self.say(e.to_string(), true),
            }
        }
    }
    fn projects(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if btn(ui, "New project", 110., false, !self.busy).clicked() {
                self.replace(new_script())
            }
            if btn(ui, "Open project", 110., false, !self.busy).clicked()
                && let Some(path) = project_dialog().pick_file()
            {
                match Project::load(&path) {
                    Ok(p) => self.replace(p),
                    Err(e) => self.say(e.to_string(), true),
                }
            }
            if btn(ui, "Save as…", 100., false, true).clicked() {
                self.save_as()
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.d.search)
                    .hint_text("Search projects")
                    .desired_width(195.),
            );
            ui.selectable_value(&mut self.d.prefs.alpha, false, "Recent");
            ui.selectable_value(&mut self.d.prefs.alpha, true, "A–Z");
            self.file_tools(ui);
        });
        ui.label(
            sub(
                "Switching projects saves the current script here. Full renders include audio and captions.",
            ),
        );
        let mut reload = false;
        let mut error = String::new();
        let mut action = None;
        ScrollArea::vertical().show(ui, |ui| {
            for (list, h) in [(&self.project_files, false), (&self.history, true)] {
                ui.add_space(8.);
                ui.label(title(
                    if h {
                        "Generation history"
                    } else {
                        "Saved projects"
                    },
                    18.,
                ));
                if list.is_empty() {
                    ui.label(sub(if h {
                        "Generate your first narration to keep a copy here."
                    } else {
                        "Your first saved script will appear here."
                    }));
                }
                let display = |path: &PathBuf| {
                    let key = path.file_stem().unwrap_or_default().to_string_lossy();
                    project_label(&key).1.to_string()
                };
                let mut files = list
                    .iter()
                    .filter(|p| {
                        display(p)
                            .to_lowercase()
                            .contains(&self.d.search.to_lowercase())
                    })
                    .collect::<Vec<_>>();
                if self.d.prefs.alpha {
                    files.sort_by_key(|p| display(p).to_lowercase());
                }
                files.sort_by_key(|p| !self.d.prefs.pins.contains(p));
                for file in files {
                    ui.push_id(file, |ui| {
                        boxy(shade(CARD), 10).show(ui, |ui| {
                            ui.set_width(ui.available_width() - 3.);
                            ui.horizontal(|ui| {
                                let pin = self.d.prefs.pins.contains(file);
                                if ui
                                    .selectable_label(pin, if pin { "Pinned" } else { "Pin" })
                                    .clicked()
                                {
                                    if pin {
                                        self.d.prefs.pins.retain(|p| p != file)
                                    } else {
                                        self.d.prefs.pins.push(file.clone())
                                    }
                                }
                                if !h {
                                    if ui.small_button("Rename").clicked() {
                                        self.d.rename = Some((file.clone(), display(file)));
                                    }
                                    if ui.small_button("Duplicate").clicked() {
                                        match archive::project_copy(
                                            file,
                                            &format!("{} copy", display(file)),
                                            true,
                                        ) {
                                            Ok(_) => reload = true,
                                            Err(e) => error = e.to_string(),
                                        }
                                    }
                                }
                                let key = file.file_stem().unwrap().to_string_lossy();
                                let (time, name) = project_label(&key);
                                let when = project_age(file, time);
                                ui.allocate_ui_with_layout(
                                    vec2(ui.available_width() - 280., 32.),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.add(Label::new(title(name, 16.)).truncate());
                                    },
                                );
                                ui.label(sub(when));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if btn(ui, "Open", 65., false, !self.busy).clicked() {
                                        action = Some((file.clone(), h, false));
                                    }
                                    if ui.link("Remove").clicked() {
                                        action = Some((file.clone(), h, true));
                                    }
                                });
                            });
                        })
                    });
                }
            }
        });
        if reload {
            self.project_files = paths("Projects");
        }
        if !error.is_empty() {
            self.say(error, true)
        }
        if let Some((path, h, delete)) = action {
            if delete {
                if confirm("Remove this local copy and its saved audio?") {
                    if let Err(e) = fs::remove_file(&path) {
                        self.say(e.to_string(), true)
                    } else if h {
                        for ext in ["wav", "srt"] {
                            let _ = fs::remove_file(path.with_extension(ext));
                        }
                    }
                    self.history = paths("History");
                    self.project_files = paths("Projects");
                }
            } else if h {
                match Take::restore(&path) {
                    Ok(t) => {
                        if !self.try_replace(t.project.clone()) {
                            return;
                        }
                        self.pos = 0.;
                        self.preview = false;
                        self.w.first = 1;
                        self.w.last = t.project.blocks.len();
                        self.w.full = Some(Arc::new(Take { ..t }));
                        self.take = self.w.full.clone();
                    }
                    Err(e) => self.say(e.to_string(), true),
                }
            } else {
                match Project::load(&path) {
                    Ok(p) => self.replace(p),
                    Err(e) => self.say(e.to_string(), true),
                }
            }
        }
    }
    fn other(&mut self, ui: &mut Ui) {
        if self.page == 7 {
            return self.audio_page(ui);
        }
        if self.page == 5 {
            return self.library(ui);
        }
        if self.page == 6 {
            return self.captions_page(ui);
        }
        ui.label(title(
            [
                "Studio",
                "Projects",
                "Pronunciation dictionary",
                "Batch export",
                "Engines & storage",
            ][self.page],
            25.,
        ));
        ui.add_space(5.);
        match self.page {
            1 => self.projects(ui),
            2 => {
                ui.label(
                    sub(
                        "Write one replacement per line. Matching ignores case. Captions keep your original spelling.",
                    ),
                );
                ui.label(
                    sub(
                        "Example:   SQL = sequel       •       Add a # at the start of a line to disable it.",
                    ),
                );
                ui.add_space(5.);
                boxy(shade(CARD), 16).show(ui, |ui| {
                    ScrollArea::vertical()
                        .max_height(ui.available_height() - 54.)
                        .show(ui, |ui| {
                            if ui
                                .add(
                                    TextEdit::multiline(&mut self.p.dictionary)
                                        .frame(false)
                                        .font(FontId::proportional(18.))
                                        .hint_text("Kokoro = koh koh roh\nAPI = A P I")
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(12),
                                )
                                .changed()
                            {
                                self.dirty = Some(Instant::now());
                            }
                        });
                });
                if let Err(e) = spoken("", &self.p.dictionary) {
                    ui.colored_label(Color32::LIGHT_RED, e.to_string());
                }
            }
            3 => self.batch_page(ui),
            4 => {
                ScrollArea::vertical()
                    .show(
                        ui,
                        |ui| {
                            let before = self.config;
                            boxy(shade(CARD), 18)
                                .show(
                                    ui,
                                    |ui| {
                                        ui.set_width(ui.available_width());
                                        self.manager(ui);
                                        ui.horizontal(|ui| {

                                            if btn(ui, "Open data folder", 140., false, true).clicked()
                                            {
                                                let _ = std::process::Command::new(OPEN_FOLDER)
                                                    .arg(data_dir())
                                                    .spawn();
                                            }
                                        });
                                        ui.label(
                                            sub(
                                                assets()
                                                    .to_string_lossy()
                                                    .trim_start_matches(r"\\?\")
                                                    .to_string(),
                                            ),
                                        );
                                    },
                                );
                            ui.add_space(6.);
                            boxy(shade(CARD), 18)
                                .show(
                                    ui,
                                    |ui| {
                                        ui.set_width(ui.available_width());
                                        self.perf(ui);
                                        ui.horizontal(|ui| {
                                            ui.selectable_value(&mut self.config.gpu, false, "CPU");
                                            #[cfg(windows)] {
                                            ui.selectable_value(
                                                &mut self.config.gpu,
                                                true,
                                                "DirectML GPU · Experimental",
                                            );hint(ui,"CPU and DirectML","CPU uses your processor. DirectML tries the graphics processor for FP32. Runner retries on CPU if this fails. Threads control parallel work. Start with automatic.");
                                            }
                                        });
                                        if self.config.gpu {
                                            ui.label(
                                                sub(
                                                    "Uses a separate 326 MB graph. Can be slower than CPU. If your driver fails, switch back to CPU.",
                                                ),
                                            );
                                        } else {
                                            let max = std::thread::available_parallelism()
                                                .map_or(8, usize::from)
                                                .max(2);
                                            ui.horizontal(|ui| {
                                                ui.label("Inference threads");
                                                ui.add(Slider::new(&mut self.config.threads, 0..=max));
                                                ui.label(sub("0 = automatic, minimum 2"));
                                            });
                                        }
                                        ui.label(
                                            sub(
                                                "Audio stays local. Cached blocks are reused when speech settings match.",
                                            ),
                                        );
                                        if btn(ui, "Clear block cache", 155., false, !self.busy)
                                            .clicked()
                                            && confirm(
                                                "Remove cached blocks? Saved projects and history are kept.",
                                            )
                                        {
                                            let mut count = 0;
                                            if let Ok(files) = fs::read_dir(data_dir().join("Cache")) {
                                                for f in files.flatten() {
                                                    if f.file_name().to_string_lossy().len() == 64
                                                        && fs::remove_file(f.path()).is_ok()
                                                    {
                                                        count += 1;
                                                    }
                                                }
                                            }
                                            self.say(format!("Cleared {count} cached blocks"), false)
                                        }
                                    },
                                );
                            self.storage(ui);
                            if self.config != before {
                                if self.config.threads == 1 {
                                    self.config.threads = if before.threads == 2 {
                                        0
                                    } else {
                                        2
                                    };
                                }
                                if let Err(e) = atomic(
                                    &data_dir().join("engine.json"),
                                    &serde_json::to_vec(&self.config).unwrap(),
                                ) {
                                    self.say(e.to_string(), true)
                                }
                            }
                        },
                    );
            }
            _ => {}
        }
    }
}
impl Drop for Runner {
    fn drop(&mut self) {
        self.save();
        let _ = store("Workspace.json", &self.d.prefs);
        let _ = self.w.lib.save();
        let _ = fs::remove_file(data_dir().join("Session"));
    }
}
impl eframe::App for Runner {
    #[cfg(feature = "ui-check")]
    fn raw_input_hook(&mut self, ctx: &Context, r: &mut RawInput) {
        ctx.request_repaint_after(Duration::from_millis(100));
        let f = data_dir().join("click");
        if let Ok(value) = fs::read_to_string(&f) {
            let _ = fs::remove_file(&f);
            let a: Vec<f32> = value
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if a.len() == 1 {
                self.d.tools = false;
                self.d.prefs.theme = a[0] as u8;
            }
            if a.len() == 3 {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(a[0], a[1])));
                if a[2] > 1. {
                    ctx.set_zoom_factor(a[2]);
                }
            }
            if a.len() == 2 {
                let pos = pos2(a[0], a[1]);
                r.events.push(EventInput::PointerMoved(pos));
                for pressed in [true, false] {
                    r.events.push(EventInput::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    });
                }
            }
        }
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        #[cfg(feature = "ui-check")]
        {
            let shot = data_dir().join("capture");
            if shot.is_file() && ctx.screen_rect().width() >= 1. && ctx.screen_rect().height() >= 1.
            {
                let _ = fs::remove_file(shot);
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
                ctx.request_repaint();
            }
            ctx.input(|i| {
                for event in &i.events {
                    if let EventInput::Screenshot { image, .. } = event {
                        let mut out =
                            format!("P6\n{} {}\n255\n", image.width(), image.height()).into_bytes();
                        for p in &image.pixels {
                            out.extend_from_slice(&p.to_array()[..3])
                        }
                        let _ = atomic(&data_dir().join("capture.ppm"), &out);
                    }
                }
            });
        }
        self.poll(ctx);
        if ctx.input(|i| i.viewport().close_requested())
            && self.busy
            && let Some(cancel) = &self.cancel
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            cancel.store(true, Ordering::Relaxed);
            self.closing = true;
            self.say("Cancelling before closing…", false);
        }
        if self.closing && !self.busy {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if self.timeline.first {
            if self.busy {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
            self.d.configure(ctx);
            self.onboard(ctx);
            return;
        }
        self.events12(ctx);
        self.w.skip_record = false;
        let old = self.p.clone();
        let old_rev = self.rev;
        self.keys(ctx);
        let fmt = self.format.clone();
        let afmt = self.w.lib.audio_format.clone();
        if self.busy {
            ctx.request_repaint_after(Duration::from_millis(180))
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::S) || i.consume_key(Modifiers::COMMAND, Key::S)) {
            self.save_as()
        }
        if self.page == 0 && ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Enter) || i.consume_key(Modifiers::COMMAND, Key::Enter)) {
            self.render(false, false, None)
        }
        if !self.d.focus {
            self.header(ctx);
            if self.page != 0 || self.timeline.script {
                self.transport(ctx);
            } else {
                TopBottomPanel::bottom("timeline-status")
                    .exact_height(32.)
                    .frame(
                        Frame::new()
                            .inner_margin(Margin::symmetric(20, 4))
                            .fill(shade(BG)),
                    )
                    .show(ctx, |ui| self.status_line(ui));
            }
        }
        CentralPanel::default()
            .frame(Frame::new().fill(shade(BG)).inner_margin(
                if self.page == 0 && !self.timeline.script && !self.d.focus {
                    Margin::ZERO
                } else {
                    Margin::symmetric(24, 14)
                },
            ))
            .show(ctx, |ui| {
                if self.page == 0 {
                    if self.timeline.script || self.d.focus {
                        self.studio(ui)
                    } else {
                        self.arrange(ui)
                    }
                } else {
                    self.other(ui)
                }
            });
        self.restore_prompt(ctx);
        self.tools_window(ctx);
        self.error_help(ctx);
        if self.p != old {
            if !self.w.skip_record {
                let typing = ctx
                    .input(|i| i.events.iter().any(|e| matches!(e, EventInput::Text(_))))
                    || ctx.input(|i| i.pointer.primary_down());
                self.w.edits.record(old, typing && self.rev == old_rev)
            }
            self.dirty = Some(Instant::now());
        }
        if fmt != self.format || afmt != self.w.lib.audio_format {
            self.w.lib.format = self.format.clone();
            let _ = self.w.lib.save();
        }
    }
}
pub(super) fn check_editor() -> Res<()> {
    let (tx, jobs) = channel();
    let (out, events) = channel();
    let mut editor = Runner::new(tx, events);
    editor.draft = data_dir().join("editor-test.json");

    // Exercise real rodio buffering without requiring a Windows audio device.
    let ctx = Context::default();
    let (sink, mut output) = Sink::new_idle();
    editor.w.lib.volume = 1.;
    editor.w.start(false);
    editor.d.full_render = true;
    editor.attach_live(sink, None);
    assert!(editor.take.is_none() && editor.playing());
    editor.toggle_playback();
    assert_eq!(editor.playback_label(), "Resume listening");
    assert!(!editor.w.control.paused.load(Ordering::Relaxed));
    editor.w.control.push(&vec![12000; 2400]);
    editor.d.monitor.as_ref().unwrap().drain();
    assert!(output.by_ref().take(1000).all(|v| v == 0.));
    editor.w.control.push(&vec![8000; 2400]);
    out.send(Event::Ready(Arc::new(Take::default()), false))
        .unwrap();
    editor.poll(&ctx);
    assert!(!editor.playing() && editor.take.is_some());
    assert!(!editor.d.full_render);
    assert!(editor.w.control.stream.lock().unwrap().is_none());
    assert_eq!(editor.d.monitor.as_ref().unwrap().sink.len(), 2);
    editor.toggle_playback();
    assert!(output.by_ref().take(2000).any(|v| v > 0.));
    editor.toggle_playback();
    assert!(!editor.playing());
    editor.stop_all();
    assert!(editor.d.monitor.is_none());
    let (sink, _idle) = Sink::new_idle();
    editor.w.start(false);
    editor.d.full_render = true;
    editor.attach_live(sink, None);
    editor.toggle_playback();
    out.send(Event::Error("Cancelled".into())).unwrap();
    editor.poll(&ctx);
    assert!(editor.d.monitor.is_none());
    assert!(editor.w.control.stream.lock().unwrap().is_none());
    editor.take = None;
    editor.w.full = None;
    editor.p = Project::default();
    editor.busy = true;
    let mut different = editor.p.clone();
    different.title = "Other project".into();
    assert!(!editor.try_replace(different.clone()));
    assert_ne!(editor.p, different);
    editor.busy = false;
    assert_eq!(project_label("Part 1 - A"), (None, "Part 1 - A"));
    assert_eq!(project_label("1700000000000000000 - Episode").1, "Episode");
    let imported = data_dir().join("foreign-label-test.txt");
    fs::write(&imported, "test")?;
    assert_eq!(project_age(&imported, None), "Just now");
    for _ in 0..3 {
        editor.preview = true;
        editor.selection = "previous take".into();
        assert!(editor.try_replace(Project::default()));
        assert!(!editor.preview && editor.selection.is_empty() && editor.take.is_none());
    }
    editor.pos = 9.;
    editor.preview = true;
    editor.replace(Project::default());
    assert_eq!(editor.pos, 0.);
    assert!(!editor.preview);
    assert_eq!(LayoutPrefs::default().theme, 2);
    assert_eq!(timecode(68.25), "01:08.250");
    let mut p = Project::default();
    p.blocks = paragraphs("Opening\n\nSecond line\n\nClosing", &Block::default());
    p.blocks[1].source.model = 3;
    let plan = Arrangement::new(&p, None);
    assert_eq!(plan.voices.len(), 2);
    assert_eq!(plan.clips[0].lane, plan.clips[2].lane);
    assert!((plan.clips[1].start - plan.clips[0].end - 0.6).abs() < 0.001);
    let t = Take {
        project: p.clone(),
        pcm: vec![1; 96000],
        cues: p
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| Cue {
                block: b.id.clone(),
                text: b.text.clone(),
                start: i * 30000,
                end: i * 30000 + 24000,
            })
            .collect(),
        ..Default::default()
    };
    let actual = Arrangement::new(&p, Some(&t));
    assert_eq!(actual.duration, 4.);
    assert_eq!(actual.clips[1].start, 1.25);
    assert_eq!(actual.clips[1].end, 2.25);
    assert_eq!(actual.voices[1].0, "Alba");
    let muted = std::collections::HashSet::from([lane_key(&p.blocks[1])]);
    let output = monitor_pcm(&t, &muted, 29999, 54001);
    assert_eq!(output[0], 1);
    assert_eq!(output[1], 0);
    assert_eq!(*output.last().unwrap(), 1);
    assert_eq!(t.pcm[30000], 1);
    editor.p = p;
    editor.selection = "abc".into();
    editor.select_clip(1);
    assert!(editor.selection.is_empty());
    editor.select_clip(0);

    let offscreen = restore_window(ViewportBuilder::default(), 999999., 999999., 30000., 20000.);
    assert!(offscreen.position.is_none() && offscreen.inner_size.unwrap().x < 30000.);
    let prefs = LayoutPrefs {
        compact: true,
        theme: 1,
        side: 358.,
        window: Some([11., 32., 1130., 660.]),
        ..Default::default()
    };
    store("test-layout.json", &prefs)?;
    assert!(load::<LayoutPrefs>("test-layout.json") == Some(prefs));
    for light in [false, true] {
        LIGHT.set(light);
        let l = |color: Color32| {
            let color = Rgba::from(color);
            0.2126 * color.r() + 0.7152 * color.g() + 0.0722 * color.b() + 0.05
        };
        for (fg, bg) in [
            (INK, BG),
            (SUB, BG),
            (SUB, CARD),
            (LILAC, CARD),
            (DARK, LILAC),
        ] {
            let (x, y) = (l(shade(fg)), l(shade(bg)));
            assert!(x.max(y) / x.min(y) >= 4.5);
        }
    }
    LIGHT.set(false);
    assert!(!diagnostics(false, false, 2).contains("Narration text"));
    editor.p = Project::default();
    editor.p.blocks[0].text = "One two".into();
    editor.w.cursor = 3;
    editor.insert_break(" [scene] ");
    assert_eq!(editor.p.blocks[0].text, "One [scene]  two");
    editor.p = Project::default();
    editor.p.blocks[0].text = "Café noir".into();
    editor.w.cursor = 4;
    editor.change(0, "insert");
    assert_eq!(editor.p.blocks.len(), 3);
    assert!(editor.p.blocks[1].text.is_empty());
    editor.change(1, "delete");
    assert_eq!(editor.p.blocks[1].text, "noir");
    editor.change(0, "merge");
    editor.w.cursor = 4;
    editor.change(0, "cursor");
    assert_eq!(editor.p.blocks[0].text, "Café");
    editor.reorder(1, 0);
    assert_eq!(editor.p.blocks[0].text, "noir");
    editor.p.blocks[0].locked = true;
    editor.change(0, "delete");
    assert_eq!(editor.p.blocks.len(), 2);
    editor.p = Project::default();
    editor.p.blocks[0].text = "Hello.\n\nGoodbye.".into();
    editor.change(0, "split");
    assert_eq!(editor.p.blocks.len(), 2);
    editor.change(1, "up");
    assert_eq!(editor.p.blocks[0].text, "Goodbye.");
    editor.change(0, "down");
    editor.change(1, "copy");
    assert_eq!(editor.p.blocks.len(), 3);
    editor.change(2, "add");
    assert!(editor.p.blocks[3].text.is_empty());
    editor.change(3, "delete");
    editor.change(1, "merge");
    assert_eq!(editor.p.blocks[1].text, "Goodbye. Goodbye.");
    editor.save();
    assert_eq!(Project::load(&editor.draft)?, editor.p);
    editor.selection = "Goodbye".into();
    editor.ready = true;
    editor.render(true, false, None);
    let Task::Render(preview) = jobs.recv()? else {
        unreachable!()
    };
    assert_eq!(preview.p.blocks[0].text, "Goodbye");
    editor.busy = false;
    editor.change(0, "render");
    let Task::Render(block) = jobs.recv()? else {
        unreachable!()
    };
    assert!(block.force && block.preview);
    assert_eq!(block.p.blocks.len(), 1);
    assert_eq!(block.p.blocks[0].text, "Hello.");
    Ok(())
}
