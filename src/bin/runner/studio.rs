use super::*;
use std::{io::Write, process::Stdio, sync::Mutex};
pub const MODELS: [&str; 4] = [
    "Kokoro · FP32",
    "Kokoro · FP16",
    "Kokoro · INT8",
    "Pocket TTS",
];
pub const FILES: [&str; 3] = ["model.onnx", "model_fp16.onnx", "model_quantized.onnx"];
pub const LANG: [(&str, &str, char); 9] = [
    ("", "English · US", 'a'),
    ("en", "English · UK", 'b'),
    ("es", "Spanish", 'e'),
    ("fr", "French", 'f'),
    ("hi", "Hindi", 'h'),
    ("it", "Italian", 'i'),
    ("ja", "Japanese · kana", 'j'),
    ("pt-br", "Portuguese · Brazil", 'p'),
    ("cmn", "Mandarin", 'z'),
];
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Source {
    pub model: usize,
    pub lang: String,
    pub mix: Vec<(String, u16)>,
}
impl Source {
    pub fn valid(&self) -> bool {
        self.model < 4
            && LANG.iter().any(|l| l.0 == self.lang)
            && self.mix.len() <= 8
            && self
                .mix
                .iter()
                .all(|(id, w)| (1..=100).contains(w) && voices().contains(id))
    }
}
pub static BACKEND: Mutex<String> = Mutex::new(String::new());
pub static BENCH: Mutex<String> = Mutex::new(String::new());
pub fn portable() -> bool {
    static VALUE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| {
        cfg!(windows)
            && binary("Portable.mode").is_file()
            && std::env::var_os("KOKORO_DATA").is_none()
    })
}
pub fn pocket_dir() -> PathBuf {
    if let Some(p) = load::<PathBuf>("Pocket.json").filter(|p| pocket_files(p)) {
        return p;
    }
    let own = data_dir().join("Engines/pocket-tts-english-q8_0");
    if pocket_files(&own) {
        return own;
    }
    let local = assets().join("pocket-tts-english-q8_0");
    if pocket_files(&local) {
        return local;
    }
    if !portable()
        && let Some(base) = std::env::var_os("LOCALAPPDATA")
    {
        let external = PathBuf::from(base).join("Voice AI Rust/models/pocket-tts-english-q8_0");
        if pocket_files(&external) {
            return external;
        }
    }
    own
}
pub fn pocket_ready() -> bool {
    helper_ready("pocket") && pocket_files(&pocket_dir())
}
fn pocket(text: &str, speed: f32, threads: usize, cancel: &AtomicBool) -> Res<Vec<i16>> {
    if !pocket_ready() {
        return Err(
            "Pocket TTS needs the CPU helper, English Q8_0 model and Alba. Open Engine for setup."
                .into(),
        );
    }
    let root = pocket_dir();
    let dir = runtime("pocket");
    let output = data_dir().join(format!("pocket-{}-{}.wav", std::process::id(), uid()));
    let log = output.with_extension("log");
    let result = (|| -> Res<Vec<i16>> {
        let mut command = command(dir.join(POCKET_CLI));
        command
            .current_dir(dir)
            .args([
                "--task",
                "tts",
                "--family",
                "pocket_tts",
                "--backend",
                "cpu",
                "--voice-id",
                "alba",
                "--session-option",
            ])
            .arg(format!(
                "voice_embedding_file={}",
                root.join("embeddings/alba.safetensors").display()
            ))
            .arg("--model")
            .arg(root.join("pocket-tts-english-q8_0.gguf"))
            .arg("--text")
            .arg(text)
            .arg("--out")
            .arg(&output)
            .stdout(Stdio::null())
            .stderr(fs::File::create(&log)?);
        if threads > 0 {
            command.arg("--threads").arg(threads.to_string());
        }
        let mut child = command.spawn()?;
        let start = Instant::now();
        loop {
            if cancel.load(Ordering::Relaxed) || start.elapsed().as_secs() > 300 {
                let _ = child.kill();
                let _ = child.wait();
                return Err(if cancel.load(Ordering::Relaxed) {
                    "Cancelled"
                } else {
                    "Pocket TTS timed out"
                }
                .into());
            }
            if let Some(s) = child.try_wait()? {
                if !s.success() {
                    return Err(format!(
                        "Pocket TTS failed. {}",
                        fs::read_to_string(&log)
                            .unwrap_or_default()
                            .lines()
                            .last()
                            .unwrap_or("Check model and embedding.")
                    )
                    .into());
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        let bytes = fs::read(&output)?;
        if bytes.get(0..4) != Some(b"RIFF")
            || bytes.get(20..28) != Some(&[1, 0, 1, 0, 192, 93, 0, 0])
            || bytes.get(34..36) != Some(&[16, 0])
            || bytes.get(36..40) != Some(b"data")
        {
            return Err("Expected Pocket PCM mono at 24 kHz".into());
        }
        let pcm = decode(&bytes[44..]);
        if speed == 1. || pcm.is_empty() {
            return Ok(pcm);
        }
        Ok((0..(pcm.len() as f32 / speed) as usize)
            .map(|i| {
                let x = i as f32 * speed;
                let j = (x as usize).min(pcm.len() - 1);
                let a = pcm[j] as f32;
                let b = pcm[(j + 1).min(pcm.len() - 1)] as f32;
                (a + (b - a) * x.fract()) as i16
            })
            .collect())
    })();
    let _ = fs::remove_file(output);
    let _ = fs::remove_file(log);
    result
}
pub fn phonemes(text: &str, lang: &str) -> Res<String> {
    if lang == "ja" && text.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) {
        return Err("Use kana for Japanese readings. Kanji needs a reading dictionary.".into());
    }
    let mut child = command(binary(&format!(
        "runner-ipa{}",
        std::env::consts::EXE_SUFFIX
    )))
    .env("NEUPANE_IPA_DIR", runtime("ipa"))
    .arg(lang)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()?;
    child.stdin.take().unwrap().write_all(text.as_bytes())?;
    let out = child.wait_with_output()?;
    let mut p = String::from_utf8(out.stdout)?
        .lines()
        .collect::<Vec<_>>()
        .join(", ");
    if !out.status.success() || p.trim().is_empty() {
        return Err("Language helper unavailable. Open Engine and download Languages.".into());
    }
    for (a, b) in [
        ("(en)", ""),
        (&format!("({lang})"), ""),
        ("tʃ", "ʧ"),
        ("dʒ", "ʤ"),
        ("tɕ", "ʨ"),
        ("ts", "ʦ"),
        ("ä", "a"),
        ("ɫ", "l"),
        ("r", "ɾ"),
        ("χ", "x"),
        ("1", "→"),
        ("2", "↗"),
        ("3", "↓"),
        ("4", "↘"),
        ("5", ""),
    ] {
        p = p.replace(a, b)
    }
    Ok(p)
}
impl Engine {
    pub fn speak(
        &mut self,
        b: &Block,
        text: &str,
        job: &Render,
        report: &impl Fn(String),
    ) -> Res<Vec<i16>> {
        let id = b.source.model;
        let cfg = job.config;
        if id == 3 {
            self.model = None;
            *BACKEND.lock().unwrap() = "Pocket TTS · CPU · Alba".into();
            return pocket(text, b.speed, cfg.threads, &job.cancel);
        }
        let root = assets();
        let voice_ok = |name: &str| {
            root.join(format!("voices/{name}.bin"))
                .metadata()
                .is_ok_and(|m| m.len() == 522240)
        };
        let mut required: Vec<_> = b.source.mix.iter().map(|(n, _)| n.as_str()).collect();
        if required.is_empty() {
            required.push(&b.voice);
            if b.blend > 0 {
                required.push(&b.second)
            }
        }
        if let Some(name) = required.into_iter().find(|n| !voice_ok(n)) {
            return Err(format!(
                "Open Engine → Manage individual voices to download or repair {}.",
                pretty(name)
            )
            .into());
        }
        let path = root.join("models").join(FILES[id]);
        if !binary(ORT_LIBRARY).is_file() {
            return Err("Missing ONNX Runtime. Reinstall Neupane TTS.".into());
        }
        let key = (cfg, path.clone());
        let mut fallback = String::new();
        loop {
            if self.model.as_ref().is_none_or(|v| v.0 != key) {
                self.model = None;
                if !path.is_file() {
                    return Err(format!("Install {} in Engine first.", MODELS[id]).into());
                }
                report(format!("Loading {}", MODELS[id]));
                let gpu = cfg!(windows) && cfg.gpu && id == 0 && fallback.is_empty();
                if cfg.gpu && id != 0 {
                    fallback = "DirectML requires FP32".into()
                }
                let load_model = |p: &Path, g| {
                    self.rt
                        .block_on(KokoroTts::runner(
                            p,
                            &assets().join("voices"),
                            g,
                            cfg.threads,
                        ))
                        .map_err(Into::<Box<dyn std::error::Error>>::into)
                };
                let engine = if gpu {
                    match model_for(true).and_then(|p| load_model(&p, true)) {
                        Ok(e) => e,
                        Err(e) => {
                            fallback = e.to_string();
                            continue;
                        }
                    }
                } else {
                    load_model(&path, false)?
                };
                *BACKEND.lock().unwrap() = format!(
                    "{} · {}{}",
                    MODELS[id],
                    if gpu { "DirectML" } else { "CPU" },
                    if fallback.is_empty() {
                        String::new()
                    } else {
                        format!(" · Fallback: {fallback}")
                    }
                );
                self.model = Some((key.clone(), engine, gpu));
            }
            let (_, model, gpu) = self.model.as_ref().unwrap();
            let samples = if b.source.mix.is_empty() && b.source.lang.is_empty() {
                self.rt.block_on(model.mixed(
                    text,
                    &b.voice,
                    &b.second,
                    b.blend as f32 / 100.,
                    b.speed,
                ))
            } else {
                let ipa = if b.source.lang.is_empty() {
                    None
                } else {
                    Some(phonemes(text, &b.source.lang)?)
                };
                let mut parts = b.source.mix.clone();
                if parts.is_empty() {
                    parts.push((b.voice.clone(), 100 - b.blend as u16));
                    if b.blend > 0 {
                        parts.push((b.second.clone(), b.blend as u16))
                    }
                }
                self.rt
                    .block_on(model.ensemble(text, ipa.as_deref(), &parts, b.speed))
            };
            match samples {
                Err(e) if *gpu => {
                    fallback = e.to_string();
                    self.model = None;
                    continue;
                }
                other => {
                    return Ok(other?
                        .into_iter()
                        .map(|x| (x.clamp(-1., 1.) * 32767.) as i16)
                        .collect());
                }
            }
        }
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GlobalMemoryStatusEx(buf: *mut u64) -> i32;
}
#[cfg(target_os = "macos")]
pub fn monitor() -> String {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    format!("Apple silicon  ·  {cores} logical CPUs")
}
#[cfg(windows)]
pub fn monitor() -> String {
    static PRIOR: Mutex<(u64, u64)> = Mutex::new((0, 0));
    let (mut idle, mut kernel, mut user) = (0, 0, 0);
    let mut ram = [0u64; 8];
    ram[0] = 64;
    if unsafe {
        GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0
            || GlobalMemoryStatusEx(ram.as_mut_ptr()) == 0
    } {
        return "System counters unavailable".into();
    }
    let mut old = PRIOR.lock().unwrap();
    let now = kernel + user;
    let d = now.saturating_sub(old.0);
    let busy = d.saturating_sub(idle.saturating_sub(old.1)) as f32 * 100. / d.max(1) as f32;
    *old = (now, idle);
    format!(
        "System CPU {busy:.0}%    ·    RAM {:.1} / {:.1} GB",
        (ram[1] - ram[2]) as f64 / 1e9,
        ram[1] as f64 / 1e9
    )
}
pub fn new_job() -> Render {
    Render {
        p: Project::default(),
        config: Config {
            gpu: false,
            threads: 4,
        },
        batch: false,
        control: Arc::default(),
        force: false,
        preview: true,
        cancel: Arc::default(),
    }
}
pub fn benchmark(mut job: Render, report: &impl Fn(String)) -> Res<String> {
    job.p.blocks.truncate(1);
    job.p.blocks[0] = job.p.blocks[0].fresh();
    job.p.blocks[0].text =
        "Every good story begins with a question. Where will this journey take us?".into();
    job.p.blocks[0].source.lang.clear();
    job.force = true;
    let mut e = Engine::new();
    let mut rows = vec![];
    for run in ["First", "Repeat"] {
        let _ = monitor();
        let start = Instant::now();
        let take = e.render(&job, report)?;
        let t = start.elapsed().as_secs_f32();
        rows.push(format!(
            "{run}   {t:.2} s / {:.2} s audio   ·   {:.3} RTF   ·   {}",
            take.seconds(),
            t / take.seconds(),
            monitor()
        ));
    }
    let s = format!(
        "{}   ·   {} threads (0 = auto)\n{}",
        BACKEND.lock().unwrap(),
        job.config.threads,
        rows.join("\n")
    );
    atomic(&data_dir().join("Benchmark.txt"), s.as_bytes())?;
    Ok(s)
}
pub fn words(t: &Take, cues: &[Cue]) -> Res<Vec<Cue>> {
    validate_cues(cues, t.pcm.len())?;
    let mut result = vec![];
    for c in cues {
        let tokens: Vec<_> = c.text.split_whitespace().collect();
        let n = tokens.len();
        if n == 0 || n > (c.end - c.start) / 24 {
            return Err("Caption too short for word timings.".into());
        }
        let sum = tokens.iter().map(|s| s.chars().count() + 1).sum::<usize>();
        let span = (c.end - c.start) as f64;
        let radius = ((span / n as f64 * 0.34) as usize).min(3600);
        // Clear gaps are stronger evidence than the number of letters, especially
        // for short isolated words. Discard initial and trailing room tone.
        let mut gaps = Vec::new();
        let mut last_loud = None;
        for (k, frame) in t.pcm[c.start..c.end].chunks(240).enumerate() {
            if frame
                .iter()
                .map(|x| x.unsigned_abs() as usize)
                .sum::<usize>()
                > frame.len() * 105
            {
                if let Some(prev) = last_loud
                    && k > prev + 10
                {
                    gaps.push((k - prev, c.start + 120 * (prev + 1 + k)));
                }
                last_loud = Some(k);
            }
        }
        gaps.sort_unstable_by_key(|g| std::cmp::Reverse(g.0));
        gaps.truncate(n - 1);
        gaps.sort_unstable_by_key(|g| g.1);
        let mut cursor = c.start;
        let mut done = 0;
        for (i, token) in tokens.iter().enumerate() {
            done += token.chars().count() + 1;
            let ideal = c.start + (span * done as f64 / sum as f64) as usize;
            let end = if i + 1 == n {
                c.end
            } else if gaps.len() == n - 1 {
                gaps[i].1
            } else {
                let lo = (cursor + 24).max(ideal.saturating_sub(radius));
                let hi = (ideal + radius).min(c.end - (n - i - 1) * 24);
                if hi <= lo {
                    ideal.clamp(cursor + 24, c.end - (n - i - 1) * 24)
                } else {
                    (lo..=hi)
                        .step_by(96)
                        .min_by_key(|&k| {
                            let window =
                                &t.pcm[k.saturating_sub(192).max(c.start)..(k + 192).min(c.end)];
                            window
                                .iter()
                                .map(|v| v.unsigned_abs() as usize)
                                .sum::<usize>()
                                / window.len()
                                + k.abs_diff(ideal) / 12
                        })
                        .unwrap()
                }
            };
            result.push(Cue {
                block: c.block.clone(),
                start: cursor,
                end,
                text: token.to_string(),
            });
            cursor = end;
        }
    }
    validate_cues(&result, t.pcm.len())?;
    Ok(result)
}
