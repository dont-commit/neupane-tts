use super::*;

#[derive(Default, Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub gpu: bool,
    pub threads: usize,
}
pub struct Render {
    pub control: Arc<Control>,
    pub batch: bool,
    pub p: Project,
    pub config: Config,
    pub force: bool,
    pub preview: bool,
    pub cancel: Arc<AtomicBool>,
}
pub enum Task {
    Manage(String, bool, Arc<AtomicBool>),
    Benchmark(Render),
    Reset,
    Bundle(Arc<Take>, Bundle),
    Render(Render),
    Batch(Render, Vec<PathBuf>, PathBuf, String),
    Install(Pack, Arc<AtomicBool>),
    Export(Arc<Take>, PathBuf),
    Import(PathBuf, Project, Block),
}
pub enum Event {
    Progress(String),
    Ready(Arc<Take>, bool),
    Done(String),
    Installed(Pack),
    Error(String),
    Imported(Project),
}
pub fn assets() -> PathBuf {
    std::env::var_os("KOKORO_ASSETS")
        .map(PathBuf::from)
        .or_else(|| load("AssetRoot.json"))
        .unwrap_or_else(|| {
            if portable() {
                return data_dir().join("Assets");
            }
            let dir = binary("..").canonicalize().unwrap();
            if dir.join("Cargo.toml").is_file() && dir.join("models/model.onnx").is_file() {
                dir
            } else {
                data_dir().join("Assets")
            }
        })
}
pub fn entries() -> impl Iterator<Item = (&'static str, u64, &'static str, PathBuf)> {
    let root = assets();
    CATALOG
        .lines()
        .chain(include_str!("../../../assets/variants.txt").lines())
        .map(move |line| {
            let mut cols = line.split_whitespace();
            let hash = cols.next().unwrap();
            let n = cols.next().unwrap().parse().unwrap();
            let remote = cols.next().unwrap();
            (
                hash,
                n,
                remote,
                root.join(remote.replace("onnx/", "models/")),
            )
        })
}
pub fn installed() -> bool {
    entries()
        .take(55)
        .all(|(_, n, _, p)| p.metadata().is_ok_and(|m| m.len() == n))
}
pub fn install(cancel: &AtomicBool, report: &impl Fn(String)) -> Res<()> {
    manage("", false, cancel, report)
}
pub fn manage(only: &str, remove: bool, cancel: &AtomicBool, report: &impl Fn(String)) -> Res<()> {
    let items: Vec<_> = entries()
        .enumerate()
        .filter(|(i, x)| {
            if only.is_empty() {
                *i < 55
            } else {
                x.2 == only
            }
        })
        .collect();
    if items.is_empty() {
        return Err("Unknown asset".into());
    }
    let total = items.len();
    for (i, (_, (hash, n, remote, path))) in items.into_iter().enumerate() {
        if remove {
            if !matches_file(&path, n, hash, cancel)? {
                return Err("Modified files cannot be removed by Runner.".into());
            }
            fs::remove_file(path)?;
            continue;
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("Cancelled".into());
        }
        let url = format!(
            "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/{remote}"
        );
        fetch(
            &path,
            &url,
            n,
            hash,
            &format!("{remote}   ·   {}/{total}", i + 1),
            cancel,
            report,
        )?;
    }
    Ok(())
}
pub fn key(b: &Block, text: &str, c: Config) -> String {
    if b.source != Source::default() {
        return digest(&serde_json::to_vec(&("runner-v13", text, b.style(), c)).unwrap());
    }
    digest(
        &serde_json::to_vec(&("runner-v11", text, &b.voice, &b.second, b.blend, b.speed, c))
            .unwrap(),
    )
}
pub struct Engine {
    pub rt: tokio::runtime::Runtime,
    pub(super) model: Option<((Config, PathBuf), KokoroTts, bool)>,
}
impl Engine {
    pub fn new() -> Self {
        Self {
            rt: tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap(),
            model: None,
        }
    }
    pub fn render(&mut self, job: &Render, report: &impl Fn(String)) -> Res<Take> {
        job.p.validate()?;
        let lib = Library::load();
        let limit = lib.memory_mb.clamp(16, 2048) * 524288;
        let mut take = Take {
            project: job.p.clone(),
            name: job.p.name(),
            ..Default::default()
        };
        if job.preview {
            take.name.push_str("-preview")
        }
        let count = job
            .p
            .blocks
            .iter()
            .filter(|b| !b.text.trim().is_empty())
            .count();
        if count == 0 {
            return Err("Write some text first.".into());
        }
        let cache = data_dir().join("Cache");
        let vault = data_dir().join("Takes");
        fs::create_dir_all(&cache)?;
        fs::create_dir_all(&vault)?;
        let mut gap = 0.;
        let mut done = 0;
        for (index, b) in job.p.blocks.iter().enumerate() {
            if b.text.trim().is_empty() {
                continue;
            }
            job.control.fraction.store(0, Ordering::Relaxed);
            *job.control.current.lock().unwrap() = (b.id.clone(), done, count);
            job.control.wait(&job.cancel)?;
            report(format!(
                "Block {} of {count}   ·   {}",
                done + 1,
                b.style().name()
            ));
            let old = b
                .version()
                .filter(|v| b.locked || (!job.force && b.matches(v, &job.p.dictionary)));
            if b.locked && job.force {
                return Err("Unlock this block before replacing its audio.".into());
            }
            if !job.batch && gap > 0. {
                job.control.push(&vec![0; (gap * 24000.) as usize])
            }
            let (mut pcm, mut cues) = if let Some(v) = old {
                take.reused += 1;
                {
                    let audio = v.read()?;
                    job.control.push(&audio);
                    (audio, v.cues.clone())
                }
            } else {
                let mut pcm = vec![];
                let mut cues = vec![];
                let mut reused = true;
                let lines = script::lines(b, &job.p.dictionary)?;
                for (j, (original, t, delay)) in lines.iter().enumerate() {
                    if *delay > 0 {
                        if pcm.len() + take.pcm.len() + delay > limit {
                            return Err("Audio buffer limit reached.".into());
                        }
                        job.control.push(&vec![0; *delay]);
                        pcm.resize(pcm.len() + delay, 0);
                    }
                    if t.is_empty() {
                        continue;
                    }
                    let mut input = t.trim();
                    let start = pcm.len();
                    while !input.is_empty() {
                        job.control.wait(&job.cancel)?;
                        let end = if input.len() > 850 {
                            let hard = input.floor_char_boundary(850);
                            input[..hard].rfind(' ').filter(|i| *i > 0).unwrap_or(hard)
                        } else {
                            input.len()
                        };
                        let boundary = pcm.len();
                        let (chunk, next) = input.split_at(end);
                        input = next.trim_start();
                        let file = cache.join(key(b, chunk, job.config));
                        if !job.force
                            && let Ok(bytes) = fs::read(&file)
                            && !bytes.is_empty()
                            && bytes.len() % 2 == 0
                        {
                            pcm.extend(decode(&bytes))
                        } else {
                            reused = false;
                            report(format!(
                                "Block {} of {count}   ·   Sentence {} of {}",
                                done + 1,
                                j + 1,
                                lines.len()
                            ));
                            let decoded = self.speak(b, chunk, job, report)?;
                            if decoded.is_empty() {
                                return Err(format!("No speech in block {}", index + 1).into());
                            }
                            atomic(&file, &raw(&decoded))?;
                            pcm.extend(decoded)
                        }
                        job.control.push(&pcm[boundary..]);
                        if pcm.len() + take.pcm.len() > limit {
                            return Err("Audio buffer limit reached. Raise it in Engine or split your project.".into());
                        }
                    }
                    job.control
                        .fraction
                        .store((j + 1) * 10000 / lines.len(), Ordering::Relaxed);
                    cues.push(Cue {
                        block: b.id.clone(),
                        start,
                        end: pcm.len(),
                        text: original.trim().to_string(),
                    });
                }
                validate_cues(&cues, pcm.len())?;
                if reused {
                    take.reused += 1
                }
                if job.force || (!job.preview && !job.batch) {
                    let bytes = raw(&pcm);
                    let audio = digest(&bytes);
                    let file = vault.join(&audio);
                    if !matches_file(&file, bytes.len() as u64, &audio, &job.cancel)? {
                        atomic(&file, &bytes)?
                    }
                    take.project.blocks[index].add_version(Version {
                        rules: b.rules.clone(),
                        style: b.style(),
                        text: b.text.clone(),
                        dict: job.p.dictionary.clone(),
                        config: job.config,
                        audio,
                        cues: cues.clone(),
                    });
                }
                (pcm, cues)
            };
            job.control.wait(&job.cancel)?;
            for c in &mut cues {
                c.block = b.id.clone()
            }
            if take.pcm.len() + pcm.len() + (gap * 24000.) as usize > limit {
                return Err("Audio buffer limit reached.".into());
            }
            // Keep the gain of approved lines independent of other blocks.
            if job.p.normalize {
                normalize_pcm(&mut pcm);
            }
            take.append(&pcm, &cues, gap);
            gap = b.gap;
            job.control.fraction.store(0, Ordering::Relaxed);
            done += 1;
            *job.control.current.lock().unwrap() = (String::new(), done, count);
        }
        if !job.preview {
            take.master()?
        }
        let signature = digest(&serde_json::to_vec(&take.cues)?);
        if job.p.caption_key == signature && valid_edits(&take.cues, &job.p.captions) {
            take.cues = job.p.captions.clone()
        }
        take.project.caption_key = signature;
        take.project.captions = take.cues.clone();
        take.srt = String::from_utf8(captions(&take.cues, take.pcm.len(), "srt")?)?;
        take.finish(false);
        Ok(take)
    }
    pub fn handle(&mut self, task: Task, report: &impl Fn(String)) -> Res<Event> {
        let ev = match task {
            Task::Reset => {
                self.model = None;
                Event::Done("Asset folder changed".into())
            }
            Task::Benchmark(j) => {
                let text = benchmark(j, report)?;
                *BENCH.lock().unwrap() = text;
                Event::Done("Benchmark saved in diagnostics".into())
            }
            Task::Manage(id, remove, cancel) => {
                self.model = None;
                manage(&id, remove, &cancel, report)?;
                Event::Done(format!(
                    "{id} {}",
                    if remove { "removed" } else { "verified" }
                ))
            }
            Task::Install(pack, cancel) => {
                self.model = None;
                setup(pack, &cancel, report)?;
                Event::Installed(pack)
            }
            Task::Export(t, p) => {
                t.export(&p)?;
                Event::Done(format!(
                    "Saved {}",
                    p.file_name().unwrap_or_default().to_string_lossy()
                ))
            }
            Task::Import(path, p, b) => Event::Imported(import(&path, &p, &b)?),
            Task::Render(job) => {
                let take = self.render(&job, report)?;
                if !job.preview {
                    take.record()?;
                    trim_storage(&Library::load(), &take.project)?
                }
                Event::Ready(Arc::new(take), job.preview)
            }
            Task::Batch(mut job, files, out, format) => {
                let control = job.control.clone();
                {
                    let mut q = control.queue.lock().unwrap();
                    if q.rows.is_empty() {
                        for f in files {
                            q.add(f)
                        }
                        q.dir = out;
                        q.ext = format;
                        q.template = Library::default().batch_template;
                        q.base = Some(job.p.clone())
                    }
                    q.validate_names(&q.rows)?;
                    q.save()?;
                }
                let base = job.p.clone();
                job.batch = true;
                loop {
                    job.control.wait(&job.cancel)?;
                    let (row, outputs, total) = {
                        let mut q = control.queue.lock().unwrap();
                        let Some(i) = q.rows.iter().position(|r| r.state == "Pending") else {
                            break;
                        };
                        q.rows[i].state = "Rendering".into();
                        q.save()?;
                        (q.rows[i].clone(), q.outputs(&q.rows[i]), q.rows.len())
                    };
                    let run = (|| -> Res<&str> {
                        let (audio, sub) = outputs?;
                        if audio.exists() && sub.exists() {
                            return Ok("Skipped");
                        }
                        if audio.exists() || sub.exists() {
                            return Err("Incomplete output pair. Move existing file first.".into());
                        }
                        let mut template =
                            base.blocks.first().ok_or("Missing queue settings")?.fresh();
                        if !row.voice.is_empty() {
                            template.source = Source::default();
                            template.voice = row.voice.clone();
                            template.blend = 0;
                        }
                        job.p = import(&row.path, &base, &template)?;
                        let t = self.render(&job, &|s| {
                            report(format!("File {} / {total}   ·   {s}", row.number))
                        })?;
                        t.export(&audio)?;
                        if let Err(e) = t.export(&sub) {
                            let _ = fs::remove_file(&audio);
                            return Err(e);
                        }
                        Ok("Saved")
                    })();
                    let mut q = control.queue.lock().unwrap();
                    let item = q.rows.iter_mut().find(|f| f.number == row.number).unwrap();
                    item.state = match run {
                        Ok(s) => s.into(),
                        Err(_) if job.cancel.load(Ordering::Relaxed) => "Pending".into(),
                        Err(e) => format!("Failed · {e}"),
                    };
                    q.save()?;
                    report(q.summary());
                }
                let q = control.queue.lock().unwrap();
                let errors = q
                    .rows
                    .iter()
                    .filter(|r| r.state.starts_with("Failed"))
                    .map(|r| format!("{} {}", r.path.display(), r.state))
                    .collect::<Vec<_>>();
                if !errors.is_empty() {
                    fs::write(
                        q.dir.join(format!("errors-{}.txt", stamp())),
                        errors.join("\n"),
                    )?
                }
                Event::Done(q.summary())
            }
            Task::Bundle(t, plan) => {
                plan.save(&t)?;
                Event::Done(format!("Exported {} files", plan.paths(&t)?.len()))
            }
        };
        Ok(ev)
    }
}
pub fn worker(rx: Receiver<Task>, tx: Sender<Event>, ctx: Context) {
    let mut e = Engine::new();
    for task in rx {
        let report = |s| {
            let _ = tx.send(Event::Progress(s));
            ctx.request_repaint();
        };
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| e.handle(task, &report)));
        let event = match result {
            Ok(Ok(ev)) => ev,
            Ok(Err(err)) => Event::Error(err.to_string()),
            Err(_) => {
                e.model = None;
                Event::Error("Operation failed. Check input and try CPU mode.".into())
            }
        };
        let _ = tx.send(event);
        ctx.request_repaint();
    }
}

