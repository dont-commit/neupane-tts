use super::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;

pub const CATALOG: &str = include_str!("../../../assets/catalog.txt");
pub fn voices() -> Vec<String> {
    CATALOG
        .lines()
        .filter_map(|s| {
            s.split_once("voices/")
                .map(|(_, p)| p.trim_end_matches(".bin").to_owned())
        })
        .collect()
}
pub fn pretty(s: &str) -> String {
    let (region, name) = s.split_once('_').unwrap_or(("", "unknown"));
    let country = match region.chars().next() {
        Some('a') => "US",
        Some('b') => "UK",
        Some('e') => "ES",
        Some('f') => "FR",
        Some('h') => "IN",
        Some('i') => "IT",
        Some('p') => "BR",
        Some('z') => "CN",
        Some('j') => "JP",
        _ => "?",
    };
    format!(
        "{}{}   ·   {} {}",
        name.chars().next().unwrap_or('?').to_ascii_uppercase(),
        name.chars().skip(1).collect::<String>(),
        country,
        if region.ends_with('f') { "F" } else { "M" }
    )
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Block {
    pub source: Source,
    pub rules: Rules,
    pub id: String,
    pub speaker: String,
    pub versions: Vec<Version>,
    pub chosen: Option<usize>,
    pub locked: bool,
    pub text: String,
    pub voice: String,
    pub second: String,
    pub blend: u8,
    pub speed: f32,
    pub gap: f32,
}
impl Default for Block {
    fn default() -> Self {
        Self {
            source: Source::default(),
            rules: Rules::default(),
            id: uid(),
            speaker: String::new(),
            versions: vec![],
            chosen: None,
            locked: false,
            text: String::new(),
            voice: "af_heart".into(),
            second: "af_bella".into(),
            blend: 0,
            speed: 1.,
            gap: 0.6,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Project {
    pub master: Master,
    pub quality: Quality,
    pub chapters: std::collections::BTreeMap<String, String>,
    pub schema: u32,
    pub speakers: std::collections::BTreeMap<String, Style>,
    pub target: u32,
    pub captions: Vec<Cue>,
    pub caption_key: String,
    pub title: String,
    pub blocks: Vec<Block>,
    pub dictionary: String,
    pub normalize: bool,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            master: Master::default(),
            quality: Quality::default(),
            chapters: Default::default(),
            schema: 2,
            speakers: Default::default(),
            target: 0,
            captions: vec![],
            caption_key: String::new(),
            title: String::new(),
            blocks: vec![Block::default()],
            dictionary: String::new(),
            normalize: true,
        }
    }
}
impl Project {
    pub fn validate(&self) -> Res<()> {
        let names = voices();
        if !self.quality.valid()
            || self.master.lead > 5000
            || self.master.tail > 5000
            || self.master.fade > 5000
            || !(-36.0..=-5.0).contains(&self.master.lufs)
            || !(-12.0..=0.0).contains(&self.master.ceiling)
        {
            return Err("Unsupported output or processing settings.".into());
        }
        if self.speakers.values().any(|v| !v.valid()) {
            return Err("Invalid speaker".into());
        }
        if self.blocks.is_empty() || self.blocks.len() > 10000 {
            return Err("Expected 1 to 10,000 blocks".into());
        }
        for b in &self.blocks {
            if b.chosen.is_some_and(|i| i >= b.versions.len()) {
                return Err("Invalid take selection".into());
            }
            if b.locked && b.version().is_none() {
                return Err("Missing approved take".into());
            }
            for v in &b.versions {
                if !v.style.valid() || !valid_hash(&v.audio) {
                    return Err("Invalid take metadata".into());
                }
            }
            if !b.source.valid()
                || !names.contains(&b.voice)
                || !names.contains(&b.second)
                || b.blend > 100
                || !(0.65..=1.5).contains(&b.speed)
                || !(0.0..=10.).contains(&b.gap)
            {
                return Err("Unsupported voice or block settings".into());
            }
        }
        Ok(())
    }
    pub fn name(&self) -> String {
        let t = self.title.trim();
        if t.is_empty() {
            "Untitled narration".into()
        } else {
            t.chars()
                .take(80)
                .collect::<String>()
                .replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_")
        }
    }
    pub fn load(path: &Path) -> Res<Self> {
        let bytes = fs::read(path)?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)?;
        if !value["blocks"].is_array() {
            return Err("Missing project blocks".into());
        }
        let mut project: Self = serde_json::from_value(value)?;
        if project.schema > 2 {
            return Err("Project was created with a newer version".into());
        }
        project.schema = 2;
        let mut ids = std::collections::HashSet::new();
        for b in &mut project.blocks {
            if b.id.is_empty() || !ids.insert(b.id.clone()) {
                b.id = uid()
            }
        }
        project.validate()?;
        Ok(project)
    }
    pub fn write(&self, path: &Path) -> Res<()> {
        atomic(path, &serde_json::to_vec_pretty(self)?)
    }
}
pub fn atomic(path: &Path, data: &[u8]) -> Res<()> {
    let tmp = path.with_file_name(format!(".runner-{}.tmp", uid()));
    if let Err(e) = fs::write(&tmp, data).and_then(|_| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}
pub fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}
pub fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
pub fn paragraphs(text: &str, b: &Block) -> Vec<Block> {
    let t = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    regex::Regex::new(r"\n\s*\n")
        .unwrap()
        .split(&t)
        .filter(|x| !x.trim().is_empty())
        .map(|t| Block {
            text: t.trim().to_string(),
            ..b.fresh()
        })
        .collect()
}
pub fn spoken(text: &str, dict: &str) -> Res<String> {
    let mut s = text.to_string();
    for (i, l) in dict.lines().enumerate() {
        let l = l.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let Some((a, b)) = l.split_once('=') else {
            return Err(format!("Dictionary line {} needs word = pronunciation", i + 1).into());
        };
        if a.trim().is_empty() || b.trim().is_empty() {
            return Err(format!("Empty dictionary entry on line {}", i + 1).into());
        }
        // Match exact word boundaries without consuming adjacent punctuation.
        let re = regex::Regex::new(&format!(
            r"(?i){}{}{}",
            if a.trim().starts_with(char::is_alphanumeric) {
                r"\b"
            } else {
                ""
            },
            regex::escape(a.trim()),
            if a.trim().ends_with(char::is_alphanumeric) {
                r"\b"
            } else {
                ""
            }
        ))?;
        s = re.replace_all(&s, regex::NoExpand(b.trim())).into_owned();
        if s.len() > 2_000_000 {
            return Err("Dictionary expansion too large".into());
        }
    }
    Ok(s)
}
fn xml_text(s: &str) -> Res<String> {
    use quick_xml::{Reader, events::Event};
    let mut reader = Reader::from_str(s);
    let mut out = String::new();
    let mut skip = 0;
    loop {
        match reader.read_event()? {
            Event::Start(e) => match e.local_name().as_ref() {
                b"head" | b"script" | b"style" => skip += 1,
                b"numPr" => out.push_str("• "),
                b"br" | b"tab" => out.push(' '),
                _ => {}
            },
            Event::Empty(e) if matches!(e.local_name().as_ref(), b"br" | b"tab") => out.push(' '),
            Event::End(e) => match e.local_name().as_ref() {
                b"head" | b"script" | b"style" => skip -= 1,
                b"tc" => {
                    out.truncate(out.trim_end().len());
                    out.push_str(" | ");
                }
                b"tr" => {
                    out.truncate(out.trim_end_matches(" | ").len());
                    out.push_str("\n\n");
                }
                b"p" | b"h1" | b"h2" | b"h3" | b"li" => out.push_str("\n\n"),
                _ => {}
            },
            Event::Text(t) if skip == 0 => out.push_str(&t.decode()?),
            Event::GeneralRef(r) if skip == 0 => {
                let raw = format!("&{};", r.decode()?);
                out.push_str(&quick_xml::escape::unescape(&raw).unwrap_or(" ".into()));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}
fn epub_order(opf: &str) -> Res<Vec<String>> {
    use quick_xml::{Reader, events::Event};
    let mut reader = Reader::from_str(opf);
    let mut items = std::collections::HashMap::new();
    let mut order = vec![];
    loop {
        match reader.read_event()? {
            Event::Start(e) | Event::Empty(e) => {
                let attr = |key: &[u8]| {
                    e.attributes()
                        .flatten()
                        .find(|a| a.key.as_ref() == key)
                        .map(|a| String::from_utf8_lossy(&a.value).to_string())
                };
                if let (Some(id), Some(path)) = (attr(b"id"), attr(b"href")) {
                    items.insert(id, path);
                }
                if let Some(reference) = attr(b"idref")
                    && attr(b"linear").as_deref() != Some("no")
                {
                    order.push(reference);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(order
        .iter()
        .filter_map(|id| items.get(id).cloned())
        .collect())
}
pub fn import(path: &Path, base: &Project, b: &Block) -> Res<Project> {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let text = match ext.as_str() {
        "pdf" => crate::script::pdf(path)?,
        "epub" | "docx" => {
            let mut archive = zip::ZipArchive::new(fs::File::open(path)?).map_err(
                |_| "This document is protected or damaged. Export an unlocked copy first.",
            )?;
            if (0..archive.len()).any(|i| archive.by_index_raw(i).is_ok_and(|f| f.encrypted())) {
                return Err("Protected document. Import an unlocked copy.".into());
            }
            let names: Vec<_> = archive.file_names().map(str::to_string).collect();
            let mut left = 32 * 1024 * 1024;
            let mut read = |name: &str| -> Res<String> {
                let mut t = String::new();
                archive
                    .by_name(name)?
                    .take(left + 1)
                    .read_to_string(&mut t)?;
                left = left
                    .checked_sub(t.len() as u64)
                    .ok_or("Document too large")?;
                Ok(t)
            };
            let mut chapters = vec!["word/document.xml".to_owned()];
            if ext == "epub" {
                if names.iter().any(|p| p == "META-INF/encryption.xml")
                    && read("META-INF/encryption.xml")?
                        .to_lowercase()
                        .contains(".xhtml")
                {
                    return Err("Protected EPUB. Use an unlocked text edition.".into());
                }
                let container = read("META-INF/container.xml").unwrap_or_default();
                let opf = names
                    .iter()
                    .find(|p| p.ends_with(".opf") && container.contains(p.as_str()))
                    .or_else(|| names.iter().find(|p| p.ends_with(".opf")))
                    .ok_or("No EPUB manifest")?;
                let prefix = opf
                    .rsplit_once('/')
                    .map_or(String::new(), |(p, _)| format!("{p}/"));
                chapters = epub_order(&read(opf)?)?
                    .iter()
                    .map(|s| crate::script::chapter_path(&prefix, s))
                    .collect();
            }
            let mut out = String::new();
            for c in chapters {
                out.push_str(&xml_text(&read(&c)?)?);
                out.push_str("\n\n");
            }
            out
        }
        _ => fs::read_to_string(path)?,
    };
    let blocks = paragraphs(&text, b);
    if blocks.is_empty() {
        return Err("No readable text. Scans require OCR.".into());
    }
    let p = Project {
        title: path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        blocks,
        captions: vec![],
        caption_key: String::new(),
        ..base.clone()
    };
    p.validate()?;
    Ok(p)
}
pub fn uid() -> String {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    format!(
        "{:x}-{:x}-{:x}",
        stamp(),
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}
pub fn valid_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|x| x.is_ascii_hexdigit())
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    #[serde(default)]
    pub source: Source,
    pub a: String,
    pub b: String,
    pub blend: u8,
    pub speed: f32,
}
impl Style {
    pub fn valid(&self) -> bool {
        let v = voices();
        self.source.valid()
            && v.contains(&self.a)
            && v.contains(&self.b)
            && self.blend <= 100
            && (0.65..=1.5).contains(&self.speed)
    }
    pub fn apply(&self, b: &mut Block) {
        if !b.locked {
            b.source = self.source.clone();
            b.voice = self.a.clone();
            b.second = self.b.clone();
            b.blend = self.blend;
            b.speed = self.speed;
        }
    }
    pub fn name(&self) -> String {
        if self.source.model == 3 {
            return "Alba · Pocket".into();
        }
        if !self.source.mix.is_empty() {
            return format!("{} voices · Mix", self.source.mix.len());
        }
        let mut s = pretty(&self.a)
            .split_whitespace()
            .next()
            .unwrap()
            .to_string();
        if self.blend > 0 {
            s += &format!(
                " + {} {}%",
                pretty(&self.b).split_whitespace().next().unwrap(),
                self.blend
            )
        }
        s
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Version {
    #[serde(default)]
    pub rules: Rules,
    pub style: Style,
    pub text: String,
    pub dict: String,
    pub config: Config,
    pub audio: String,
    pub cues: Vec<Cue>,
}
impl Version {
    pub fn read(&self) -> Res<Vec<i16>> {
        if !valid_hash(&self.audio) {
            return Err("Invalid take".into());
        }
        let bytes = fs::read(data_dir().join("Takes").join(&self.audio))
            .map_err(|_| "Missing take audio on this computer. Unlock and render again.")?;
        if digest(&bytes) != self.audio {
            return Err("Take audio has changed".into());
        }
        let samples = decode(&bytes);
        validate_cues(&self.cues, samples.len())?;
        Ok(samples)
    }
}
impl Block {
    pub fn fresh(&self) -> Self {
        Self {
            id: uid(),
            locked: false,
            chosen: None,
            versions: vec![],
            ..self.clone()
        }
    }
    pub fn style(&self) -> Style {
        Style {
            source: self.source.clone(),
            a: self.voice.clone(),
            b: self.second.clone(),
            blend: self.blend,
            speed: self.speed,
        }
    }
    pub fn version(&self) -> Option<&Version> {
        self.versions.get(self.chosen?)
    }
    pub fn matches(&self, v: &Version, dict: &str) -> bool {
        self.locked
            || (self.rules == v.rules
                && self.text == v.text
                && self.style() == v.style
                && v.dict == dict)
    }
    pub fn choose(&mut self, i: usize) {
        if self.locked {
            return;
        }
        if let Some(v) = self.versions.get(i).cloned() {
            self.text = v.text;
            self.rules = v.rules;
            v.style.apply(self);
            self.chosen = Some(i);
            self.speaker.clear();
        }
    }
    pub fn add_version(&mut self, v: Version) {
        if !self.locked {
            self.versions.push(v);
            self.chosen = Some(self.versions.len() - 1)
        }
    }
}
impl Project {
    pub fn assign(&mut self, name: &str, style: Style) {
        for b in &mut self.blocks {
            if b.speaker == name {
                style.apply(b)
            }
        }
        self.speakers.insert(name.to_owned(), style);
    }
    pub fn speech_eq(&self, other: &Self) -> bool {
        self.master == other.master
            && self.dictionary == other.dictionary
            && self.normalize == other.normalize
            && self.blocks.len() == other.blocks.len()
            && self.blocks.iter().zip(&other.blocks).all(|(a, b)| {
                a.id == b.id
                    && a.rules == b.rules
                    && a.text == b.text
                    && a.style() == b.style()
                    && a.gap == b.gap
                    && a.version() == b.version()
            })
    }
    pub fn estimate(&self) -> (f32, f32, f32) {
        let mut current = 0.;
        let mut total = 0.;
        let mut fixed = 0.;
        let mut gap = 0.;
        for b in self.blocks.iter().filter(|b| !b.text.trim().is_empty()) {
            fixed += gap;
            gap = b.gap;
            if let Some(v) = b.version().filter(|v| b.matches(v, &self.dictionary)) {
                let secs = v.cues.last().map_or(0., |c| c.end as f32 / 24000.);
                if b.locked {
                    fixed += secs
                } else {
                    current += secs;
                    total += secs * b.speed
                }
            } else {
                let seconds = b.text.split_whitespace().count() as f32 * 0.4;
                current += seconds / b.speed;
                total += seconds
            }
        }
        (total, fixed, current + fixed)
    }
}
