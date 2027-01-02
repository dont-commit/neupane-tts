use super::*;
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};
const HELP:&str="NeupaneTTS render --text TEXT | --input FILE | --project JSON --output OUT.wav
NeupaneTTS batch --folder DIR --output DIR [--format wav|flac|mp3]
NeupaneTTS benchmark [--model fp32|fp16|int8|pocket] [--gpu]
NeupaneTTS serve [--port 8765] [--once]
Options: --model MODEL --voice ID --language CODE --speed N --threads N --gpu --force --rate HZ --stereo --kbps N --captions srt|vtt|json --words";
fn source(
    b: &mut Block,
    model: Option<&str>,
    voice: Option<&str>,
    lang: Option<&str>,
    speed: Option<f32>,
) -> Res<()> {
    if let Some(m) = model {
        b.source.model = match m {
            "fp32" | "kokoro" | "tts-1" => 0,
            "fp16" => 1,
            "int8" => 2,
            "pocket" | "pocket-tts" => 3,
            _ => return Err("Unknown model".into()),
        }
    }
    if let Some(v) = voice {
        if b.source.model == 3 {
            if v != "alba" {
                return Err("Pocket requires alba".into());
            }
        } else {
            b.voice = v.into();
            b.blend = 0;
            b.source.mix.clear()
        }
    }
    if let Some(l) = lang {
        b.source.lang = if matches!(l, "en-us" | "us") {
            String::new()
        } else {
            l.into()
        }
    }
    if let Some(s) = speed {
        b.speed = s
    }
    if b.source.model == 3 && !b.source.lang.is_empty() {
        return Err("Pocket supports English only".into());
    }
    Ok(())
}
pub fn run(cmd: &str) -> Res<()> {
    if cmd == "--help" {
        println!("{HELP}");
        return Ok(());
    }
    let mut flags = HashMap::new();
    let mut args = std::env::args().skip(2);
    while let Some(k) = args.next() {
        let val = match k.as_str() {
            "--once" | "--stereo" | "--force" | "--gpu" | "--words" => String::new(),
            "--text" | "--input" | "--project" | "--folder" | "--output" | "--voice"
            | "--model" | "--language" | "--speed" | "--threads" | "--rate" | "--kbps"
            | "--format" | "--captions" | "--port" => args.next().ok_or("Missing argument")?,
            _ => return Err(format!("Unknown argument {k}").into()),
        };
        flags.insert(k, val);
    }
    let get = |k: &str| flags.get(k).map(String::as_str);
    let mut j = new_job();
    if cfg!(target_os = "macos") && get("--gpu").is_some() {
        return Err("This Mac build supports CPU inference only.".into());
    }
    j.config.gpu = get("--gpu").is_some();
    j.config.threads = get("--threads").unwrap_or("4").parse()?;
    if j.config.threads > 256 {
        return Err("Too many threads".into());
    }
    j.preview = false;
    j.force = get("--force").is_some();
    let mut engine = Engine::new();
    if cmd == "serve" {
        return serve(
            get("--port").unwrap_or("8765").parse()?,
            get("--once").is_some(),
            &mut engine,
            j.config,
        );
    }
    let apply = |b: &mut Block| {
        source(
            b,
            get("--model"),
            get("--voice"),
            get("--language"),
            get("--speed").map(str::parse).transpose()?,
        )
    };
    if cmd == "benchmark" {
        apply(&mut j.p.blocks[0])?;
        j.p.validate()?;
        println!("{}", benchmark(j, &|_| {})?);
        return Ok(());
    }
    let out = PathBuf::from(get("--output").ok_or("--output required")?);
    let mut rows = vec![];
    if cmd == "batch" {
        let ext = get("--format").unwrap_or("wav");
        if !matches!(ext, "wav" | "mp3" | "flac") {
            return Err("Unknown export format".into());
        }
        fs::create_dir_all(&out)?;
        for f in fs::read_dir(get("--folder").ok_or("--folder required")?)? {
            let path = f?.path();
            if path.is_file()
                && matches!(
                    path.extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase()
                        .as_str(),
                    "txt" | "md" | "pdf" | "docx" | "epub"
                )
            {
                let dest = out.join(path.file_name().unwrap()).with_extension(ext);
                rows.push((Some(path), dest));
            }
        }
        rows.sort();
        if rows.is_empty() {
            return Err("No supported documents".into());
        }
    } else {
        if ["--input", "--text", "--project"]
            .iter()
            .filter(|k| get(k).is_some())
            .count()
            != 1
        {
            return Err("Choose one text, input or project".into());
        }
        rows.push((get("--input").map(PathBuf::from), out));
    }
    let mut planned = std::collections::HashSet::new();
    for (_, dest) in &rows {
        if !matches!(
            dest.extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase()
                .as_str(),
            "wav" | "mp3" | "flac"
        ) {
            return Err("Expected .wav, .flac or .mp3".into());
        }
        let mut paths = vec![dest.clone()];
        if let Some(sub) = get("--captions") {
            if !matches!(sub, "srt" | "vtt" | "json") {
                return Err("Unknown captions format".into());
            }
            paths.push(dest.with_extension(sub))
        }
        if get("--words").is_some() {
            paths.push(dest.with_extension("words.json"))
        }
        for p in paths {
            if p.exists() || !planned.insert(p.to_string_lossy().to_lowercase()) {
                return Err(format!("Output collision: {}", p.display()).into());
            }
        }
    }
    for (input, dest) in rows {
        let mut p = Project::default();
        if let Some(path) = input {
            p = import(&path, &p, &Block::default())?
        } else if let Some(path) = get("--project") {
            p = Project::load(Path::new(path))?
        } else {
            p.blocks = paragraphs(get("--text").ok_or("Missing text")?, &Block::default())
        }
        for b in p.blocks.iter_mut().filter(|b| !b.locked) {
            apply(b)?
        }
        if let Some(rate) = get("--rate") {
            p.quality.rate = rate.parse()?
        }
        if let Some(k) = get("--kbps") {
            p.quality.kbps = k.parse()?
        }
        if get("--stereo").is_some() {
            p.quality.stereo = true
        }
        j.p = p;
        let t = engine.render(&j, &|_| {})?;
        t.export(&dest)?;
        if let Some(sub) = get("--captions") {
            t.export(&dest.with_extension(sub))?
        }
        if get("--words").is_some() {
            atomic(
                &dest.with_extension("words.json"),
                &captions(&words(&t, &t.cues)?, t.pcm.len(), "json")?,
            )?
        }
        println!("{}   {:.2}s", dest.display(), t.seconds());
    }
    Ok(())
}
#[derive(serde::Deserialize)]
struct Request {
    input: String,
    model: Option<String>,
    voice: Option<String>,
    speed: Option<f32>,
    language: Option<String>,
    response_format: Option<String>,
}
fn request(
    stream: &mut TcpStream,
    engine: &mut Engine,
    config: Config,
    port: u16,
) -> Res<(&'static str, Vec<u8>)> {
    let mut h = Vec::new();
    while !h.ends_with(b"\r\n\r\n") {
        if h.len() > 8192 {
            return Err("Headers too large".into());
        }
        let mut b = [0];
        stream.read_exact(&mut b)?;
        h.push(b[0])
    }
    let mut lines = std::str::from_utf8(&h)?.lines();
    let route = lines.next().ok_or("Missing path")?;
    let mut headers = HashMap::new();
    for line in lines.filter(|s| !s.is_empty()) {
        let (name, v) = line.split_once(':').ok_or("Bad header")?;
        if headers.insert(name.to_lowercase(), v.trim()).is_some() {
            return Err("Duplicate header".into());
        }
    }
    let header = |k: &str| headers.get(k).copied().unwrap_or("");
    // Consume bounded bodies before replying so Windows does not reset the socket on close.
    let n = headers
        .get("content-length")
        .map(|v| v.parse::<usize>())
        .transpose()?
        .unwrap_or(0);
    if n > 65536 {
        return Err("Body too large".into());
    }
    let mut data = vec![0; n];
    stream.read_exact(&mut data)?;
    if headers.contains_key("origin")
        || headers.contains_key("transfer-encoding")
        || ![format!("127.0.0.1:{port}"), format!("localhost:{port}")]
            .iter()
            .any(|v| v == header("host"))
    {
        return Err("Local clients only".into());
    }
    if let Ok(token) = std::env::var("KOKORO_API_KEY")
        && header("authorization") != format!("Bearer {token}")
    {
        return Err("Authorization required".into());
    }
    if route == "GET /health HTTP/1.1" {
        return Ok(("application/json", br#"{"ready":true}"#.to_vec()));
    }
    if !matches!(
        route,
        "POST /speech HTTP/1.1" | "POST /v1/audio/speech HTTP/1.1"
    ) || header("content-type").split(';').next() != Some("application/json")
    {
        return Err("POST JSON to /speech or /v1/audio/speech".into());
    }
    let req: Request = serde_json::from_slice(&data)?;
    if req.input.chars().count() > 4096 || req.input.contains('[') {
        return Err("Send up to 4096 plain text characters without markup.".into());
    }
    let (ext, mime) = match req
        .response_format
        .as_deref()
        .unwrap_or(if route.contains("/v1/") { "mp3" } else { "wav" })
    {
        "mp3" => ("mp3", "audio/mpeg"),
        "wav" => ("wav", "audio/wav"),
        "pcm" => ("pcm", "application/octet-stream"),
        "flac" => ("flac", "audio/flac"),
        _ => return Err("Unknown response_format".into()),
    };
    let mut j = new_job();
    j.config = config;
    let b = &mut j.p.blocks[0];
    b.text = req.input;
    source(
        b,
        req.model.as_deref(),
        req.voice.as_deref(),
        req.language.as_deref(),
        req.speed,
    )?;
    let t = engine.render(&j, &|_| {})?;
    if ext == "pcm" {
        return Ok((mime, raw(&t.pcm)));
    }
    let tmp = data_dir().join(format!("api-{}-{}.{ext}", std::process::id(), uid()));
    let bytes = t.export(&tmp).and_then(|_| Ok(fs::read(&tmp)?));
    let _ = fs::remove_file(tmp);
    Ok((mime, bytes?))
}
fn serve(port: u16, once: bool, engine: &mut Engine, config: Config) -> Res<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let port = listener.local_addr()?.port();
    println!("Listening on 127.0.0.1:{port}");
    for conn in listener.incoming() {
        let mut stream = conn?;
        stream.set_read_timeout(Some(Duration::from_secs(8)))?;
        stream.set_write_timeout(Some(Duration::from_secs(20)))?;
        let (status, mime, body) = match request(&mut stream, engine, config, port) {
            Ok((m, b)) => ("200 OK", m, b),
            Err(e) => (
                "400 Bad Request",
                "application/json",
                serde_json::to_vec(&serde_json::json!({"error":{"message":e.to_string()}}))?,
            ),
        };
        let _=write!(stream,"HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).and_then(|_|stream.write_all(&body));
        if once {
            break;
        }
    }
    Ok(())
}
