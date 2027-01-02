fn hint(ui: &mut Ui, label: &str, explain: &str) {
    let id = ui.make_persistent_id(("help", label));
    let r = ui
        .add_sized(
            [20., 20.],
            Button::new(title("?", 13.).color(shade(LILAC)))
                .fill(shade(TINT))
                .corner_radius(10.),
        )
        .on_hover_text(format!("{label} · Click for help"));
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, format!("About {label}")));
    if r.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id))
    }
    popup::popup_below_widget(
        ui,
        id,
        &r,
        popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_width(252.);
            ui.label(title(label, 15.));
            ui.label(explain);
        },
    );
}
fn available() -> bool {
    pocket_ready() || kokoro_ready()
}
fn catalog_ok(id: &str) -> bool {
    entries()
        .find(|item| item.2 == id)
        .is_some_and(|(_, size, _, path)| {
            path.metadata()
                .is_ok_and(|m| m.is_file() && m.len() == size)
        })
}
fn has_model(id: usize) -> bool {
    if id == 3 {
        pocket_ready()
    } else {
        catalog_ok(&format!("onnx/{}", FILES[id]))
    }
}
fn has_voice(voice: &str) -> bool {
    catalog_ok(&format!("voices/{voice}.bin"))
}
fn kokoro_ready() -> bool {
    (0..FILES.len()).any(has_model) && voices().iter().any(|v| has_voice(v))
}
fn model_options(ui: &mut Ui, b: &mut Block) {
    for (i, model) in MODELS.iter().enumerate() {
        let ready = has_model(i);
        let label = if ready {
            model.to_string()
        } else {
            format!("{model}   ·   Get in Engine")
        };
        if ui.selectable_value(&mut b.source.model, i, label).changed() {
            if i == 3 {
                b.source.lang.clear();
                b.source.mix.clear();
                b.blend = 0;
            } else if ready
                && !has_voice(&b.voice)
                && let Some(n) = voices().into_iter().find(|v| has_voice(v))
            {
                b.voice = n;
            }
        }
    }
}
fn source_panel(ui: &mut Ui, b: &mut Block, names: &[String]) {
    let w = ui.available_width();
    ui.horizontal(|ui|{
 ComboBox::from_id_salt("model").width(w-32.).selected_text(title(MODELS[b.source.model],14.)).show_ui(ui,|ui|{
 model_options(ui,b);
 });
 hint(ui,"Speech model","FP32 is the standard Kokoro model. FP16 and INT8 use smaller files and may change speech quality or speed. Pocket TTS runs Alba on the CPU. Manage downloads in Engine.");
 });
    if b.source.model == 3 {
        ui.horizontal(|ui| {
            ui.label(title("Alba", 16.));
            ui.label(sub("English   /   CPU"));
        });
        if pocket_ready() {
            ui.label(sub("Changing speed also shifts pitch."));
        } else {
            ui.label(sub("Open Engine to connect the model."));
        }
        return;
    }
    let lang = LANG
        .iter()
        .find(|l| l.0 == b.source.lang)
        .unwrap_or(&LANG[0]);
    ui.horizontal(|ui|{
 ComboBox::from_id_salt("lang").width(w-32.).selected_text(lang.1).show_ui(ui,|ui|{
 for (code,name,prefix)in LANG{
 if ui.selectable_value(&mut b.source.lang,code.into(),name).changed(){
 if let Some(n)=names.iter().find(|s|s.starts_with(prefix)){b.voice=n.clone()}
 b.blend=0;b.source.mix.clear();
 }
 }
 });
 hint(ui,"Pronunciation","Language controls how words become sounds. Changing it selects a matching voice. Languages beyond US English use the optional eSpeak NG helper and are experimental. Use kana for Japanese.");
 });
    if b.source.mix.is_empty() {
        pick_voice(ui, "primary", &mut b.voice, names);
        let mut blend = b.blend > 0;
        ui.horizontal(|ui|{
 ui.checkbox(&mut blend,"Blend");
 if ui.link("Voice mixer").clicked(){
 b.source.mix=vec![(b.voice.clone(),100-b.blend.clamp(1,99) as u16),(b.second.clone(),if b.blend>0{b.blend as u16}else{33})];
 if b.blend==0{b.source.mix[0].1=67}
 }
 hint(ui,"Voice mixing","Blend adds a second voice. The mixer combines up to eight using relative weights. A weight of 60 contributes twice as much as 30. Save and compare mixes in Voices.");
 });
        if blend {
            if b.blend == 0 {
                b.blend = 30
            }
            pick_voice(ui, "secondary", &mut b.second, names);
            ui.spacing_mut().slider_width = w - 64.;
            ui.add(Slider::new(&mut b.blend, 1..=100).suffix("%"));
        } else {
            b.blend = 0
        }
    } else {
        ui.horizontal(|ui|{
 ui.label(title("Voice mixer",15.));
 if ui.link("Reset").clicked(){b.source.mix.clear();b.blend=0}
 hint(ui,"Mix weights","Drag each number or click to type a weight from 1 to 100. Runner divides each weight by the sum.");
 });
        if b.source.mix.is_empty() {
            return;
        }
        let mut remove = None;
        let count = b.source.mix.len();
        for (i, (id, value)) in b.source.mix.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ComboBox::from_id_salt(("mix", i))
                    .width((w - 88.).max(96.))
                    .selected_text(pretty(id).split_whitespace().next().unwrap())
                    .show_ui(ui, |ui| {
                        for name in names {
                            ui.selectable_value(id, name.clone(), pretty(name));
                        }
                    });
                ui.add(DragValue::new(value).range(1..=100));
                if ui.add_enabled(count > 2, Button::new("−")).clicked() {
                    remove = Some(i)
                }
            });
        }
        if let Some(i) = remove {
            b.source.mix.remove(i);
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(count < 8, Button::new("+ Voice")).clicked()
                && let Some(n) = names
                    .iter()
                    .find(|n| !b.source.mix.iter().any(|(v, _)| v == *n))
            {
                b.source.mix.push((n.clone(), 30))
            }
            if ui.button("Randomize").clicked() {
                let mut seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64;
                let mut next = || {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    (seed >> 32) as usize
                };
                let mut pool: Vec<_> = names
                    .iter()
                    .filter(|n| assets().join(format!("voices/{n}.bin")).is_file())
                    .cloned()
                    .collect();
                for (n, k) in &mut b.source.mix {
                    if !pool.is_empty() {
                        *n = pool.swap_remove(next() % pool.len())
                    }
                    *k = (next() % 90 + 10) as u16
                }
            }
        });
    }
}
impl Runner {
    fn catalog_row(&mut self, ui: &mut Ui, asset: (&str, u64, &str, PathBuf)) {
        let (_, size, id, path) = asset;
        let valid = path.metadata().is_ok_and(|m| m.len() == size);
        let name = id
            .strip_prefix("voices/")
            .map(|n| pretty(n.trim_end_matches(".bin")))
            .unwrap_or_else(|| {
                MODELS[FILES.iter().position(|s| id.ends_with(s)).unwrap()].to_string()
            });
        ui.horizontal(|ui| {
            ui.add_sized(
                [180., 26.],
                Label::new(title(name, 15.)).halign(Align::Min).truncate(),
            )
            .on_hover_text(id);
            ui.add_sized(
                [83., 26.],
                Label::new(sub(format!("{:.1} MB", size as f32 / 1e6))),
            );
            ui.label(if valid {
                RichText::new("Installed").color(shade(GREEN))
            } else if path.exists() {
                sub("Incomplete")
            } else {
                sub("Available")
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let remove = ui
                    .add_enabled(valid && !self.busy, Button::new("Remove"))
                    .clicked();
                let get = ui
                    .add_enabled(
                        !self.busy,
                        Button::new(if valid {
                            "Verify"
                        } else if path.exists() {
                            "Repair"
                        } else {
                            "Download"
                        }),
                    )
                    .clicked();
                if get
                    || remove
                        && confirm(&format!(
                            "Remove {}? Projects that use it will need a new download.",
                            path.display()
                        ))
                {
                    let cancel: Arc<AtomicBool> = Arc::default();
                    self.submit(
                        Task::Manage(id.into(), remove, cancel.clone()),
                        Some(cancel),
                    );
                }
            });
        });
    }
    fn manager(&mut self, ui: &mut Ui) {
        let items = entries().collect::<Vec<_>>();
        let size = items
            .iter()
            .filter(|a| a.3.metadata().is_ok_and(|m| m.len() == a.1))
            .map(|a| a.1)
            .sum::<u64>();
        let count = items
            .iter()
            .filter(|a| a.2.starts_with("voices/") && a.3.metadata().is_ok_and(|m| m.len() == a.1))
            .count();
        ui.horizontal(|ui| {
            ui.label(title("Kokoro", 18.));hint(ui,"Model precision","FP32 is the original model and supports DirectML on Windows. FP16 and INT8 use fewer bits per weight and less disk space. They run on CPU here. Use Benchmark to compare speed on this computer.");
            ui.label(sub(format!(
                "{count} voices   /   {:.1} MB installed",
                size as f64 / 1e6
            )));
        });
        ui.horizontal_wrapped(|ui| {
            let full = items
                .iter()
                .take(55)
                .all(|a| a.3.metadata().is_ok_and(|m| m.len() == a.1));
            if btn(
                ui,
                if full {
                    "Verify Kokoro"
                } else {
                    "Download Kokoro"
                },
                166.,
                true,
                !self.busy,
            )
            .clicked()
            {
                self.install(Pack::Kokoro)
            }
            ui.label(sub("FP32 and all 54 voices   ·   354 MB"));
            if ui
                .add_enabled(!self.busy, Link::new("Change starting engine"))
                .clicked()
            {
                self.timeline.first = true;
                self.err = false;
            }
        });
        ui.add_space(5.);
        for &i in &[0, 55, 56] {
            self.catalog_row(ui, items[i].clone())
        }
        ui.collapsing("Manage individual voices", |ui| {
            ScrollArea::vertical()
                .max_height(222.)
                .id_salt("catalog")
                .show(ui, |ui| {
                    for row in items.iter().filter(|a| a.2.starts_with("voices/")) {
                        self.catalog_row(ui, row.clone())
                    }
                });
        });
        ui.separator();
        ui.horizontal_wrapped(|ui|{
 ui.label(title("Pocket TTS",16.));
 let ready=pocket_ready();
 if ready{ui.colored_label(shade(GREEN),"Alba ready");}
 hint(ui,"Pocket TTS · Q8_0","Downloads the English model, Alba and the audio.cpp CPU helper. Existing compatible models are read in place. Repair checks the model and reinstalls the helper.");
 if btn(ui,if ready{"Repair Pocket TTS"}else{"Download Pocket TTS"},193.,!ready,!self.busy).clicked(){self.install(Pack::Pocket)}
 if !ready{ui.label(sub(if pocket_files(&pocket_dir()){POCKET_HELPER_SIZE}else{POCKET_SIZE}));}
 if ui.add_enabled(!self.busy,Button::new("Locate model")).clicked()&&let Some(folder)=rfd::FileDialog::new().pick_folder(){
 if !pocket_files(&folder){self.say("Select the English Q8_0 folder containing Alba.",true)}
 else if let Err(e)=store("Pocket.json",&folder){self.say(e.to_string(),true)}else{self.ready=available();self.say("Pocket TTS folder saved",false)}
 }
 });
        if pocket_files(&pocket_dir()) {
            ui.add(Label::new(sub(pocket_dir().display().to_string())).truncate())
                .on_hover_text(pocket_dir().display().to_string());
        }
        ui.separator();
        ui.horizontal_wrapped(|ui|{
        ui.label(title("Languages",16.));
        let ready=helper_ready("ipa");
        if ready{ui.colored_label(shade(GREEN),"eSpeak NG ready");}
        hint(ui,"Language helper","Converts text into speech sounds for other Kokoro languages. English works without it.");
        if ui.add_enabled(!self.busy,Button::new(if ready{"Repair languages"}else{"Download languages · 9 MB"})).clicked(){self.install(Pack::Languages)}
        });
        ui.separator();
        ui.horizontal_wrapped(|ui|{
 ui.label(title("Kokoro files",16.));
 if ui.add_enabled(!self.busy&&std::env::var_os("KOKORO_ASSETS").is_none(),Button::new("Change folder")).clicked()&&let Some(dir)=rfd::FileDialog::new().pick_folder(){
 if let Err(e)=store("AssetRoot.json",&dir){self.say(e.to_string(),true)}else{self.submit(Task::Reset,None)}
 }
 if ui.add_enabled(!self.busy&&data_dir().join("AssetRoot.json").exists(),Button::new("Use default")).clicked(){
 if let Err(e)=fs::remove_file(data_dir().join("AssetRoot.json")){self.say(e.to_string(),true)}else{self.submit(Task::Reset,None)}
 }
 #[cfg(windows)] {
 let marker=binary("Portable.mode");let mut enabled=marker.is_file();
 if ui.checkbox(&mut enabled,"Portable data").changed()&&confirm("Switch data folder on next launch? Current projects and models stay where they are."){
 let result=if enabled{fs::write(marker,b"Runner data lives next to the app.")}else{fs::remove_file(marker)};
 if let Err(e)=result{self.say(e.to_string(),true)}else{self.say("Restart Neupane TTS to switch folders",false)}
 }
 hint(ui,"Portable data","After restart, settings, projects, cache and downloads use Data next to the app. Copy any existing projects and models there separately. Choose a writable folder.");
 }
 });
    }
    fn perf(&mut self, ui: &mut Ui) {
        let id = ui.id().with("monitor");
        let now = Instant::now();
        let label = ui.data_mut(|d| {
            let v = d.get_temp_mut_or_insert_with(id, || (now, monitor()));
            if v.0.elapsed().as_secs() >= 1 {
                *v = (now, monitor())
            }
            v.1.clone()
        });
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        ui.horizontal_wrapped(|ui|{
 ui.label(title("Performance",18.));ui.label(sub(label));
 if ui.add_enabled(!self.busy,Button::new("Benchmark")).clicked(){
 let mut j=new_job();j.config=self.config;j.p.blocks[0]=self.p.blocks[self.selected].fresh();let c=j.cancel.clone();
 self.submit(Task::Benchmark(j),Some(c))
 }
 hint(ui,"Real-time factor","Tests a fixed English phrase twice with the selected model and voice. RTF is processing time divided by audio duration. Below 1 means faster than playback. CPU and memory cover the whole system.");
 });
        let status = BACKEND.lock().unwrap().clone();
        if !status.is_empty() {
            ui.label(sub(format!("Last synthesis   /   {status}")));
        }
        let bench = BENCH.lock().unwrap().clone();
        if !bench.is_empty() {
            ui.label(sub(bench));
        }
    }
}
fn choose_available(b: &mut Block) {
    if b.source.model == 3 && pocket_ready() {
        return;
    }
    let Some(id) = (0..FILES.len()).find(|i| has_model(*i)) else {
        if pocket_ready() {
            b.source.model = 3;
        }
        return;
    };
    if b.source.model >= 3 || !has_model(b.source.model) {
        b.source.model = id
    }
    if !has_voice(&b.voice) {
        if let Some(v) = voices().into_iter().find(|v| has_voice(v)) {
            b.voice = v
        } else if pocket_ready() {
            b.source.model = 3;
        }
    }
}