/// Only applies to the pinned FP32 graph. Convert six 1D transposed convolutions
/// to equivalent height-one 2D ops, preserving all weights. See tools/derive-dml.cjs.
pub fn model_for(gpu: bool) -> Res<PathBuf> {
    let path = assets().join("models/model.onnx");
    if !gpu {
        return Ok(path);
    }
    let target = data_dir().join("directml-v1.onnx");
    let expected = "b2cbf9e8af2f8019e824350067bba11d378e4682605cecc2db1b4f7639568564";
    if target.is_file() && digest(&fs::read(&target)?) == expected {
        return Ok(target);
    }
    let bytes = fs::read(path)?;
    if digest(&bytes) != CATALOG.split_whitespace().next().unwrap() {
        return Err("DirectML requires the original verified model.".into());
    }
    let mut result = Vec::with_capacity(bytes.len() + 8192);
    let mut prev = 0;
    for row in include_str!("../../../assets/directml.txt").lines() {
        let mut fields = row.split_whitespace();
        let start: usize = fields.next().unwrap().parse()?;
        let n: usize = fields.next().unwrap().parse()?;
        let hex = fields.next().unwrap();
        result.extend_from_slice(&bytes[prev..start]);
        prev = start + n;
        for i in (0..hex.len()).step_by(2) {
            result.push(u8::from_str_radix(&hex[i..i + 2], 16)?)
        }
    }
    result.extend_from_slice(&bytes[prev..]);
    if digest(&result) != expected {
        return Err("DirectML graph validation failed".into());
    }
    atomic(&target, &result)?;
    Ok(target)
}
