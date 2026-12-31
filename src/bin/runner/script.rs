use super::*;
use kokoro_en::english_number as num;
use regex::Regex;
use serde::{Deserialize, Serialize};
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub clean: bool,
    pub numbers: bool,
    pub money: bool,
    pub dates: bool,
    pub letters: bool,
}
pub fn clean(s: &str) -> String {
    let mut x = s.to_owned();
    for (pat, rep) in [
        (r"!?\[([^\]]+)\]\([^)]+\)", "$1"),
        (r"(?i)\b(?:https?://|www\.)\S+", ""),
        (r"(?m)^\s*(?:#{1,6}|>|[-+])\s+", ""),
        (r"[*_~§|★•♥\x60]+", ""),
        (r"[\p{So}\p{Cf}]", " "),
        (r"\s+", " "),
    ] {
        x = Regex::new(pat).unwrap().replace_all(&x, rep).into_owned();
    }
    x.trim().into()
}
fn expand(t: &str, r: &Rules) -> String {
    if t.contains('-') || t.contains('/') {
        let parts = t.split(['-', '/']).collect::<Vec<_>>();
        if parts.len() != 3 || parts[0].len() != 4 || !r.dates {
            return t.into();
        }
        let m = parts[1].parse::<usize>().unwrap_or(0);
        let d = parts[2].parse::<usize>().unwrap_or(0);
        let y = parts[0].parse::<u64>().unwrap_or(0);
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        if m == 0
            || m > 12
            || d == 0
            || d > [
                31,
                28 + usize::from(leap),
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ][m - 1]
        {
            return t.into();
        }
        let day = [
            "",
            "first",
            "second",
            "third",
            "fourth",
            "fifth",
            "sixth",
            "seventh",
            "eighth",
            "ninth",
            "tenth",
            "eleventh",
            "twelfth",
            "thirteenth",
            "fourteenth",
            "fifteenth",
            "sixteenth",
            "seventeenth",
            "eighteenth",
            "nineteenth",
            "twentieth",
            "twenty first",
            "twenty second",
            "twenty third",
            "twenty fourth",
            "twenty fifth",
            "twenty sixth",
            "twenty seventh",
            "twenty eighth",
            "twenty ninth",
            "thirtieth",
            "thirty first",
        ][d];
        return format!(
            "{} {day} {}",
            [
                "",
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December"
            ][m],
            num(y)
        );
    }
    if t.starts_with(|c: char| c.is_ascii_uppercase()) {
        return if r.letters {
            t.chars()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            t.into()
        };
    }
    let unit = match t.chars().next() {
        Some('$') => "dollar",
        Some('£') => "pound",
        Some('€') => "euro",
        _ => "",
    };
    let s = t.trim_start_matches(['$', '£', '€']).replace(',', "");
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let Ok(n) = whole.parse::<u64>() else {
        return t.into();
    };
    if !unit.is_empty() {
        if !r.money || frac.len() > 2 {
            return t.into();
        }
        let cents = format!("{frac:0<2}").parse::<u64>().unwrap_or(0);
        let minor = if unit == "pound" {
            if cents == 1 { "penny" } else { "pence" }
        } else if cents == 1 {
            "cent"
        } else {
            "cents"
        };
        let mut text = format!("{} {unit}{}", num(n), if n == 1 { "" } else { "s" });
        if cents > 0 {
            text += &format!(" and {} {minor}", num(cents))
        }
        return text;
    }
    if !r.numbers {
        return t.into();
    }
    let digits = |s: &str| {
        s.bytes()
            .map(|b| num((b - b'0') as u64))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut text = if whole.len() > 1 && whole.starts_with('0') {
        digits(whole)
    } else {
        num(n)
    };
    if !frac.is_empty() {
        text += &format!(" point {}", digits(frac))
    }
    text
}
pub fn pronounce(s: &str, r: &Rules, dict: &str) -> Res<String> {
    let x = if r.clean { clean(s) } else { s.into() };
    if *r == Rules::default() {
        return spoken(&x, dict);
    }
    // Protect explicit dictionary results from further automatic expansion.
    let mut keys = vec![];
    let mut values = vec![];
    for l in dict
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let (a, b) = l.split_once('=').ok_or("Dictionary needs word = reading")?;
        let mark = char::from_u32(0xe000 + values.len() as u32)
            .filter(|c| *c <= '\u{f8ff}' && !x.contains(*c))
            .ok_or("Unsupported dictionary marker")?;
        if b.trim().is_empty() {
            return Err("Empty dictionary reading".into());
        }
        keys.push(format!("{a} = {mark}"));
        values.push((mark, b.trim()))
    }
    let x = spoken(&x, &keys.join("\n"))?;
    static TOK: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(r"\b[0-9]{1,4}[-/][0-9]{1,2}[-/][0-9]{1,4}\b|\b[A-Z]{2,8}\b|(?:[$£€]|\b)[0-9]+(?:,[0-9]{3})*(?:\.[0-9]+)?\b").unwrap()
    });
    let mut text = TOK
        .replace_all(&x, |c: &regex::Captures| expand(&c[0], r))
        .into_owned();
    for (k, v) in values {
        text = text.replace(k, v)
    }
    Ok(text)
}
pub fn lines(b: &Block, dict: &str) -> Res<Vec<(String, String, usize)>> {
    static PAUSE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(r"(?i)\[(scene|pause)(?:\s+([0-9]+(?:\.[0-9]+)?))?\]").unwrap()
    });
    let mut begin = 0;
    let mut delay = 0usize;
    let mut out = vec![];
    for m in PAUSE
        .captures_iter(&b.text)
        .map(Some)
        .chain(std::iter::once(None))
    {
        let end = m
            .as_ref()
            .map_or(b.text.len(), |c| c.get(0).unwrap().start());
        let text = &b.text[begin..end];
        if text.to_ascii_lowercase().contains("[pause")
            || text.to_ascii_lowercase().contains("[scene")
        {
            return Err("Use [pause 0.5] or [scene] for breaks.".into());
        }
        for src in sentences(text) {
            let voice = pronounce(&src, &b.rules, dict)?;
            if voice.chars().any(char::is_alphanumeric) {
                out.push((src, voice, delay));
                delay = 0
            }
        }
        if let Some(m) = m {
            let sec = m.get(2).map_or(
                if m[1].eq_ignore_ascii_case("scene") {
                    2.
                } else {
                    0.5
                },
                |v| v.as_str().parse::<f32>().unwrap_or(31.),
            );
            if sec > 30. {
                return Err("Limit each break to 30 seconds.".into());
            }
            delay += (sec * 24000.).round() as usize;
            begin = m.get(0).unwrap().end()
        }
    }
    if delay > 0 {
        out.push((String::new(), String::new(), delay))
    }
    Ok(out)
}
pub fn search(p: &Project, query: &str, case: bool) -> Res<Vec<(usize, usize, String)>> {
    if query.is_empty() {
        return Ok(vec![]);
    }
    let re = regex::RegexBuilder::new(&regex::escape(query))
        .case_insensitive(!case)
        .build()?;
    Ok(p.blocks
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let n = re.find_iter(&b.text).count();
            let hit = re.find(&b.text)?;
            let left = b.text.floor_char_boundary(hit.start().saturating_sub(36));
            let right = b
                .text
                .ceil_char_boundary((hit.end() + 65).min(b.text.len()));
            Some((i, n, b.text[left..right].to_owned()))
        })
        .collect())
}
pub fn replace_all(p: &mut Project, q: &str, new: &str, case: bool) -> Res<()> {
    if q.is_empty() {
        return Ok(());
    }
    let re = regex::RegexBuilder::new(&regex::escape(q))
        .case_insensitive(!case)
        .build()?;
    for b in &mut p.blocks {
        if !b.locked {
            b.text = re.replace_all(&b.text, regex::NoExpand(new)).into_owned()
        }
    }
    Ok(())
}
pub fn spelling(p: &Project) -> Vec<String> {
    static WORDS: std::sync::LazyLock<std::collections::HashSet<&str>> =
        std::sync::LazyLock::new(|| {
            include_str!("../../../dict/cmudict.dict")
                .lines()
                .filter_map(|l| l.split_whitespace().next())
                .collect()
        });
    let mut unknown = std::collections::BTreeSet::new();
    for b in &p.blocks {
        for word in b.text.split(|c: char| !c.is_alphabetic() && c != '\'') {
            let key = word.to_lowercase();
            if key.len() > 1
                && !WORDS.contains(key.as_str())
                && !p.dictionary.lines().any(|l| {
                    l.split_once('=')
                        .is_some_and(|(w, _)| w.trim().eq_ignore_ascii_case(word))
                })
            {
                unknown.insert(key);
            }
        }
    }
    unknown.into_iter().collect()
}

