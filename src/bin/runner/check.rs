use super::*;
use std::io::Write;
pub fn check(mode: &str) -> Res<()> {
    let root = data_dir();
    fs::create_dir_all(&root)?;
    let mut log = fs::File::create(root.join(format!("{mode}.log")))?;
    let mut engine = Engine::new();
    let mut p = Project::default();
    p.title = "Moonrise".into();
    p.dictionary = "AI = artificial intelligence\nNASA = Nassa".into();
    p.blocks = paragraphs(
        "AI can change everything.\r\n\r\nLook at the moon.",
        &Block::default(),
    );
    p.blocks[1].voice = "am_adam".into();
    p.blocks[1].speed = 1.15;
    p.blocks[0].blend = 25;
    let mut job = Render {
        control: Arc::default(),
        batch: false,
        p,
        config: Config {
            gpu: mode == "gpu",
            threads: 4,
        },
        preview: false,
        force: true,
        cancel: Arc::default(),
    };
    if mode == "downloads" {
        if assets() != root.join("Assets")
            || pocket_dir() != root.join("Engines/pocket-tts-english-q8_0")
        {
            return Err("Use an isolated empty profile".into());
        }
        let report = |s: String| {
            let _ = fs::write(root.join("progress.txt"), s);
        };
        for pack in [Pack::Pocket, Pack::Languages, Pack::Kokoro] {
            setup(pack, &job.cancel, &report)?;
            writeln!(log, "PASS {pack:?} download and verification")?;
        }
        assert!(pocket_ready() && helper_ready("ipa") && installed());
        return Ok(());
    }
    if mode == "manager" {
        // Never run deletion tests against a user's asset folder.
        let dir = root.join("Manager-fixture");
        if assets() != dir || dir.exists() {
            return Err("Set KOKORO_ASSETS to a fresh Manager-fixture in the check folder".into());
        }
        let id = "voices/af_heart.bin";
        let path = dir.join(id);
        let cancel = AtomicBool::new(false);
        let download = || manage(id, false, &cancel, &|_| {});
        manage(id, false, &cancel, &|s| {
            if s.starts_with("Downloading") {
                cancel.store(true, Ordering::Relaxed)
            }
        })
        .expect_err("expected interruption");
        assert!(!path.exists());
        cancel.store(false, Ordering::Relaxed);
        download()?;
        let original = fs::read(&path)?;
        fs::write(&path, b"partial")?;
        assert!(manage(id, true, &cancel, &|_| {}).is_err());
        download()?;
        assert_eq!(original, fs::read(&path)?);
        manage(id, true, &cancel, &|_| {})?;
        assert!(!path.exists());
        assert!(manage("../other", true, &cancel, &|_| {}).is_err());
        writeln!(
            log,
            "PASS interrupted download, retry, partial repair, protected removal, catalog bounds"
        )?;
        return Ok(());
    }
    if mode == "extension" {
        let mut j = new_job();
        j.force = true;
        j.p.blocks[0].text = "In the quiet of the morning, a new story begins.".into();
        for id in [3, 1, 2, 0] {
            j.p.blocks[0].source.model = id;
            let start = Instant::now();
            let t = engine.render(&j, &|_| {})?;
            assert!(t.pcm.len() > 12000 && t.pcm.iter().any(|x| x.unsigned_abs() > 100));
            t.export(&root.join(format!("sample{id}.wav")))?;
            writeln!(
                log,
                "PASS {} {:.2}s / {:.2}s",
                BACKEND.lock().unwrap(),
                start.elapsed().as_secs_f32(),
                t.seconds()
            )?;
            let w = words(&t, &t.cues)?;
            assert_eq!(w.len(), 10);
            atomic(
                &root.join(format!("words{id}.json")),
                &captions(&w, t.pcm.len(), "json")?,
            )?;
        }
        for ((lang, _, prefix), text) in LANG.iter().zip([
            "Hello!",
            "A simple story.",
            "Buenos días.",
            "Bonjour le monde.",
            "नमस्ते दुनिया",
            "Buongiorno.",
            "こんにちは",
            "Olá mundo.",
            "欢迎大家",
        ]) {
            let b = &mut j.p.blocks[0];
            b.voice = voices()
                .into_iter()
                .find(|s| s.starts_with(*prefix))
                .unwrap();
            b.source.lang = lang.to_string();
            b.text = text.into();
            let take = engine.render(&j, &|_| {})?;
            assert!(take.seconds() > 0.1);
            writeln!(log, "PASS {lang} {:.2}", take.seconds())?;
        }
        let b = &mut j.p.blocks[0];
        b.text = "This is a conversation.".into();
        b.source.lang.clear();
        b.source.mix = vec![
            ("af_heart".into(), 30),
            ("am_adam".into(), 40),
            ("af_bella".into(), 30),
        ];
        let t = engine.render(&j, &|_| {})?;
        assert!(t.seconds() > 0.4);
        t.project.write(&root.join("mixed.json"))?;
        assert!(Project::load(&root.join("mixed.json"))?.speech_eq(&t.project));
        writeln!(log, "PASS weighted blend and round trip")?;
        let mut joined = Take::default();
        let mut boundaries = vec![];
        for word in ["We", "tell", "stories", "together"] {
            j.p.blocks[0].text = word.into();
            let t = engine.render(&j, &|_| {})?;
            if !joined.pcm.is_empty() {
                boundaries.push(joined.pcm.len() + 2400);
                joined.pcm.resize(joined.pcm.len() + 4800, 0)
            }
            joined.pcm.extend(t.pcm);
        }
        let cues = [Cue {
            block: "one".into(),
            start: 0,
            end: joined.pcm.len(),
            text: "We tell stories together".into(),
        }];
        let timed = words(&joined, &cues)?;
        let errors: Vec<_> = boundaries
            .iter()
            .zip(&timed)
            .map(|(k, c)| c.end.abs_diff(*k) / 24)
            .collect();
        writeln!(log, "PASS isolated word boundary error in ms {errors:?}")?;
        assert_eq!(timed.len(), 4);
        j.p.blocks[0].source.model = 2;
        j.config.gpu = true;
        let _ = engine.render(&j, &|_| {})?;
        assert!(BACKEND.lock().unwrap().contains("Fallback"));
        writeln!(log, "PASS INT8 GPU request fell back to CPU")?;
        return Ok(());
    }
    if mode == "production" {
        return production(&mut engine, job, &mut log);
    }
    if mode == "creator" || mode == "long" {
        return creator(mode, &mut engine, job, &mut log);
    }
    if mode == "editor" {
        ui::check_editor()?;
        writeln!(
            log,
            "PASS layout restore, disconnected display fallback, text contrast, inline break insertion, split, merge, reorder, duplicate, delete, autosave, selection preview, force render"
        )?;
        return Ok(());
    }
    if mode == "install" {
        install(&job.cancel, &|s| eprintln!("{s}"))?;
        assert!(installed());
        writeln!(log, "PASS verified FP32 + 54 voice files")?;
        return Ok(());
    }
    if mode == "voices" {
        for id in voices() {
            job.p.blocks.truncate(1);
            job.p.blocks[0].text = "Listen.".into();
            job.p.blocks[0].voice = id.clone();
            job.p.blocks[0].blend = 0;
            let a = engine.render(&job, &|_| {})?;
            assert!(a.pcm.len() > 2000);
            writeln!(log, "PASS {id}")?;
        }
        return Ok(());
    }
    if mode == "documents" {
        let mut doc = import(&root.join("input.docx"), &job.p, &Block::default())?;
        if doc.blocks.len() > 1 {
            let text = doc
                .blocks
                .iter()
                .map(|b| b.text.clone())
                .collect::<Vec<_>>()
                .join(" ");
            assert!(text.contains("• First") && text.contains("A | B"));
        }
        doc = import(&root.join("input.epub"), &job.p, &Block::default())?;
        if doc.blocks.len() > 1 {
            assert!(
                doc.blocks[0].text.contains("Hello")
                    && doc.blocks[1].text.contains("Second")
                    && doc.blocks.len() == 2
            )
        }
        let protected = root.join("protected.pdf");
        fs::write(&protected, b"%PDF-1.5 /Encrypt")?;
        assert!(
            script::pdf(&protected)
                .unwrap_err()
                .to_string()
                .contains("Protected")
        );
        let scan = root.join("scan.pdf");
        let mut bytes = fs::read(root.join("input.pdf"))?;
        if let Some(pos) = bytes.windows(11).position(|v| v == b"Hello World") {
            bytes[pos..pos + 11].fill(b' ');
            fs::write(&scan, bytes)?;
            assert!(
                import(&scan, &job.p, &Block::default())
                    .unwrap_err()
                    .to_string()
                    .contains("OCR")
            )
        }
        writeln!(
            log,
            "PASS DOCX lists/tables, EPUB spine, protected files, scan warning"
        )?;

        for name in ["docx", "epub", "pdf", "txt", "md"] {
            let p = import(
                &root.join(format!("input.{name}")),
                &job.p,
                &Block::default(),
            )?;
            assert!(p.blocks[0].text.contains("Hello"));
            writeln!(log, "PASS {name}")?;
        }
        return Ok(());
    }
    assert_eq!(
        spoken("AI and NASA.", &job.p.dictionary)?,
        "artificial intelligence and Nassa."
    );
    assert_eq!(timestamp(24000 * 3661 + 12000), "01:01:01,500");
    assert_eq!(job.p.blocks.len(), 2);
    assert!(spoken("test", "oops").is_err());
    let t = Instant::now();
    let a = engine.render(&job, &|s| eprintln!("{s}"))?;
    writeln!(
        log,
        "PASS {:?} {:.2}s audio rendered in {:.2}s",
        job.config,
        a.seconds(),
        t.elapsed().as_secs_f32()
    )?;
    assert!(a.seconds() > 1.);
    assert!(a.srt.contains("AI can change"));
    assert_eq!(a.pcm.iter().map(|x| x.unsigned_abs()).max(), Some(29204));
    if mode == "gpu" {
        a.export(&root.join("gpu.wav"))?;
        return Ok(());
    }
    a.record()?;
    let hist = fs::read_dir(root.join("History"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter(|p| p.with_extension("wav").is_file() && p.with_extension("srt").is_file())
        .max()
        .unwrap();
    let loaded = Take::restore(&hist)?;
    assert_eq!(loaded.project, a.project);
    assert_eq!(loaded.pcm, a.pcm);
    let damaged = root.join("truncated-history.json");
    fs::copy(&hist, &damaged)?;
    fs::copy(hist.with_extension("srt"), damaged.with_extension("srt"))?;
    let wav = fs::read(hist.with_extension("wav"))?;
    fs::write(damaged.with_extension("wav"), &wav[..wav.len() - 2])?;
    assert!(Take::restore(&damaged).is_err());
    writeln!(log, "PASS truncated WAV rejected")?;
    for ext in ["wav", "flac", "mp3", "srt"] {
        a.export(&root.join(format!("sample.{ext}")))?;
        writeln!(log, "PASS {ext}")?
    }
    job.force = false;
    job.p.blocks[0].gap += 1.;
    let b = engine.render(&job, &|_| {})?;
    assert_eq!(b.reused, 2);
    assert_eq!(b.pcm.len() - a.pcm.len(), 24000);
    job.p.blocks[1].text = "New sentence.".into();
    let b = engine.render(&job, &|_| {})?;
    assert!(b.reused >= 1);
    job.p.blocks[0].blend = 0;
    job.p.blocks.truncate(1);
    let c = engine.render(&job, &|_| {})?;
    assert_ne!(a.pcm[..20000], c.pcm[..20000]);
    writeln!(
        log,
        "PASS dictionary, blend, cache, timestamps, normalization, project and history"
    )?;
    job.cancel.store(true, Ordering::Relaxed);
    assert!(engine.render(&job, &|_| {}).is_err());
    job.cancel.store(false, Ordering::Relaxed);
    let out = root.join(format!("Batch-{}", stamp()));
    fs::create_dir_all(&out)?;
    let files = vec![out.join("first.txt"), out.join("second.txt")];
    for f in &files {
        fs::write(f, "Hello.")?
    }
    engine.handle(Task::Batch(job, files, out.clone(), "wav".into()), &|_| {})?;
    assert!(out.join("002 - second.srt").is_file() && out.join("001 - first.wav").is_file());
    writeln!(log, "PASS cancellation and batch")?;
    Ok(())
}

fn creator(mode: &str, engine: &mut Engine, mut job: Render, log: &mut fs::File) -> Res<()> {
    let root = data_dir();
    let dir = root.join(format!("test-{}", stamp()));
    fs::create_dir_all(&dir)?;
    let old = dir.join("legacy.json");
    fs::write(
        &old,
        r#"{"title":"Before","blocks":[{"text":"One."},{"text":"Two."}]}"#,
    )?;
    let mut p = Project::load(&old)?;
    assert_ne!(p.blocks[0].id, p.blocks[1].id);
    assert_eq!(p.schema, 2);
    p.write(&old)?;
    assert_eq!(Project::load(&old)?, p);
    let mut duplicate = p.clone();
    duplicate.blocks[1].id = duplicate.blocks[0].id.clone();
    let dupe = dir.join("duplicate.json");
    duplicate.write(&dupe)?;
    let migrated = Project::load(&dupe)?;
    assert_ne!(migrated.blocks[0].id, migrated.blocks[1].id);
    let prev = p.clone();
    let mut undo = Edits::default();
    undo.record(prev.clone(), false);
    p.blocks.remove(0);
    assert!(undo.step(&mut p, false));
    assert_eq!(prev, p);
    assert!(undo.step(&mut p, true));
    assert_eq!(p.blocks.len(), 1);
    backup(&old)?;
    fs::write(&old, "{broken")?;
    backup(&old)?;
    assert!(
        files_in("Recovery")
            .iter()
            .any(|p| p.extension().is_some_and(|s| s == "damaged"))
    );
    writeln!(
        log,
        "PASS migration, distinct stable IDs, undo/redo, damaged draft backup"
    )?;
    let mut lib = Library::default();
    lib.remember("af_heart");
    lib.remember("am_adam");
    lib.favorites.push("bf_alice".into());
    assert_eq!(lib.filtered(&voices(), "alice", "UK", "F", 1), ["bf_alice"]);
    assert_eq!(lib.filtered(&voices(), "", "US", "M", 2), ["am_adam"]);
    let style = job.p.blocks[0].style();
    lib.presets.insert("Example".into(), style.clone());
    let preset = dir.join("preset.json");
    atomic(&preset, &serde_json::to_vec(&lib.presets)?)?;
    let mut restored = Library::default();
    restored.import(&preset)?;
    assert_eq!(lib.presets, restored.presets);
    writeln!(
        log,
        "PASS voice filtering, favorites, recents, preset round trip"
    )?;
    if mode == "long" {
        job.force = false;
        job.p.blocks = vec![Block {
            text: "The moon is rising.".into(),
            gap: 0.3,
            ..Default::default()
        }];
        let first = engine.render(&job, &|_| {})?;
        let mut b = first.project.blocks[0].clone();
        b.locked = true;
        let repeats = (1801.0 / (first.seconds() + b.gap)).ceil() as usize;
        job.p.blocks = (0..repeats)
            .map(|_| {
                let mut b = b.clone();
                b.id = uid();
                b
            })
            .collect();
        let initial = Library::load();
        let mut constrained = initial.clone();
        constrained.memory_mb = 16;
        constrained.save()?;
        let limited = engine.render(&job, &|_| {});
        initial.save()?;
        assert!(
            limited
                .err()
                .is_some_and(|e| e.to_string().contains("limit"))
        );
        let now = Instant::now();
        let t = engine.render(&job, &|_| {})?;
        assert!(t.seconds() >= 1800. && t.reused == repeats);
        t.export(&dir.join("long.wav"))?;
        t.export(&dir.join("long.srt"))?;
        writeln!(
            log,
            "PASS {} seconds, {} cached blocks in {:.2}s",
            t.seconds(),
            repeats,
            now.elapsed().as_secs_f32()
        )?;
        return Ok(());
    }
    job.p.blocks[0].text = "AI can help. Is that true?".into();
    job.p.blocks[0].gap = 0.8;
    let first = engine.render(&job, &|_| {})?;
    assert_eq!(first.cues.len(), 3);
    assert_eq!(first.cues[2].start - first.cues[1].end, 19200);
    assert_eq!(first.cues[0].text, "AI can help.");
    let mut changed = first.project.clone();
    changed.blocks.truncate(1);
    changed.blocks[0].speed = 1.25;
    job.p = changed;
    job.preview = true;
    let second = engine.render(&job, &|_| {})?;
    let b = &second.project.blocks[0];
    assert_eq!(b.versions.len(), 2);
    let mut chosen = b.clone();
    chosen.choose(0);
    assert_eq!(chosen.speed, 1.);
    chosen.locked = true;
    chosen.speaker = "Host".into();
    chosen.choose(1);
    assert_eq!(chosen.chosen, Some(0));
    job.p = first.project.clone();
    job.p.blocks[0] = chosen;
    job.p.blocks[1].speaker = "Host".into();
    let mut new_style = style.clone();
    new_style.a = "bf_alice".into();
    job.p.assign("Host", new_style);
    assert_eq!(job.p.blocks[0].voice, "af_heart");
    assert_eq!(job.p.blocks[1].voice, "bf_alice");
    job.p.write(&dir.join("reopen.json"))?;
    job.p = Project::load(&dir.join("reopen.json"))?;
    let h = root.join("History");
    fs::create_dir_all(&h)?;
    job.p.write(&h.join("000-active.json"))?;
    prev.write(&h.join("001-old.json"))?;
    prev.write(&h.join("z-latest.json"))?;
    lib.history_limit = 1;
    lib.cache_mb = 0;
    trim_storage(&lib, &job.p)?;
    assert!(
        h.join("000-active.json").exists()
            && h.join("z-latest.json").exists()
            && !h.join("001-old.json").exists()
    );
    assert_eq!(usage("Cache"), 0);
    fs::remove_file(h.join("000-active.json"))?;
    fs::remove_file(h.join("z-latest.json"))?;
    let mut collisions = Queue {
        ext: "wav".into(),
        template: "{title}".into(),
        ..Default::default()
    };
    collisions.add(dir.join("demo.txt"));
    collisions.add(dir.join("Demo.md"));
    assert!(collisions.validate_names(&collisions.rows).is_err());
    collisions.template = "{number}-{title}".into();
    collisions.validate_names(&collisions.rows)?;
    writeln!(
        log,
        "PASS history retention, protected project, cache limits and batch name collisions"
    )?;
    let locked = job.p.blocks[0].version().unwrap().read()?;
    job.force = false;
    job.preview = false;
    job.p.dictionary = "AI = hey".into();
    let t = engine.render(&job, &|_| {})?;
    assert_eq!(&t.pcm[..locked.len()], &first.pcm[..locked.len()]);
    assert_eq!(t.reused, 1);
    assert_eq!(t.project.blocks[0].version().unwrap().read()?, locked);
    writeln!(
        log,
        "PASS new takes, choose, approval, speaker update, reload and cache deletion"
    )?;
    let mut plan = Bundle {
        dir: dir.clone(),
        template: "{title}".into(),
        format: "wav".into(),
        first: 0,
        last: 1,
        cues: t.cues.clone(),
    };
    plan.cues[0].text = "Café & tea\n音声".into();
    plan.save(&t)?;
    assert!(plan.save(&t).is_err());
    assert_eq!(plan.paths(&t)?.len(), 6);
    let vtt = fs::read_to_string(dir.join("Moonrise.vtt"))?;
    assert!(vtt.contains("Café &amp; tea\n音声") && vtt.starts_with("WEBVTT"));
    let json: serde_json::Value = serde_json::from_slice(&fs::read(dir.join("Moonrise.json"))?)?;
    assert_eq!(json[0]["start_ms"], 0);
    plan.first = 1;
    plan.template = "excerpt".into();
    plan.save(&t)?;
    assert!(fs::read_to_string(dir.join("excerpt.srt"))?.contains("00:00:00,000 -->"));
    plan.cues[1].start = 0;
    assert!(validate_cues(&plan.cues, t.pcm.len()).is_err());
    assert!(output_name("../file", "demo", 1).is_err());
    let (spoken, fixed, duration) = t.project.estimate();
    assert!((duration - t.seconds()).abs() < 0.001);
    assert!(spoken > 0. && fixed > 0.);
    writeln!(
        log,
        "PASS sentence timing, captions, Unicode, clip package, range offsets, collision and invalid cue checks"
    )?;
    let paused = job.control.clone();
    paused.paused.store(true, Ordering::Relaxed);
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(160));
        paused.paused.store(false, Ordering::Relaxed)
    });
    let now = Instant::now();
    job.control.wait(&job.cancel)?;
    handle.join().unwrap();
    assert!(now.elapsed().as_millis() >= 120);
    let files = [dir.join("one.txt"), dir.join("two.txt")];
    fs::write(&files[0], "A short test.")?;
    job.p.blocks = vec![Block::default()];
    let control = job.control.clone();
    let again = || Render {
        p: Project::default(),
        control: control.clone(),
        config: Config {
            threads: 4,
            gpu: false,
        },
        force: false,
        preview: false,
        batch: true,
        cancel: Arc::default(),
    };
    engine.handle(
        Task::Batch(job, files.to_vec(), dir.clone(), "wav".into()),
        &|_| {},
    )?;
    let mut q: Queue = load("Queue.json").unwrap();
    assert_eq!(q.rows[0].state, "Saved");
    assert!(q.rows[1].state.starts_with("Failed"));
    q.retry();
    assert_eq!(q.rows[0].state, "Saved");
    fs::write(&files[1], "A short test.")?;
    *control.queue.lock().unwrap() = q;
    engine.handle(
        Task::Batch(again(), vec![], dir.clone(), "wav".into()),
        &|_| {},
    )?;
    assert!(
        control
            .queue
            .lock()
            .unwrap()
            .rows
            .iter()
            .all(|r| r.state == "Saved")
    );
    control.queue.lock().unwrap().reset();
    engine.handle(
        Task::Batch(again(), vec![], dir.clone(), "wav".into()),
        &|_| {},
    )?;
    assert!(
        control
            .queue
            .lock()
            .unwrap()
            .rows
            .iter()
            .all(|r| r.state == "Skipped")
    );
    writeln!(
        log,
        "PASS pause/resume, persistent batch, failed-file retry, output skipping and recovery"
    )?;
    Ok(())
}

