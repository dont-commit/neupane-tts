use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Master {
    pub enabled: bool,
    pub trim: bool,
    pub compressor: bool,
    pub normalize: bool,
    pub lufs: f32,
    pub ceiling: f32,
    pub lead: u32,
    pub tail: u32,
    pub fade: u32,
}
impl Default for Master {
    fn default() -> Self {
        Self {
            enabled: false,
            trim: true,
            compressor: false,
            normalize: true,
            lufs: -14.,
            ceiling: -1.5,
            lead: 120,
            tail: 240,
            fade: 12,
        }
    }
}
pub const PRESETS: [&str; 4] = ["YouTube", "Podcast", "Audiobook", "Shorts"];
impl Master {
    pub fn preset(i: usize) -> Self {
        let (lufs, ceiling, lead, tail, compressor) = [
            (-14., -1.5, 120, 240, true),
            (-16., -1.5, 250, 450, true),
            (-20., -3., 500, 900, false),
            (-14., -1.5, 25, 70, true),
        ][i];
        Self {
            enabled: true,
            lufs,
            ceiling,
            lead,
            tail,
            compressor,
            ..Self::default()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quality {
    pub rate: u32,
    pub stereo: bool,
    pub kbps: u32,
}
impl Default for Quality {
    fn default() -> Self {
        Self {
            rate: 24000,
            stereo: false,
            kbps: 96,
        }
    }
}
impl Quality {
    pub fn valid(self) -> bool {
        matches!(self.rate, 24000 | 44100 | 48000)
            && matches!(self.kbps, 64 | 96 | 128 | 160 | 192 | 256 | 320)
            && (self.rate > 24000 || self.kbps <= 160)
    }
    pub fn convert(self, input: &[i16]) -> Res<Vec<i16>> {
        if !self.valid() || input.is_empty() {
            return Err("Choose a supported output rate and bitrate.".into());
        }
        let frames = (input.len() * self.rate as usize + 12000) / 24000;
        let mut out = Vec::with_capacity(frames * (1 + self.stereo as usize));
        // 147 fractional phases for 44.1 kHz, two for 48 kHz.
        let phases = match self.rate {
            44100 => 147,
            48000 => 2,
            _ => 1,
        };
        let mut table = vec![];
        for i in 0..phases {
            let mut row = [0f32; 32];
            for (k, w) in row.iter_mut().enumerate() {
                let x = std::f64::consts::PI * (k as f64 - 15. - i as f64 / phases as f64);
                *w = if x.abs() < 1e-8 {
                    1.
                } else {
                    (x.sin() / x * (0.5 + 0.5 * (x / 16.).cos())) as f32
                }
            }
            let norm = row.iter().sum::<f32>();
            for w in &mut row {
                *w /= norm
            }
            table.push(row);
        }
        for i in 0..frames {
            let index = i * 24000 * phases / self.rate as usize;
            let center = index / phases;
            let phase = index % phases;
            let sample = if phase == 0 {
                input[center.min(input.len() - 1)]
            } else {
                let mut sum = 0.;
                for (k, w) in table[phase].iter().enumerate() {
                    sum += input[(center + k).saturating_sub(15).min(input.len() - 1)] as f32 * w
                }
                sum.round() as i16
            };
            out.push(sample);
            if self.stereo {
                out.push(sample)
            }
        }
        Ok(out)
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Levels {
    pub loud: f32,
    pub peak: f32,
}
impl Levels {
    pub fn measure(pcm: &[i16]) -> Res<Self> {
        let mut m = ebur128::EbuR128::new(1, 24000, ebur128::Mode::I | ebur128::Mode::TRUE_PEAK)?;
        m.add_frames_i16(pcm)?;
        m.add_frames_i16(&[0; 192])?;
        Ok(Self {
            loud: m.loudness_global()? as f32,
            peak: (20. * m.true_peak(0)?.log10()) as f32,
        })
    }
    pub fn desc(self) -> String {
        let fmt = |x: f32| {
            if x.is_finite() {
                format!("{x:.1}")
            } else {
                "—".into()
            }
        };
        format!("{} LUFS    {} dBTP", fmt(self.loud), fmt(self.peak))
    }
}
impl Take {
    pub fn master(&mut self) -> Res<()> {
        let m = self.project.master;
        self.before = Levels::measure(&self.pcm)?;
        self.after = self.before;
        if !m.enabled {
            return Ok(());
        }
        let orig = std::mem::take(&mut self.pcm);
        let a = if m.trim {
            orig.iter()
                .position(|x| x.unsigned_abs() > 64)
                .unwrap_or(0)
                .saturating_sub(144)
        } else {
            0
        };
        let z = if m.trim {
            orig.iter()
                .rposition(|x| x.unsigned_abs() > 64)
                .map_or(orig.len(), |i| (i + 145).min(orig.len()))
        } else {
            orig.len()
        };
        let lead = m.lead as usize * 24;
        let length = z - a;
        let mut samples = Vec::with_capacity(length + lead + m.tail as usize * 24);
        samples.resize(lead, 0);
        let fade = (m.fade as usize * 24).min(length / 2);
        let mut env = 0f32;
        for (i, x) in orig[a..z].iter().enumerate() {
            let mut s = *x as f32;
            if m.compressor {
                let amp = s.abs() / 32768.;
                env += (amp - env) * if amp > env { 0.01 } else { 0.00045 };
                if env > 0.16 {
                    s *= (0.16 / env).powf(0.6)
                }
            }
            if fade > 0 {
                s *= i.min(length - 1 - i).min(fade) as f32 / fade as f32
            }
            samples.push(s.round() as i16)
        }
        samples.resize(samples.len() + m.tail as usize * 24, 0);
        let raw_cues = self.cues.clone();
        for c in &mut self.cues {
            c.start = lead + c.start.clamp(a, z) - a;
            c.end = lead + c.end.clamp(a, z) - a;
        }
        validate_cues(&self.cues, samples.len())?;
        let meter = Levels::measure(&samples)?;
        let gain = if m.normalize && meter.loud.is_finite() {
            (m.lufs - meter.loud).clamp(-40., 24.)
        } else {
            0.
        };
        // Smooth short peaks with a 5 ms lookahead and a 65 ms release.
        let goal = 10f32.powf(m.ceiling / 20.) * 32767.;
        let scale = 10f32.powf(gain / 20.);
        let mut attenuation = 1f32;
        let mut queue = std::collections::VecDeque::<(usize, f32)>::new();
        let mut next = 0;
        for i in 0..samples.len() {
            while next < (i + 121).min(samples.len()) {
                let x = (samples[next] as f32 * scale).abs();
                while queue.back().is_some_and(|p| p.1 <= x) {
                    queue.pop_back();
                }
                queue.push_back((next, x));
                next += 1;
            }
            while queue.front().is_some_and(|p| p.0 < i) {
                queue.pop_front();
            }
            let safe = (goal / queue.front().unwrap().1.max(1.)).min(1.);
            attenuation = safe.min(attenuation + (1. - attenuation) / 1560.);
            samples[i] = (samples[i] as f32 * scale * attenuation).round() as i16;
        }
        // Recheck inter-sample peaks after processing and enforce the export ceiling.
        self.after = Levels::measure(&samples)?;
        if self.after.peak > m.ceiling {
            let correction = 10f32.powf((m.ceiling - self.after.peak - 0.03) / 20.);
            for x in &mut samples {
                *x = (*x as f32 * correction).round() as i16;
            }
            self.after = Levels::measure(&samples)?;
        }
        self.raw_track = Some(Arc::new((orig, raw_cues)));
        self.pcm = samples;
        Ok(())
    }
}
pub fn chapters(p: &Project, cues: &[Cue]) -> Vec<(String, String, usize)> {
    p.blocks
        .iter()
        .filter_map(|b| {
            let c = cues.iter().find(|c| c.block == b.id)?;
            let title = p
                .chapters
                .get(&b.id)
                .filter(|s| !s.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| {
                    c.text
                        .split_whitespace()
                        .take(8)
                        .collect::<Vec<_>>()
                        .join(" ")
                });
            Some((b.id.clone(), title, c.start))
        })
        .collect()
}
pub fn chapter_text(p: &Project, cues: &[Cue]) -> String {
    chapters(p, cues)
        .into_iter()
        .enumerate()
        .map(|(i, (_, t, n))| {
            let s = if i == 0 { 0 } else { n / 24000 };
            let time = if s >= 3600 {
                format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
            } else {
                format!("{:02}:{:02}", s / 60, s % 60)
            };
            format!("{time} {}", t.replace(['\r', '\n'], " "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}
