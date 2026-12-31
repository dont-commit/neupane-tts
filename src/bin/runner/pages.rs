impl Runner {
    fn reorder(&mut self, from: usize, to: usize) {
        if from == to || from >= self.p.blocks.len() || to >= self.p.blocks.len() {
            return;
        }
        let b = self.p.blocks.remove(from);
        self.p.blocks.insert(to, b);
        self.selected = to;
        self.selection.clear();
        self.rev += 1;
        self.scroll_to = true;
    }
    fn remember_folder(&mut self, p: PathBuf) {
        self.w.folder = p.clone();
        self.w.lib.dir = p;
        let _ = self.w.lib.save();
    }
    fn folder(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("Choose folder…").clicked()
                && let Some(p) = rfd::FileDialog::new()
                    .set_directory(&self.w.folder)
                    .pick_folder()
            {
                self.remember_folder(p)
            }
            if self.w.folder.is_dir() && ui.link("Open folder").clicked() {
                let _ = std::process::Command::new("explorer.exe")
                    .arg(&self.w.folder)
                    .spawn();
            }
            ui.add(Label::new(sub(self.w.folder.display().to_string())).truncate())
                .on_hover_text(self.w.folder.display().to_string());
        });
    }
    fn timing(&mut self, ui: &mut Ui) {
        let (spoken, fixed, current) = self.p.estimate();
        let (est, label) = self.duration_label(current);
        ui.label(title("Target duration", 17.));
        ui.horizontal(|ui| {
            ui.add(
                DragValue::new(&mut self.p.target)
                    .range(0..=86400)
                    .suffix(" sec"),
            );
            for n in [30, 60, 180] {
                if ui.small_button(format!("{n}s")).clicked() {
                    self.p.target = n;
                }
            }
        });
        ui.label(sub(format!("{}   ·   Fixed   {}", label, precise(fixed))));
        if let Some(t) = self
            .w
            .full
            .as_ref()
            .filter(|t| !self.p.speech_eq(&t.project))
        {
            ui.label(sub(format!("Last render   {:.2}s", t.seconds())));
        }
        if self.p.target > 0 {
            let rate = spoken / (self.p.target as f32 - fixed);
            if self.p.target <= 180 && est > self.p.target as f32 {
                ui.colored_label(shade(LILAC), "Over your Shorts target");
            }
            if (0.65..=1.5).contains(&rate) {
                if ui
                    .button(format!("Apply {:.2}× to unlocked blocks", rate))
                    .clicked()
                {
                    for b in &mut self.p.blocks {
                        if !b.locked {
                            b.speed = rate;
                        }
                    }
                }
            } else {
                ui.label(sub("Outside the speed range. Edit the text or pauses."));
            }
        } else {
            ui.label(sub(
                "Set seconds to suggest a speaking speed. Approved takes stay fixed.",
            ));
        }
        ui.separator();
        ui.label(
            sub(
                "Ctrl+B   Split at cursor\nCtrl+I   Insert block\nCtrl+M   Merge with next\nAlt+Up / Down   Move block\nCtrl+Space   Play / pause\nAlt+Left / Right   Jump 5s",
            ),
        );
    }
    fn library(&mut self, ui: &mut Ui) {
        let i = self.selected;
        let locked = self.p.blocks[i].locked;
        ui.horizontal(|ui| {
            ui.label(title("Voice library", 24.));
            ui.label(sub(format!(
                "{} voices   ·   English pronunciation",
                self.names.len()
            )));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(format!("Back to block {:02}", i + 1)).clicked() {
                    self.page = 0;
                }
            });
        });
        let mut save = false;
        ui.horizontal(|ui| {
            ui.add_sized(
                [175., 32.],
                TextEdit::singleline(&mut self.w.query).hint_text("Search voices"),
            );
            ComboBox::from_id_salt("reg")
                .width(105.)
                .selected_text(if self.w.region == "All" {
                    "All origins"
                } else {
                    &self.w.region
                })
                .show_ui(ui, |ui| {
                    for code in ["All", "US", "UK", "ES", "FR", "IN", "IT", "JP", "BR", "CN"] {
                        ui.selectable_value(&mut self.w.region, code.into(), code);
                    }
                });
            ComboBox::from_id_salt("gender")
                .width(100.)
                .selected_text(match self.w.gender.as_str() {
                    "M" => "Male",
                    "F" => "Female",
                    _ => "All genders",
                })
                .show_ui(ui, |ui| {
                    for (k, l) in [("All", "All genders"), ("F", "Female"), ("M", "Male")] {
                        ui.selectable_value(&mut self.w.gender, k.into(), l);
                    }
                });
            for (n, l) in ["All", "Favorites", "Recent"].iter().enumerate() {
                ui.selectable_value(&mut self.w.list, n, *l);
            }
        });
        ui.horizontal(|ui| {
            ui.label(sub("Audition line"));
            save |= ui
                .add(TextEdit::singleline(&mut self.w.lib.phrase).desired_width(f32::INFINITY))
                .changed();
        });
        let choices = self.w.lib.filtered(
            &self.names,
            &self.w.query,
            &self.w.region,
            &self.w.gender,
            self.w.list,
        );
        let h = ui.available_height();
        ui.columns(
            2,
            |cols| {
                ScrollArea::vertical()
                    .id_salt("voices")
                    .max_height(h)
                    .show(
                        &mut cols[0],
                        |ui| {
                            if choices.is_empty() {
                                ui.label(sub("No matching voices."));
                            }
                            for name in choices {
                                ui.push_id(
                                    &name,
                                    |ui| {
                                        boxy(shade(CARD), 10)
                                            .show(
                                                ui,
                                                |ui| {
                                                    ui.set_width(ui.available_width() - 2.);
                                                    ui.horizontal(|ui| {
                                                        let fav = self.w.lib.favorites.contains(&name);
                                                        if ui
                                                            .selectable_label(fav, if fav { "Saved" } else { "Save" })
                                                            .on_hover_text("Toggle favorite")
                                                            .clicked()
                                                        {
                                                            if fav {
                                                                self.w.lib.favorites.retain(|v| v != &name)
                                                            } else {
                                                                self.w.lib.favorites.push(name.clone())
                                                            }
                                                            save = true;
                                                        }
                                                        ui.label(title(pretty(&name), 15.));
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                if ui.add_enabled(!locked, Button::new("Use")).clicked() {
                                                                    let b = &mut self.p.blocks[i];
                                                                    b.source.mix.clear();if b.source.model==3{b.source.model=0} b.voice = name.clone();
                                                                    b.blend = 0;
                                                                    b.speaker.clear();
                                                                    self.w.lib.remember(&name);
                                                                    save = true;
                                                                }
                                                                if ui
                                                                    .add_enabled(
                                                                        !self.busy && self.ready,
                                                                        Button::new("Listen"),
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    self.w.lib.remember(&name);
                                                                    save = true;
                                                                    self.listen(Block {
                                                                        text: self.w.lib.phrase.clone(),
                                                                        voice: name.clone(),
                                                                        ..Default::default()
                                                                    });
                                                                }
                                                            },
                                                        );
                                                    });
                                                },
                                            )
                                    },
                                );
                            }
                        },
                    );
                ScrollArea::vertical()
                    .id_salt("presets")
                    .max_height(h)
                    .show(
                        &mut cols[1],
                        |ui| {
                            boxy(shade(CARD), 15)
                                .show(
                                    ui,
                                    |ui| {
                                        let style = self.p.blocks[i].style();
                                        ui.label(title("Voice presets", 18.));
                                        ui.label(
                                            sub(
                                                format!(
                                                    "Block {:02}   ·   {}   ·   {:.2}×", i + 1, style.name(),
                                                    style.speed
                                                ),
                                            ),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                TextEdit::singleline(&mut self.w.preset)
                                                    .desired_width(157.)
                                                    .hint_text("Preset name"),
                                            );
                                            let k = self.w.preset.trim().to_string();
                                            if ui
                                                .add_enabled(!k.is_empty(), Button::new("Save current"))
                                                .clicked()
                                                && (!self.w.lib.presets.contains_key(&k)
                                                    || confirm("Replace existing preset?"))
                                            {
                                                self.w.lib.presets.insert(k, style.clone());
                                                save = true;
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            if ui.link("Import presets").clicked()
                                                && let Some(p) = project_dialog().pick_file()
                                            {
                                                match self.w.lib.import(&p) {
                                                    Ok(_) => save = true,
                                                    Err(e) => self.say(e.to_string(), true),
                                                }
                                            }
                                            if ui.link("Export presets").clicked()
                                                && let Some(p) = project_dialog()
                                                    .set_file_name("voices.json")
                                                    .save_file()
                                                && let Err(e) = atomic(
                                                    &p,
                                                    &serde_json::to_vec_pretty(&self.w.lib.presets).unwrap(),
                                                )
                                            {
                                                self.say(e.to_string(), true)
                                            }
                                        });
                                        for (k, v) in self.w.lib.presets.clone() {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.add_sized(
                                                        [120., 30.],
                                                        Label::new(title(&k, 14.)).truncate(),
                                                    )
                                                    .on_hover_text(v.name());
if ui.add_enabled(!self.busy,Button::new("Listen")).clicked(){let mut b=Block{text:self.w.lib.phrase.clone(),..Default::default()};v.apply(&mut b);self.listen(b)}
                                                if ui.add_enabled(!locked, Button::new("Use")).clicked() {
                                                    v.apply(&mut self.p.blocks[i]);
                                                    self.p.blocks[i].speaker.clear()
                                                }
                                                if ui
                                                    .button("Rename")
                                                    .on_hover_text("Enter the new name above first")
                                                    .clicked()
                                                {
                                                    let new = self.w.preset.trim().to_owned();
                                                    if !new.is_empty() && !self.w.lib.presets.contains_key(&new)
                                                    {
                                                        self.w.lib.presets.remove(&k);
                                                        self.w.lib.presets.insert(new, v);
                                                        save = true;
                                                    } else {
                                                        self.say("Enter an unused preset name above.", true)
                                                    }
                                                }
                                                if ui.link("Delete").clicked() {
                                                    self.w.lib.presets.remove(&k);
                                                    save = true;
                                                }
                                            });
                                        }
                                    },
                                );
                            boxy(shade(CARD), 15)
                                .show(
                                    ui,
                                    |ui| {
                                        ui.label(title("Project speakers", 18.));
                                        ui.label(
                                            sub(
                                                "Assign a name to the current voice. Update changes every unlocked block using that speaker.",
                                            ),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                TextEdit::singleline(&mut self.w.speaker)
                                                    .desired_width(155.)
                                                    .hint_text("Speaker name"),
                                            );
                                            let k = self.w.speaker.trim().to_string();
                                            if ui
                                                .add_enabled(
                                                    !locked && !k.is_empty()
                                                        && !self.p.speakers.contains_key(&k),
                                                    Button::new("Create & assign"),
                                                )
                                                .clicked()
                                            {
                                                self.p.blocks[i].speaker = k.clone();
                                                self.p.assign(&k, self.p.blocks[i].style())
                                            }
                                        });
                                        for (k, s) in self.p.speakers.clone() {
                                            ui.separator();
                                            ui.label(title(format!("{k}   ·   {}", s.name()), 15.));
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .add_enabled(!locked, Button::new("Assign to block"))
                                                    .clicked()
                                                {
                                                    s.apply(&mut self.p.blocks[i]);
                                                    self.p.blocks[i].speaker = k.clone();
                                                }
                                                if ui.button("Update from block").clicked()
                                                    && confirm(
                                                        "Apply current voice to unlocked dialogue lines?",
                                                    )
                                                {
                                                    self.p.assign(&k, self.p.blocks[i].style());
                                                    if !locked {
                                                        self.p.blocks[i].speaker = k.clone();
                                                    }
                                                }
                                            });
                                        }
                                    },
                                );
                        },
                    );
            },
        );
        if save && let Err(e) = self.w.lib.save() {
            self.say(e.to_string(), true)
        }
    }
    fn captions_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(title("Captions & clips",24.));hint(ui,"Subtitle formats","SRT and WebVTT are timed subtitle files. JSON stores structured timings for editors. Word estimates use speech energy and word length inside each sentence. Check them by ear before publishing.");
            if ui.button("Back to studio").clicked() {
                self.page = 0;
            }
        });
        let Some(t) = self.w.full.clone() else {
            ui.label(sub(
                "Generate a full narration or open a recorded project to edit captions.",
            ));
            return;
        };
        if !t.project.speech_eq(&self.p)
            || t.cues.is_empty()
            || !valid_edits(&t.cues, &self.p.captions)
        {
            ui.label(sub(
                "Generate the edited project to refresh sentence timings.",
            ));
            return;
        }
        ui.horizontal(|ui| {
            ui.label(sub("Estimated word timings"));
            for ext in ["json", "srt", "vtt"] {
                if ui.button(ext.to_uppercase()).clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_file_name(format!("{}.words.{ext}", t.name))
                        .save_file()
                {
                    let cues = if self.p.captions.is_empty() {
                        &t.cues
                    } else {
                        &self.p.captions
                    };
                    match words(&t, cues)
                        .and_then(|w| captions(&w, t.pcm.len(), ext))
                        .and_then(|v| atomic(&path, &v))
                    {
                        Ok(()) => self.say("Estimated word timings saved", false),
                        Err(e) => self.say(e.to_string(), true),
                    }
                }
            }
        });
        if self.preview && ui.button("Return to full track").clicked() {
            self.from_time(0);
            self.stop()
        }
        let h = ui.available_height();
        ui.columns(
            2,
            |cols| {
                ScrollArea::vertical()
                    .id_salt("subtitle")
                    .max_height(h)
                    .show(
                        &mut cols[0],
                        |ui| {
                            let mut seek = None;
                            for (i, c) in self.p.captions.iter_mut().enumerate() {
                                let active = !self.preview
                                    && self.pos * 24000. >= c.start as f32
                                    && self.pos * 24000. < c.end as f32;
                                boxy(if active { shade(TINT) } else { shade(CARD) }, 12)
                                    .show(
                                        ui,
                                        |ui| {
                                            ui.set_width(ui.available_width() - 2.);
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .button(format!("{:02}    {}", i + 1, timestamp(c.start)))
                                                    .clicked()
                                                {
                                                    seek = Some(c.start);
                                                }
                                                ui.label(sub(format!("to {}", timestamp(c.end))));
                                            });
                                            ui.add(
                                                TextEdit::multiline(&mut c.text)
                                                    .desired_rows(1)
                                                    .desired_width(f32::INFINITY)
                                                    .frame(false),
                                            );
                                        },
                                    );
                            }
                            if let Some(n) = seek {
                                self.from_time(n)
                            }
                        },
                    );
                ScrollArea::vertical()
                    .id_salt("delivery")
                    .max_height(h)
                    .show(
                        &mut cols[1],
                        |ui| {
                            boxy(shade(CARD), 14)
                                .show(
                                    ui,
                                    |ui| {
                                        ui.label(title("Export package", 18.));
                                        ui.label(
                                            sub(
                                                "Track, numbered clips, SRT, WebVTT and timing JSON. Caption text is editable. Times follow the audio.",
                                            ),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.label("Blocks");
                                            let n = t.project.blocks.len();
                                            ui.add(DragValue::new(&mut self.w.first).range(1..=n));
                                            ui.label("to");
                                            ui.add(
                                                DragValue::new(&mut self.w.last).range(self.w.first..=n),
                                            );
                                            if ui.button("Selected").clicked() {
                                                self.w.first = self.selected + 1;
                                                self.w.last = self.w.first;
                                            }
                                        });
                                        self.folder(ui);
                                        ui.horizontal(|ui| {
                                            for f in ["wav", "flac", "mp3"] {
                                                ui.selectable_value(
                                                    &mut self.w.lib.audio_format,
                                                    f.into(),
                                                    f.to_uppercase(),
                                                );
                                            }
                                        });
                                        ui.label(sub("Filename   ·   {title} and {number}"));
                                        if ui
                                            .text_edit_singleline(&mut self.w.lib.template)
                                            .changed()
                                        {
                                            let _ = self.w.lib.save();
                                        }
                                        let plan = Bundle {
                                            dir: self.w.folder.clone(),
                                            first: self.w.first - 1,
                                            last: self.w.last - 1,
                                            cues: self.p.captions.clone(),
                                            format: self.w.lib.audio_format.clone(),
                                            template: self.w.lib.template.clone(),
                                        };
                                        match plan.paths(&t) {
                                            Err(e) => {
                                                ui.label(sub(e.to_string()));
                                            }
                                            Ok(paths) => {
                                                let collision = paths.iter().any(|p| p.exists());
                                                let valid = validate_cues(&plan.cues, t.pcm.len());
                                                if collision {
                                                    ui.colored_label(
                                                        shade(LILAC),
                                                        "Some names already exist. Choose a new name.",
                                                    );
                                                }
                                                if let Err(e) = &valid {
                                                    ui.colored_label(shade(LILAC), e.to_string());
                                                }
                                                if btn(
                                                        ui,
                                                        &format!("Export {} files", paths.len()),
                                                        ui.available_width(),
                                                        true,
                                                        valid.is_ok() && plan.dir.is_dir() && !collision
                                                            && !self.busy,
                                                    )
                                                    .clicked()
                                                {
                                                    let mut render = t.clone();
                                                    if render.project.quality != self.p.quality {
                                                        Arc::make_mut(&mut render).project.quality = self.p.quality;
                                                    }
                                                    self.submit(Task::Bundle(render, plan), None)
                                                }
                                                for path in paths {
                                                    ui.label(sub(path.file_name().unwrap().to_string_lossy()));
                                                }
                                            }
                                        }
                                    },
                                );
                        },
                    );
            },
        );
    }
    fn storage(&mut self, ui: &mut Ui) {
        if self
            .w
            .usage_at
            .is_none_or(|t| t.elapsed() > Duration::from_secs(3))
        {
            self.w.usage = ["Cache", "History", "Takes"].map(usage);
            self.w.usage_at = Some(Instant::now());
        }
        boxy(shade(CARD), 14)
            .show(
                ui,
                |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(title("Local storage", 18.));
                    ui.label(
                        sub(
                            format!(
                                "Cache {:.1} MB    ·    History {:.1} MB    ·    Preserved takes {:.1} MB",
                                self.w.usage[0] as f64 / 1e6, self.w.usage[1] as f64 / 1e6,
                                self.w.usage[2] as f64 / 1e6
                            ),
                        ),
                    );
                    ui.label(
                        sub(
                            "Limits apply after a full render. Approved takes and active project history are protected.",
                        ),
                    );
                    ui.horizontal(|ui| {
                        let l = &mut self.w.lib;
                        ui.label("Cache");
                        ui.add(
                            DragValue::new(&mut l.cache_mb)
                                .range(0..=65536)
                                .suffix(" MB"),
                        );
                        ui.label("Keep latest");
                        ui.add(DragValue::new(&mut l.history_limit).range(0..=10000))
                            .on_hover_text("0 keeps all history");
                        ui.label("Audio buffer");
                        ui.add(
                            DragValue::new(&mut l.memory_mb)
                                .range(16..=2048)
                                .suffix(" MB"),
                        );
                        if ui
                            .add_enabled(!self.busy, Button::new("Apply limits"))
                            .clicked()
                            && confirm(
                                "Save limits and remove expired cache and history entries?",
                            )
                        {
                            let result = l.save().and_then(|_| trim_storage(l, &self.p));
                            self.w.usage_at = None;
                            match result {
                                Ok(_) => self.say("Storage limits applied", false),
                                Err(e) => self.say(e.to_string(), true),
                            }
                        }
                    });
                    ui.label(
                        sub(
                            "Keep latest = 0 preserves all history. Audio buffer limits decoded track size, excluding model and encoder memory.",
                        ),
                    );
                },
            );
    }
    fn batch_page(&mut self, ui: &mut Ui) {
        self.batch_tools(ui);
        self.folder(ui);
        let control = self.w.control.clone();
        let mut q = control.queue.lock().unwrap();
        let mut run = false;
        let mut resume = false;
        let mut changed = false;
        ui.horizontal(|ui| {
            let mut files = vec![];
            if btn(ui, "Files", 62., false, !self.busy).clicked() {
                files = file_dialog().pick_files().unwrap_or_default();
            }
            if btn(ui, "Folder", 70., false, !self.busy).clicked()
                && let Some(dir) = rfd::FileDialog::new().pick_folder()
            {
                match archive::folder(&dir) {
                    Ok(v) => files = v,
                    Err(e) => self.say(e.to_string(), true),
                }
            }
            if !files.is_empty() {
                for f in files {
                    if self.d.voice_set.is_empty() {
                        q.add(f)
                    } else {
                        for voice in &self.d.voice_set {
                            q.add(f.clone());
                            q.rows.last_mut().unwrap().voice = voice.clone();
                        }
                    }
                }
                changed = true;
            }
            if btn(ui, "Clear", 62., false, !self.busy).clicked() {
                q.rows.clear();
                q.base = None;
                changed = true;
            }
            ui.add_enabled_ui(!self.busy, |ui| {
                for f in ["wav", "flac", "mp3"] {
                    ui.selectable_value(&mut self.w.lib.audio_format, f.into(), f.to_uppercase());
                }
                ui.label(sub("Names"));
                if ui
                    .add(TextEdit::singleline(&mut self.w.lib.batch_template).desired_width(165.))
                    .on_hover_text("{number} and {title}")
                    .changed()
                {
                    let _ = self.w.lib.save();
                    changed = true;
                }
            });
        });
        ui.horizontal(|ui| {
            let names = Queue {
                ext: self.w.lib.audio_format.clone(),
                template: self.w.lib.batch_template.clone(),
                ..Default::default()
            }
            .validate_names(&q.rows);
            let ok = !self.busy && self.ready && !q.rows.is_empty();
            if btn(
                ui,
                "Start batch",
                125.,
                true,
                ok && names.is_ok() && self.w.folder.is_dir(),
            )
            .clicked()
            {
                run = true;
                q.reset()
            }
            if btn(ui, "Resume", 95., false, ok && q.base.is_some()).clicked() {
                run = true;
                resume = true;
            }
            if btn(
                ui,
                "Retry failed",
                110.,
                false,
                ok && q.rows.iter().any(|r| r.state.starts_with("Failed")),
            )
            .clicked()
            {
                q.retry();
                run = true;
                resume = true;
            }
            if let Err(e) = names {
                ui.colored_label(Color32::LIGHT_RED, e.to_string());
            } else {
                ui.label(sub(q.summary()));
            }
        });
        if !self.busy {
            if q.base.is_some() {
                ui.label(sub(format!(
                    "Resume uses saved settings and folder  ·  {}",
                    q.dir.display()
                )));
            }
            ui.label(
                sub(
                    "Start uses the selected block’s voice and pace. Existing pairs are skipped. Output names below preview a new start.",
                ),
            );
        }
        if q.rows.is_empty() {
            ui.label(sub(
                "Add TXT, Markdown, DOCX, PDF or EPUB files. Each produces audio and SRT.",
            ));
        }
        let mut movement = None;
        let mut remove = None;
        ScrollArea::vertical().show(ui, |ui| {
            for (i, row) in q.rows.iter().enumerate() {
                let path = if self.busy {
                    q.outputs(row)
                } else {
                    let plan = Queue {
                        dir: self.w.folder.clone(),
                        ext: self.w.lib.audio_format.clone(),
                        template: self.w.lib.batch_template.clone(),
                        ..Queue::default()
                    };
                    plan.outputs(row)
                };
                boxy(shade(CARD), 9).show(ui, |ui| {
                    ui.set_width(ui.available_width() - 3.);
                    ui.horizontal(|ui| {
                        ui.label(title(format!("{:03}", row.number), 14.));
                        let name = match path {
                            Ok((a, s)) => {
                                format!(
                                    "{}{}",
                                    a.file_name().unwrap().to_string_lossy(),
                                    if a.exists() || s.exists() {
                                        "   ·   Exists"
                                    } else {
                                        ""
                                    }
                                )
                            }
                            Err(e) => e.to_string(),
                        };
                        ui.add_sized(
                            [ui.available_width() * 0.43, 32.],
                            Label::new(sub(name)).truncate(),
                        )
                        .on_hover_text(row.path.display().to_string());
                        ui.add_sized(
                            [ui.available_width() - 230., 32.],
                            Label::new(sub(&row.state)).truncate(),
                        )
                        .on_hover_text(&row.state);
                        ui.add_enabled_ui(!self.busy || row.state == "Pending", |ui| {
                            if ui.small_button("Up").clicked() && i > 0 {
                                movement = Some((i, i - 1));
                            }
                            if ui.small_button("Down").clicked() && i + 1 < q.rows.len() {
                                movement = Some((i, i + 1));
                            }
                            if ui.add_enabled(!self.busy, Button::new("Remove")).clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                });
            }
        });
        if let Some((a, b)) = movement
            && (!self.busy || q.rows[b].state == "Pending")
        {
            q.rows.swap(a, b);
            changed = true;
        }
        if let Some(i) = remove {
            q.rows.remove(i);
            changed = true;
        }
        if run && !resume {
            let mut base = self.p.clone();
            base.blocks = vec![self.p.blocks[self.selected].fresh()];
            base.captions.clear();
            q.base = Some(base);
            q.dir = self.w.folder.clone();
            q.ext = self.w.lib.audio_format.clone();
            q.template = self.w.lib.batch_template.clone();
        }
        if changed || run {
            if let Err(e) = q.save() {
                self.say(e.to_string(), true);
                return;
            }
        }
        if run {
            let p = q.base.clone().unwrap();
            let dir = q.dir.clone();
            let format = q.ext.clone();
            drop(q);
            let c = Arc::new(AtomicBool::new(false));
            self.w.start(true);
            self.submit(
                Task::Batch(
                    Render {
                        p,
                        config: self.config,
                        force: false,
                        preview: false,
                        batch: true,
                        cancel: c.clone(),
                        control,
                    },
                    vec![],
                    dir,
                    format,
                ),
                Some(c),
            );
        }
    }
}