fn production(engine: &mut Engine, mut job: Render, log: &mut fs::File) -> Res<()> {
    let dir = data_dir().join(format!("production-{}", stamp()));
    fs::create_dir_all(&dir)?;
    let p = &mut job.p;
    p.blocks[0].text = "Rust rust RUST. Teh narraton.".into();
    p.blocks[1].text = "Rust".into();
    p.blocks[1].locked = true;
    assert_eq!(script::search(p, "Rust", false)?[0].1, 3);
    assert_eq!(script::search(p, "Rust", true)?[0].1, 1);
    let mut edits = Edits::default();
    edits.record(p.clone(), false);
    script::replace_all(p, "Rust", "$1", false)?;
    assert_eq!(p.blocks[1].text, "Rust");
    assert!(p.blocks[0].text.starts_with("$1 $1"));
    assert!(edits.step(p, false));
    assert!(script::spelling(p).contains(&"narraton".to_string()));
    let rules = Rules {
        clean: true,
        money: true,
        dates: true,
        letters: true,
        numbers: true,
    };
    let msg = script::pronounce(
        "**API**   2026-02-01 cost $2.05 on [BBC](https://a.test) ★",
        &rules,
        "API = interface",
    )?;
    assert_eq!(
        msg,
        "interface February first two thousand twenty six cost two dollars and five cents on B B C"
    );
    assert_eq!(
        script::pronounce("03/04/2025 2026-02-29 007 4.25", &rules, "")?,
        "03/04/2025 2026-02-29 zero zero seven four point two five"
    );
    assert_eq!(
        script::chapter_path("Book/OPS/", "../A%20B.xhtml#page"),
        "Book/A B.xhtml"
    );
    writeln!(
        log,
        "PASS search, locked replacements, undo, spelling, cleanup, dictionary precedence, numbers, currency, ambiguous dates"
    )?;
    p.blocks = vec![
        Block {
            text: "**Welcome.** [pause 0.4] Hello.".into(),
            rules: rules.clone(),
            gap: 0.3,
            ..Block::default()
        },
        Block {
            text: "Good morning. [scene] Thanks.".into(),
            ..Block::default()
        },
    ];
    let files = [dir.join("a.txt"), dir.join("b.md")];
    for f in &files {
        fs::write(f, "Welcome.")?
    }
    assert_eq!(archive::folder(&dir)?.len(), 2);
    assert_eq!(
        archive::import_files(&files, p, &p.blocks[0], true)?
            .blocks
            .len(),
        4
    );
    assert_eq!(
        archive::import_files(&files, p, &p.blocks[0], false)?
            .blocks
            .len(),
        2
    );
    let (tx, rx) = channel();
    *job.control.stream.lock().unwrap() = Some(tx);
    let take = engine.render(&job, &|_| {})?;
    assert_eq!(take.cues.len(), 4);
    assert_eq!(take.cues[1].start - take.cues[0].end, 9600);
    assert_eq!(take.cues[3].start - take.cues[2].end, 48000);
    assert!(
        !take.srt.contains("pause")
            && !take.srt.contains("scene")
            && take.srt.contains("**Welcome.**")
    );
    assert_eq!(rx.try_iter().flatten().count(), take.pcm.len());
    *job.control.stream.lock().unwrap() = None;
    job.force = false;
    let again = engine.render(&job, &|_| {})?;
    assert_eq!(take.pcm, again.pcm);
    writeln!(
        log,
        "PASS append and replace, file discovery, markup-free pauses, streaming and deterministic cache"
    )?;
    for i in 0..4 {
        let mut t = take.clone();
        t.project.master = Master::preset(i);
        t.master()?;
        assert!(t.after.loud.is_finite() && t.after.peak <= t.project.master.ceiling + 0.05);
        assert!((t.after.loud - t.project.master.lufs).abs() < 1.5);
        t.export(&dir.join(format!("master-{i}.wav")))?;
        assert_eq!(t.raw_track.as_ref().unwrap().0, take.pcm);
        assert_eq!(t.cues[1].start - t.cues[0].end, 9600);
        validate_cues(&t.cues, t.pcm.len())?;
        writeln!(
            log,
            "PASS {} {} → {}",
            PRESETS[i],
            t.before.desc(),
            t.after.desc()
        )?;
    }
    let mut trim = take.clone();
    trim.pcm.splice(0..0, vec![0; 24000]);
    for c in &mut trim.cues {
        c.start += 24000;
        c.end += 24000
    }
    trim.project.master = Master::preset(0);
    trim.master()?;
    assert_eq!(trim.cues[0].start, 120 * 24);
    let mut custom = take.project.clone();
    custom
        .chapters
        .insert(custom.blocks[0].id.clone(), "Intro".into());
    assert!(chapter_text(&custom, &take.cues).starts_with("00:00 Intro"));
    for rate in [24000, 44100, 48000] {
        for stereo in [false, true] {
            let q = Quality {
                rate,
                stereo,
                kbps: if rate == 24000 { 96 } else { 192 },
            };
            for ext in ["wav", "flac", "mp3"] {
                take.encode(
                    &dir.join(format!("voice-{rate}-{}.{ext}", 1 + stereo as usize)),
                    q,
                )?
            }
        }
    }
    writeln!(log, "PASS fades, trim, chapters and 18 audio combinations")?;
    custom.blocks[0].locked = true;
    let src = dir.join("local.json");
    custom.write(&src)?;
    let copy = archive::project_copy(&src, "Test copy", true)?;
    let renamed = archive::project_copy(&copy, "Renamed", false)?;
    assert!(!copy.exists() && src.exists() && Project::load(&renamed)?.title == "Renamed");
    let archive = dir.join("test.kokoro");
    archive::pack(&custom, &archive)?;
    let other = dir.join("clean-profile");
    let restored = archive::unpack(&archive, &other)?;
    assert_eq!(restored, custom);
    for b in restored.blocks {
        let v = b.version().unwrap();
        assert_eq!(
            digest(&fs::read(other.join("Takes").join(&v.audio))?),
            v.audio
        )
    }
    let mut q = Queue {
        template: "{title}".into(),
        ext: "wav".into(),
        ..Default::default()
    };
    for voice in ["af_heart", "am_adam"] {
        q.add(files[0].clone());
        q.rows.last_mut().unwrap().voice = voice.into()
    }
    q.validate_names(&q.rows)?;
    q.dir = dir.clone();
    *job.control.queue.lock().unwrap() = q;
    job.p.blocks.truncate(1);
    engine.handle(Task::Batch(job, vec![], dir.clone(), "wav".into()), &|_| {})?;
    assert!(dir.join("a - af_heart.wav").exists() && dir.join("a - am_adam.srt").exists());
    writeln!(
        log,
        "PASS duplicate, rename, portable manifest and takes in a clean directory, multi-voice batch"
    )?;
    Ok(())
}
