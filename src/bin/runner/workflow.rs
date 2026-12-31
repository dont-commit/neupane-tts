use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Library {
    pub presets: BTreeMap<String, data::Style>,
    pub favorites: Vec<String>,
    pub recent: Vec<String>,
    pub phrase: String,
    pub format: String,
    pub audio_format: String,
    pub dir: PathBuf,
    pub template: String,
    pub batch_template: String,
    pub cache_mb: usize,
    pub history_limit: usize,
    pub memory_mb: usize,
    pub volume: f32,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            presets: Default::default(),
            favorites: vec![],
            recent: vec![],
            phrase: "What happens when the lights go out over the city?".into(),
            format: "wav".into(),
            audio_format: "wav".into(),
            dir: PathBuf::new(),
            template: "{title}".into(),
            batch_template: "{number} - {title}".into(),
            cache_mb: 2048,
            history_limit: 0,
            memory_mb: 512,
            volume: 1.,
        }
    }
}
impl Library {
    pub fn load() -> Self {
        load("Library.json").unwrap_or_default()
    }
    pub fn save(&self) -> Res<()> {
        store("Library.json", self)
    }
    pub fn remember(&mut self, n: &str) {
        self.recent.retain(|s| s != n);
        self.recent.insert(0, n.into());
        self.recent.truncate(10)
    }
    pub fn import(&mut self, path: &Path) -> Res<()> {
        let presets: BTreeMap<String, data::Style> = serde_json::from_slice(&fs::read(path)?)?;
        if presets
            .iter()
            .any(|(k, v)| k.trim().is_empty() || !v.valid())
        {
            return Err("Invalid preset file".into());
        }
        for (mut k, v) in presets {
            while self.presets.contains_key(&k) {
                k += " copy"
            }
            self.presets.insert(k, v);
        }
        Ok(())
    }
    pub fn filtered(
        &self,
        names: &[String],
        query: &str,
        region: &str,
        gender: &str,
        list: usize,
    ) -> Vec<String> {
        let source = match list {
            1 => &self.favorites,
            2 => &self.recent,
            _ => names,
        };
        source
            .iter()
            .filter(|n| names.contains(n))
            .filter(|n| {
                let text = pretty(n);
                (region == "All" || text.contains(&format!(" {region} ")))
                    && (gender == "All" || text.ends_with(gender))
                    && format!("{text} {n}")
                        .to_lowercase()
                        .contains(&query.trim().to_lowercase())
            })
            .cloned()
            .collect()
    }
}
pub fn load<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_slice(&fs::read(data_dir().join(name)).ok()?).ok()
}
pub fn store<T: Serialize>(name: &str, obj: &T) -> Res<()> {
    atomic(&data_dir().join(name), &serde_json::to_vec_pretty(obj)?)
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct FileJob {
    #[serde(default)]
    pub voice: String,
    pub path: PathBuf,
    pub number: usize,
    pub state: String,
}
#[derive(Default, Clone, Serialize, Deserialize, Debug)]
pub struct Queue {
    pub rows: Vec<FileJob>,
    pub dir: PathBuf,
    pub ext: String,
    pub template: String,
    pub base: Option<Project>,
}
impl Queue {
    pub fn add(&mut self, path: PathBuf) {
        let number = self.rows.iter().map(|r| r.number).max().unwrap_or_default() + 1;
        self.rows.push(FileJob {
            voice: String::new(),
            path,
            number,
            state: "Pending".into(),
        })
    }
    pub fn save(&self) -> Res<()> {
        store("Queue.json", self)
    }
    pub fn reset(&mut self) {
        for f in &mut self.rows {
            f.state = "Pending".into()
        }
    }
    pub fn retry(&mut self) {
        for f in &mut self.rows {
            if f.state.starts_with("Failed") || f.state == "Rendering" {
                f.state = "Pending".into()
            }
        }
    }
    pub fn outputs(&self, row: &FileJob) -> Res<(PathBuf, PathBuf)> {
        if !matches!(self.ext.as_str(), "wav" | "flac" | "mp3") {
            return Err("Invalid audio format".into());
        }
        let mut name = output_name(
            &self.template,
            &row.path.file_stem().unwrap_or_default().to_string_lossy(),
            row.number,
        )?;
        if !row.voice.is_empty() {
            if !voices().contains(&row.voice) {
                return Err("Invalid batch voice".into());
            }
            name += &format!(" - {}", row.voice)
        }
        Ok((
            self.dir.join(format!("{name}.{}", self.ext)),
            self.dir.join(format!("{name}.srt")),
        ))
    }
    pub fn validate_names(&self, rows: &[FileJob]) -> Res<()> {
        let mut names = std::collections::HashSet::new();
        for row in rows {
            let (audio, _) = self.outputs(row)?;
            if !names.insert(audio.to_string_lossy().to_lowercase()) {
                return Err("Duplicate filenames. Include {number} in the template.".into());
            }
        }
        Ok(())
    }
    pub fn summary(&self) -> String {
        let count = |s: &str| self.rows.iter().filter(|r| r.state.starts_with(s)).count();
        format!(
            "{} saved   ·   {} skipped   ·   {} failed   ·   {} pending",
            count("Saved"),
            count("Skipped"),
            count("Failed"),
            count("Pending")
        )
    }
}
#[derive(Default)]
pub struct Control {
    pub stream: std::sync::Mutex<Option<Sender<Vec<i16>>>>,
    pub paused: AtomicBool,
    pub fraction: std::sync::atomic::AtomicUsize,
    pub queue: std::sync::Mutex<Queue>,
    pub current: std::sync::Mutex<(String, usize, usize)>,
}
impl Control {
    pub fn push(&self, samples: &[i16]) {
        if let Some(tx) = self.stream.lock().unwrap().as_ref() {
            let _ = tx.send(samples.to_vec());
        }
    }
    pub fn wait(&self, cancel: &AtomicBool) -> Res<()> {
        while self.paused.load(Ordering::Relaxed) && !cancel.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(60))
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("Cancelled".into());
        }
        Ok(())
    }
}
pub fn files_in(dir: &str) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(data_dir().join(dir))
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.is_file())
        .collect();
    v.sort();
    v
}
pub fn usage(dir: &str) -> u64 {
    files_in(dir)
        .iter()
        .filter_map(|p| p.metadata().ok())
        .map(|m| m.len())
        .sum()
}
pub fn trim_storage(lib: &Library, active: &Project) -> Res<()> {
    let mut cache = files_in("Cache");
    let mut bytes = usage("Cache");
    cache.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
    for path in cache {
        if bytes <= lib.cache_mb as u64 * 1048576 {
            break;
        }
        if valid_hash(&path.file_name().unwrap().to_string_lossy()) {
            bytes = bytes.saturating_sub(path.metadata()?.len());
            fs::remove_file(path)?
        }
    }
    if lib.history_limit > 0 {
        for p in files_in("History")
            .iter()
            .rev()
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .skip(lib.history_limit)
        {
            if Project::load(p).is_ok_and(|p| !p.speech_eq(active)) {
                for ext in ["wav", "srt", "json"] {
                    let f = p.with_extension(ext);
                    if f.exists() {
                        fs::remove_file(f)?
                    }
                }
            }
        }
    }
    Ok(())
}
pub fn backup(path: &Path) -> Res<()> {
    if path.is_file() {
        let dir = data_dir().join("Recovery");
        fs::create_dir_all(&dir)?;
        let valid = Project::load(path).is_ok();
        fs::copy(
            path,
            dir.join(format!(
                "{}.{}",
                stamp(),
                if valid { "json" } else { "damaged" }
            )),
        )?;
        for old in files_in("Recovery")
            .iter()
            .rev()
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .skip(12)
        {
            fs::remove_file(old)?
        }
    }
    Ok(())
}
pub struct Edits {
    pub undo: Vec<Project>,
    pub redo: Vec<Project>,
    last: Instant,
    grouping: bool,
}
impl Default for Edits {
    fn default() -> Self {
        Self {
            undo: vec![],
            redo: vec![],
            last: Instant::now(),
            grouping: false,
        }
    }
}
impl Edits {
    pub fn record(&mut self, p: Project, group: bool) {
        if !group
            || !self.grouping
            || self.undo.is_empty()
            || !self.redo.is_empty()
            || self.last.elapsed() > Duration::from_millis(600)
        {
            self.undo.push(p);
            if self.undo.len() > 64 {
                self.undo.remove(0);
            }
        }
        self.grouping = group;
        self.redo.clear();
        self.last = Instant::now()
    }
    pub fn step(&mut self, p: &mut Project, redo: bool) -> bool {
        self.grouping = false;
        let (src, dest) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(old) = src.pop() {
            dest.push(std::mem::replace(p, old));
            true
        } else {
            false
        }
    }
}
