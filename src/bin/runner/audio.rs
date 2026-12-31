use super::*;
#[derive(Clone, Default)]
pub struct Take {
    pub before: Levels,
    pub after: Levels,
    pub raw_track: Option<Arc<(Vec<i16>, Vec<Cue>)>>,
    pub cues: Vec<Cue>,
    pub pcm: Vec<i16>,
    pub srt: String,
    pub peaks: Vec<f32>,
    pub name: String,
    pub project: Project,
    pub reused: usize,
}
pub fn timestamp(n: usize) -> String {
    let m = n / 24;
    format!(
        "{:02}:{:02}:{:02},{:03}",
        m / 3600000,
        m / 60000 % 60,
        m / 1000 % 60,
        m % 1000
    )
}
pub fn normalize_pcm(pcm: &mut [i16]) {
    let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    if peak > 0 {
        let gain = 29204. / peak as f32;
        for s in pcm {
            *s = (*s as f32 * gain).round() as i16
        }
    }
}
impl Take {
    pub fn finish(&mut self, normalize: bool) {
        if normalize {
            normalize_pcm(&mut self.pcm)
        }
        self.peaks = self
            .pcm
            .chunks(480)
            .map(|b| {
                ((b.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0) as f32) / 32768.).sqrt()
            })
            .collect();
    }
    pub fn seconds(&self) -> f32 {
        self.pcm.len() as f32 / 24000.
    }
    pub fn append(&mut self, samples: &[i16], cues: &[Cue], gap: f32) {
        let offset = self.pcm.len() + (24000. * gap) as usize;
        self.pcm.resize(offset, 0);
        self.pcm.extend(samples);
        self.cues.extend(cues.iter().cloned().map(|mut c| {
            c.start += offset;
            c.end += offset;
            c
        }));
    }
    pub fn export(&self, path: &Path) -> Res<()> {
        self.encode(path, self.project.quality)
    }
    pub fn encode(&self, path: &Path, q: Quality) -> Res<()> {
        let channels = 1 + q.stereo as usize;
        let converted;
        let pcm = if q.rate != 24000 || q.stereo {
            if matches!(
                path.extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .as_str(),
                "wav" | "flac" | "mp3"
            ) {
                converted = q.convert(&self.pcm)?;
                &converted
            } else {
                &self.pcm
            }
        } else {
            &self.pcm
        };
        let bytes = match path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .as_str()
        {
            "srt" if self.cues.is_empty() => self.srt.as_bytes().to_vec(),
            "srt" | "vtt" | "json" => captions(
                &self.cues,
                self.pcm.len(),
                &path.extension().unwrap().to_string_lossy().to_lowercase(),
            )?,
            "wav" => {
                let n = u32::try_from(pcm.len() * 2)?;
                let mut v = Vec::with_capacity(n as usize + 44);
                v.extend(b"RIFF");
                v.extend(n.checked_add(36).ok_or("WAV too long")?.to_le_bytes());
                v.extend(b"WAVEfmt \x10\0\0\0\x01\0");
                v.extend((channels as u16).to_le_bytes());
                v.extend(q.rate.to_le_bytes());
                v.extend((q.rate * channels as u32 * 2).to_le_bytes());
                v.extend((channels as u16 * 2).to_le_bytes());
                v.extend(16u16.to_le_bytes());
                v.extend(b"data");
                v.extend(n.to_le_bytes());
                v.extend(raw(pcm));
                v
            }
            "flac" => {
                use flacenc::{component::BitRepr, error::Verify};
                let cfg = flacenc::config::Encoder::default()
                    .into_verified()
                    .map_err(|_| "FLAC settings")?;
                let data = pcm.iter().map(|s| i32::from(*s)).collect::<Vec<_>>();
                let source =
                    flacenc::source::MemSource::from_samples(&data, channels, 16, q.rate as usize);
                let stream = flacenc::encode_with_fixed_block_size(&cfg, source, cfg.block_size)
                    .map_err(|_| "FLAC encode failed")?;
                let mut buf = flacenc::bitsink::ByteSink::new();
                stream.write(&mut buf).map_err(|_| "FLAC write failed")?;
                buf.as_slice().to_vec()
            }
            "mp3" => {
                use std::io::Write;
                use std::os::windows::process::CommandExt;
                use std::process::{Command, Stdio};
                let mut child = Command::new(binary("runner-mp3.exe"))
                    .args([q.rate.to_string(), q.kbps.to_string(), channels.to_string()])
                    .creation_flags(0x08000000)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()?;
                child.stdin.take().unwrap().write_all(&raw(pcm))?;
                let out = child.wait_with_output()?;
                if !out.status.success() || out.stdout.is_empty() {
                    return Err("MP3 encoder failed".into());
                }
                out.stdout
            }
            _ => return Err("Select WAV, FLAC, MP3 or SRT".into()),
        };
        atomic(path, &bytes)
    }
    pub fn record(&self) -> Res<()> {
        let folder = data_dir().join("History");
        fs::create_dir_all(&folder)?;
        let key = format!("{} - {}", stamp(), self.name);
        let path = folder.join(format!("{key}.json"));
        self.encode(&path.with_extension("wav"), Quality::default())?;
        self.export(&path.with_extension("srt"))?;
        let mut p = self.project.clone();
        p.captions = self.cues.clone();
        p.write(&path)?;
        Ok(())
    }
    pub fn restore(path: &Path) -> Res<Self> {
        let project = Project::load(path)?;
        let pcm = fs::read(path.with_extension("wav"))?;
        // History always writes canonical 24 kHz, mono, signed 16-bit WAV.
        if pcm.len() <= 44
            || pcm.len() % 2 != 0
            || &pcm[..4] != b"RIFF"
            || &pcm[8..24] != b"WAVEfmt \x10\0\0\0\x01\0\x01\0"
            || pcm[24..28] != 24000u32.to_le_bytes()
            || &pcm[32..40] != b"\x02\0\x10\0data"
            || u32::from_le_bytes(pcm[4..8].try_into()?) as usize != pcm.len() - 8
            || u32::from_le_bytes(pcm[40..44].try_into()?) as usize != pcm.len() - 44
        {
            return Err(
                "History audio is incomplete or damaged. Open the project and generate again."
                    .into(),
            );
        }
        let mut t = Self {
            cues: project.captions.clone(),
            pcm: decode(pcm.get(44..).ok_or("Missing audio")?),
            srt: fs::read_to_string(path.with_extension("srt"))?,
            name: project.name(),
            project,
            ..Default::default()
        };
        if !t.cues.is_empty() {
            validate_cues(&t.cues, t.pcm.len())?;
        }
        t.before = Levels::measure(&t.pcm)?;
        t.after = t.before;
        t.finish(false);
        Ok(t)
    }
}
pub fn raw(a: &[i16]) -> Vec<u8> {
    a.iter().flat_map(|s| s.to_le_bytes()).collect()
}
pub fn decode(a: &[u8]) -> Vec<i16> {
    a.chunks_exact(2)
        .map(|p| i16::from_le_bytes([p[0], p[1]]))
        .collect()
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cue {
    pub block: String,
    pub start: usize,
    pub end: usize,
    pub text: String,
}
pub fn validate_cues(cues: &[Cue], n: usize) -> Res<()> {
    if cues.is_empty() {
        return Err("Render narration to create sentence timings.".into());
    }
    let mut prev = 0;
    for c in cues {
        if c.start < prev
            || c.end > n
            || c.end / 24 <= c.start / 24
            || c.text.trim().is_empty()
            || c.text.contains("-->")
        {
            return Err("Check caption text, timing order and duration.".into());
        }
        prev = c.end;
    }
    Ok(())
}
pub fn captions(cues: &[Cue], len: usize, ext: &str) -> Res<Vec<u8>> {
    validate_cues(cues, len)?;
    if ext == "json" {
        return Ok(serde_json::to_vec_pretty(&cues.iter().map(|c|serde_json::json!({"block":c.block,"start_ms":c.start/24,"end_ms":c.end/24,"text":c.text})).collect::<Vec<_>>())?);
    }
    let vtt = ext == "vtt";
    let mut out = if vtt {
        "WEBVTT\n\n".to_owned()
    } else {
        String::new()
    };
    let time = |s| {
        if vtt {
            timestamp(s).replace(',', ".")
        } else {
            timestamp(s)
        }
    };
    for (i, c) in cues.iter().enumerate() {
        let mut txt = c
            .text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if vtt {
            txt = txt
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        }
        out += &format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            time(c.start),
            time(c.end),
            txt
        );
    }
    Ok(out.into_bytes())
}
pub fn sentences(text: &str) -> Vec<String> {
    let mut parts = vec![];
    let mut start = 0;
    for (i, ch) in text.char_indices() {
        if !".!?。！？".contains(ch) {
            continue;
        }
        let stop = i + ch.len_utf8();
        let word = text[start..stop]
            .split_whitespace()
            .next_back()
            .unwrap_or("");
        let rest = text[stop..].trim_start_matches(['"', '\'', '”', '’', ')', ']']);
        let end = text.len() - rest.len();
        if (rest.is_empty() || rest.starts_with(char::is_whitespace) || !ch.is_ascii())
            && !matches!(
                word,
                "Mr." | "Mrs." | "Ms." | "Dr." | "Prof." | "e.g." | "i.e." | "U.S."
            )
        {
            if !text[start..end].trim().is_empty() {
                parts.push(text[start..end].trim().to_owned())
            }
            start = end;
        }
    }
    if !text[start..].trim().is_empty() {
        parts.push(text[start..].trim().to_owned())
    }
    parts
}
pub fn output_name(template: &str, title: &str, n: usize) -> Res<String> {
    let stem = template
        .replace("{number}", &format!("{n:03}"))
        .replace("{title}", title);
    let stem = stem.trim().trim_end_matches('.');
    if stem.is_empty()
        || stem.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*', '{', '}'])
        || stem.chars().count() > 135
    {
        return Err("Invalid filename. Use {title} and {number}.".into());
    }
    Ok(stem.to_owned())
}
#[derive(Clone)]
pub struct Bundle {
    pub dir: PathBuf,
    pub template: String,
    pub format: String,
    pub first: usize,
    pub last: usize,
    pub cues: Vec<Cue>,
}
impl Bundle {
    pub fn paths(&self, t: &Take) -> Res<Vec<PathBuf>> {
        if self.first > self.last || self.last >= t.project.blocks.len() {
            return Err("Invalid block range".into());
        }
        let stem = output_name(&self.template, &t.name, 1)?;
        let mut paths: Vec<_> = [self.format.as_str(), "srt", "vtt", "json"]
            .iter()
            .map(|ext| self.dir.join(format!("{stem}.{ext}")))
            .collect();
        for (i, b) in t.project.blocks.iter().enumerate() {
            if (self.first..=self.last).contains(&i) && self.cues.iter().any(|c| c.block == b.id) {
                paths.push(
                    self.dir
                        .join(format!("{stem} - {:03}.{}", i + 1, self.format)),
                )
            }
        }
        if paths.len() == 4 {
            return Err("No narration in range".into());
        }
        Ok(paths)
    }
    pub fn save(&self, t: &Take) -> Res<()> {
        let paths = self.paths(t)?;
        if paths.iter().any(|p| p.exists()) {
            return Err("Choose another folder or filename. Output already exists.".into());
        }
        validate_cues(&self.cues, t.pcm.len())?;
        let range = &t.project.blocks[self.first..=self.last];
        let mut clips = vec![];
        for b in range {
            let mut cues = self.cues.iter().filter(|c| c.block == b.id);
            if let Some(c) = cues.next() {
                clips.push((c.start, cues.last().unwrap_or(c).end))
            }
        }
        let start = if self.first == 0 { 0 } else { clips[0].0 };
        let end = if self.last + 1 == t.project.blocks.len() {
            t.pcm.len()
        } else {
            clips.last().unwrap().1
        };
        let mut cues = self
            .cues
            .iter()
            .filter(|c| c.start >= start && c.end <= end)
            .cloned()
            .collect::<Vec<_>>();
        for c in &mut cues {
            c.start -= start;
            c.end -= start
        }
        let track = Take {
            cues,
            pcm: t.pcm[start..end].to_vec(),
            ..Default::default()
        };
        for path in &paths[..4] {
            track.encode(path, t.project.quality)?
        }
        for ((s, e), path) in clips.into_iter().zip(&paths[4..]) {
            Take {
                pcm: t.pcm[s..e].to_vec(),
                ..Default::default()
            }
            .encode(path, t.project.quality)?
        }
        Ok(())
    }
}
pub fn valid_edits(raw: &[Cue], edited: &[Cue]) -> bool {
    raw.len() == edited.len()
        && raw
            .iter()
            .zip(edited)
            .all(|(a, b)| a.start == b.start && a.end == b.end && a.block == b.block)
}
