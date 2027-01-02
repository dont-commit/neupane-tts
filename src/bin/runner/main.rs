#![cfg_attr(windows, windows_subsystem = "windows")]
use eframe::egui::*;
use kokoro_en::KokoroTts;
use rodio::{OutputStream, Sink, buffer::SamplesBuffer};
use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::*,
    },
    time::{Duration, Instant},
};

const BG: Color32 = Color32::from_rgb(16, 21, 27);
const CARD: Color32 = Color32::from_rgb(27, 35, 45);
const EDGE: Color32 = Color32::from_rgb(53, 67, 79);
const SUB: Color32 = Color32::from_rgb(168, 187, 203);
const INK: Color32 = Color32::from_rgb(242, 246, 252);
const LILAC: Color32 = Color32::from_rgb(89, 218, 250);
const DARK: Color32 = Color32::from_rgb(8, 38, 54);
const TINT: Color32 = Color32::from_rgb(18, 59, 74);
use std::path::Path;
mod studio;
use studio::*;
mod archive;
mod headless;
mod production;
mod script;
use production::*;
use script::Rules;
mod audio;
mod check;
mod data;
mod engine;
mod packs;
use packs::*;
mod ui;
mod workflow;
use audio::*;
use data::*;
use engine::*;
use workflow::*;
type Res<T> = Result<T, Box<dyn std::error::Error>>;
fn binary(s: &str) -> PathBuf {
    std::env::current_exe().unwrap().parent().unwrap().join(s)
}
#[cfg(windows)]
const ORT_LIBRARY: &str = "onnxruntime.dll";
#[cfg(target_os = "macos")]
const ORT_LIBRARY: &str = "../Frameworks/libonnxruntime.dylib";
#[cfg(windows)]
const OPEN_FOLDER: &str = "explorer.exe";
#[cfg(target_os = "macos")]
const OPEN_FOLDER: &str = "/usr/bin/open";

fn command(path: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let cmd = std::process::Command::new(path);
    #[cfg(windows)]
    let cmd = {
        use std::os::windows::process::CommandExt;
        let mut cmd = cmd;
        cmd.creation_flags(0x08000000);
        cmd
    };
    cmd
}

fn data_dir() -> PathBuf {
    std::env::var_os("KOKORO_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if portable() {
                return binary("Data");
            }
            #[cfg(target_os = "macos")]
            let root = PathBuf::from(std::env::var_os("HOME").expect("Missing home directory"))
                .join("Library/Application Support");
            #[cfg(windows)]
            let root = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
            let legacy = root.join("KokoroRunner");
            if legacy.is_dir() && !root.join("NeupaneTTS").exists() {
                legacy
            } else {
                root.join("NeupaneTTS")
            }
        })
}
fn main() {
    let root = data_dir();
    let _ = fs::create_dir_all(&root);
    std::panic::set_hook(Box::new(|err| {
        let _ = fs::write(data_dir().join("panic.log"), err.to_string());
    }));
    let cpu = binary(ORT_LIBRARY);
    // Configure the process before any worker starts. English uses built-in
    // pronunciation even if an unrelated eSpeak binary is on PATH.
    unsafe {
        std::env::set_var("ORT_DYLIB_PATH", cpu);
        std::env::set_var("KOKORO_ESPEAK_NG", "0");
    }
    if std::env::args().nth(1).as_deref() == Some("--check") {
        let mode = std::env::args().nth(2).unwrap_or("cpu".into());
        if !matches!(
            mode.as_str(),
            "install"
                | "cpu"
                | "gpu"
                | "documents"
                | "voices"
                | "editor"
                | "creator"
                | "long"
                | "production"
                | "extension"
                | "downloads"
                | "manager"
        ) || std::env::var_os("KOKORO_DATA").is_none()
        {
            std::process::exit(2)
        }
        let _ = fs::remove_file(root.join(format!("{mode}.err")));
        if let Err(e) = check::check(&mode) {
            let _ = fs::write(root.join(format!("{mode}.err")), e.to_string());
            std::process::exit(1)
        }
        return;
    }
    if let Some(cmd) = std::env::args().nth(1)
        && matches!(
            cmd.as_str(),
            "render" | "batch" | "serve" | "benchmark" | "--help"
        )
    {
        if let Err(e) = headless::run(&cmd) {
            eprintln!("{e}");
            let _ = fs::write(root.join("cli-error.log"), e.to_string());
            std::process::exit(1)
        }
        return;
    }
    if let Err(e) = ui::run() {
        rfd::MessageDialog::new()
            .set_title("Neupane TTS")
            .set_description(e.to_string())
            .show();
    }
}
