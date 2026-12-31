use super::*;
use std::collections::BTreeSet;
use std::io::{Cursor, Read, Write};
pub fn pack(p: &Project, dest: &Path) -> Res<()> {
    p.validate()?;
    let mut p = p.clone();
    let mut files = BTreeSet::new();
    for b in &mut p.blocks {
        let selected = b.version().cloned();
        b.versions.clear();
        b.chosen = None;
        if let Some(v) = selected {
            v.read()?;
            files.insert(v.audio.clone());
            b.versions.push(v);
            b.chosen = Some(0)
        }
    }
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let json = serde_json::to_vec_pretty(&p)?;
    z.start_file("manifest.json", opts)?;
    z.write_all(&serde_json::to_vec_pretty(&serde_json::json!({"format":"kokoro-runner-1","project_sha256":digest(&json),"takes":files}))?)?;
    z.start_file("project.json", opts)?;
    z.write_all(&json)?;
    for f in files {
        z.start_file(format!("Takes/{f}"), opts)?;
        z.write_all(&fs::read(data_dir().join("Takes").join(f))?)?
    }
    atomic(dest, &z.finish()?.into_inner())
}
pub fn unpack(file: &Path, root: &Path) -> Res<Project> {
    let mut z = zip::ZipArchive::new(fs::File::open(file)?)?;
    let mut remaining = 1024 * 1024 * 1024u64;
    let mut get = |name: &str, max: u64| -> Res<Vec<u8>> {
        let mut v = vec![];
        let limit = max.min(remaining);
        z.by_name(name)?.take(limit + 1).read_to_end(&mut v)?;
        if v.len() as u64 > limit {
            return Err("Archive too large".into());
        }
        remaining -= v.len() as u64;
        Ok(v)
    };
    let manifest: serde_json::Value = serde_json::from_slice(&get("manifest.json", 2000000)?)?;
    let json = get("project.json", 32 * 1024 * 1024)?;
    if manifest["format"] != "kokoro-runner-1" || manifest["project_sha256"] != digest(&json) {
        return Err("Project manifest mismatch".into());
    }
    let p: Project = serde_json::from_slice(&json)?;
    p.validate()?;
    if p.schema != 2 {
        return Err("Unsupported project version".into());
    }
    let dir = root.join("Takes");
    fs::create_dir_all(&dir)?;
    let mut visited = BTreeSet::new();
    for b in &p.blocks {
        for v in &b.versions {
            if !visited.insert(v.audio.clone()) {
                continue;
            }
            let raw = get(&format!("Takes/{}", v.audio), 512 * 1024 * 1024)?;
            if digest(&raw) != v.audio {
                return Err("Damaged take in archive".into());
            }
            validate_cues(&v.cues, raw.len() / 2)?;
            atomic(&dir.join(&v.audio), &raw)?;
        }
    }
    Ok(p)
}
pub fn supported(p: &Path) -> bool {
    matches!(
        p.extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .as_str(),
        "txt" | "md" | "docx" | "epub" | "pdf"
    )
}
pub fn folder(dir: &Path) -> Res<Vec<PathBuf>> {
    let mut paths = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && supported(p))
        .collect::<Vec<_>>();
    paths.sort();
    Ok(paths)
}
pub fn import_files(
    files: &[PathBuf],
    base: &Project,
    block: &Block,
    append: bool,
) -> Res<Project> {
    let mut result = base.clone();
    if !append {
        result.blocks.clear();
        result.chapters.clear();
        result.captions.clear();
        result.caption_key.clear()
    }
    for file in files {
        if !supported(file) {
            return Err("Choose TXT, Markdown, DOCX, EPUB or PDF files.".into());
        }
        let p = import(file, base, block)?;
        if result.blocks.is_empty() {
            result.title = p.title
        }
        result.blocks.extend(p.blocks)
    }
    result.validate()?;
    Ok(result)
}
pub fn project_copy(src: &Path, name: &str, duplicate: bool) -> Res<PathBuf> {
    let mut project = Project::load(src)?;
    if name.trim().is_empty() {
        return Err("Enter a project name.".into());
    }
    project.title = name.trim().to_owned();
    let dest = src.with_file_name(format!("{} - {}.json", stamp(), project.name()));
    project.write(&dest)?;
    if !duplicate {
        fs::remove_file(src)?
    }
    Ok(dest)
}