pub fn chapter_path(base: &str, href: &str) -> String {
    let href = href.split('#').next().unwrap_or("").replace("%20", " ");
    let path = format!("{base}{href}");
    let mut out = vec![];
    for part in path.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                out.pop();
            }
            x => out.push(x),
        }
    }
    out.join("/")
}
pub fn pdf(path: &Path) -> Res<String> {
    let bytes = fs::read(path)?;
    if bytes.windows(8).any(|w| w == b"/Encrypt") {
        return Err("Protected PDF. Export an unlocked copy first.".into());
    }
    let pages = pdf_extract::extract_text_by_pages(path)
        .map_err(|_| "Unreadable PDF. Check for protection or export to text.")?;
    let mut out = vec![];
    for page in &pages {
        let lines = page
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();
        let mut text = String::new();
        for (i, l) in lines.iter().enumerate() {
            if pages.len() > 2
                && (i == 0 || i + 1 == lines.len())
                && pages
                    .iter()
                    .filter(|p| p.lines().any(|s| s.trim() == *l))
                    .count()
                    > pages.len() / 2
            {
                continue;
            }
            if text.ends_with('-') && l.starts_with(char::is_lowercase) {
                text.pop();
            } else if !text.is_empty() {
                text.push(if text.ends_with(['.', '?', '!']) {
                    '\n'
                } else {
                    ' '
                })
            }
            text.push_str(l)
        }
        out.push(text)
    }
    Ok(out.join("\n\n"))
}
