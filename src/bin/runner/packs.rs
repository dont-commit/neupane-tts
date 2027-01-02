//! Verified, user-initiated desktop speech downloads.
use super::*;
use sha2::{Digest, Sha256};
use std::io::Read;

pub const POCKET_HELPER_SIZE: &str = if cfg!(windows) { "43 MB" } else { "48 MB" };
pub const POCKET_SIZE: &str = if cfg!(windows) { "177 MB" } else { "182 MB" };
pub const POCKET_CLI: &str = if cfg!(windows) {
    "audiocpp_cli.exe"
} else {
    "audiocpp_cli"
};
const IPA_LIB: &str = if cfg!(windows) {
    "espeak-ng.dll"
} else {
    "libespeak-ng.dylib"
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pack {
    Kokoro,
    Pocket,
    Languages,
}

const POCKET: &str = "https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/0dc9c9307387635eb7731ae879671026c6994824/PocketTTS-GGUF/english";
const FILES_POCKET: [(&str, u64, &str); 2] = [
    (
        "pocket-tts-english-q8_0.gguf",
        127867968,
        "3f71cf6a51f93c2f2e554e98970a3f49fb9a98d0c64bed5a815e65be3d2ff588",
    ),
    (
        "embeddings/alba.safetensors",
        6194424,
        "69c32db63ca56843d994f81f343f62e0bf2d73f7e4c9bc73e44bb1110b1d8845",
    ),
];
fn check_cancel(c: &AtomicBool) -> Res<()> {
    if c.load(Ordering::Relaxed) {
        Err("Cancelled".into())
    } else {
        Ok(())
    }
}
pub fn matches_file(path: &Path, n: u64, hash: &str, c: &AtomicBool) -> Res<bool> {
    check_cancel(c)?;
    if !path.metadata().is_ok_and(|m| m.is_file() && m.len() == n) {
        return Ok(false);
    }
    let mut file = fs::File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = vec![0; 256 * 1024];
    loop {
        check_cancel(c)?;
        let len = file.read(&mut buf)?;
        if len == 0 {
            break;
        }
        sha.update(&buf[..len]);
    }
    Ok(format!("{:x}", sha.finalize()) == hash)
}
pub fn fetch(
    path: &Path,
    url: &str,
    n: u64,
    hash: &str,
    name: &str,
    c: &AtomicBool,
    report: &impl Fn(String),
) -> Res<()> {
    report(format!("Verifying {name}"));
    if matches_file(path, n, hash, c)? {
        return Ok(());
    }
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.{}.part", std::process::id(), uid()));
    let result = (|| -> Res<()> {
        report(format!("Downloading {name}"));
        check_cancel(c)?;
        #[cfg(windows)]
        let curl =
            PathBuf::from(std::env::var_os("SystemRoot").ok_or("Windows folder unavailable")?)
                .join("System32/curl.exe");
        #[cfg(target_os = "macos")]
        let curl = "/usr/bin/curl";
        let mut child = command(curl)
            .args([
                "-q",
                "-fsSL",
                "--proto",
                "=https",
                "--retry",
                "2",
                "--connect-timeout",
                "20",
                "--speed-limit",
                "512",
                "--speed-time",
                "45",
                "--max-filesize",
                &n.to_string(),
                "-o",
            ])
            .arg(&tmp)
            .arg(url)
            .spawn()
            .map_err(|e| format!("Cannot start curl. {e}"))?;
        loop {
            if c.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Cancelled".into());
            }
            if let Some(s) = child.try_wait()? {
                if !s.success() {
                    return Err(format!("Download failed for {name} (curl {}). Check network and disk space, then retry.",s.code().unwrap_or(-1)).into());
                }
                break;
            }
            let size = tmp.metadata().map_or(0, |m| m.len());
            report(format!("Downloading {name}   ·   {}%", size * 100 / n));
            std::thread::sleep(Duration::from_millis(150));
        }
        report(format!("Checking {name}"));
        if !matches_file(&tmp, n, hash, c)? {
            return Err(format!("Checksum mismatch for {name}. Retry the download.").into());
        }
        check_cancel(c)?;
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
pub fn pocket_files(dir: &Path) -> bool {
    FILES_POCKET.iter().all(|(file, n, _)| {
        dir.join(file)
            .metadata()
            .is_ok_and(|m| m.len() == *n && m.is_file())
    })
}
fn helper_ok(dir: &Path, id: &str) -> bool {
    let required: &[&str] = if id == "ipa" {
        &[IPA_LIB, "espeak-ng-data/phontab"]
    } else if cfg!(target_os = "macos") {
        &[POCKET_CLI]
    } else {
        &[
            "audiocpp_cli.exe",
            "ggml-base.dll",
            "ggml.dll",
            "ggml-cpu-x64.dll",
        ]
    };
    required.iter().all(|f| {
        dir.join(f)
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() > 0)
    })
}
pub fn runtime(id: &str) -> PathBuf {
    let own = data_dir().join("Engines").join(id);
    if helper_ok(&own, id) {
        own
    } else {
        binary("engines").join(id)
    }
}
pub fn helper_ready(id: &str) -> bool {
    helper_ok(&runtime(id), id)
}
fn helper(id: &str, c: &AtomicBool, report: &impl Fn(String)) -> Res<()> {
    #[cfg(target_os = "macos")]
    let (url, n, sha, label) = if id == "ipa" {
        (
            "https://files.pythonhosted.org/packages/a8/26/258c0cd43b9bc1043301c5f61767d6a6c3b679df82790c9cb43a3277b865/espeakng_loader-0.2.4-py3-none-macosx_11_0_arm64.whl",
            9892565,
            "d27cdca31112226e7299d8562e889d3e38a1e48055c9ee381b45d669072ee59f",
            "eSpeak NG",
        )
    } else {
        (
            "https://github.com/0xShug0/audio.cpp/releases/download/v0.9.10-preview/audio-v0.9.10-preview-bin-macos-arm64-metal.tar.gz",
            47503546,
            "090b762746f191343b185a98378f4c2c69d916f28d4a0cf5c943a90a6414fc9d",
            "Pocket CPU helper",
        )
    };
    #[cfg(windows)]
    let (url, n, sha, label) = if id == "ipa" {
        (
            "https://files.pythonhosted.org/packages/9d/ed/a3d872fbad4f3a3f3db0e8c31768ab14e77cd77306de16b8b20b1e1df7ea/espeakng_loader-0.2.4-py3-none-win_amd64.whl",
            9437292,
            "41f1e08ac9deda2efd1ea9de0b81dab9f5ae3c4b24284f76533d0a7b1dd7abd7",
            "eSpeak NG",
        )
    } else {
        (
            "https://github.com/0xShug0/audio.cpp/releases/download/v0.9.10-preview/audio-v0.9.10-preview-bin-windows-x64-cpu-portable.zip",
            43041333,
            "31a4b8efeeaedd77214d04f3b8e41374ff15028bcae4367d7847befac25b8bf4",
            "Pocket CPU helper",
        )
    };
    let root = data_dir().join("Engines");
    let ext = if url.ends_with(".tar.gz") {
        "tar.gz"
    } else {
        "zip"
    };
    let zip = root.join(format!("{id}.{ext}"));
    fetch(&zip, url, n, sha, label, c, report)?;
    report(format!("Installing {label}"));
    let stage = root.join(format!("{id}-{}.tmp", uid()));
    fs::create_dir(&stage)?;
    let result = (|| -> Res<()> {
        if ext == "tar.gz" {
            let status = command("/usr/bin/tar")
                .arg("-xzf")
                .arg(&zip)
                .arg("-C")
                .arg(&stage)
                .arg("./audiocpp_cli")
                .status()?;
            if !status.success() {
                return Err("Cannot extract the Pocket TTS helper.".into());
            }
        } else {
            let mut archive = zip::ZipArchive::new(fs::File::open(&zip)?)?;
            for i in 0..archive.len() {
                check_cancel(c)?;
                let mut file = archive.by_index(i)?;
                if file.is_dir() {
                    continue;
                }
                let path = file.enclosed_name().ok_or("Invalid helper archive")?;
                let relative = if id == "ipa" {
                    let Ok(p) = path.strip_prefix("espeakng_loader") else {
                        continue;
                    };
                    if !p.starts_with("espeak-ng-data") && p != Path::new(IPA_LIB) {
                        continue;
                    }
                    p
                } else {
                    if path.components().count() != 1
                        || !(path == Path::new("LICENSE")
                            || path == Path::new("audiocpp_cli.exe")
                            || path.extension().is_some_and(|s| s == "dll"))
                    {
                        continue;
                    }
                    path.as_path()
                };
                let output = stage.join(relative);
                fs::create_dir_all(output.parent().unwrap())?;
                std::io::copy(&mut file, &mut fs::File::create(output)?)?;
            }
        }
        check_cancel(c)?;
        if !helper_ok(&stage, id) {
            return Err("Incomplete CPU helper archive".into());
        }
        let dest = root.join(id);
        let old = root.join(format!("{id}-{}.old", uid()));
        let previous = dest.exists();
        if previous {
            fs::rename(&dest, &old)?
        }
        if let Err(e) = fs::rename(&stage, &dest) {
            if previous {
                let _ = fs::rename(&old, &dest);
            }
            return Err(e.into());
        }
        if previous {
            let _ = fs::remove_dir_all(&old);
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}
pub fn setup(pack: Pack, c: &AtomicBool, report: &impl Fn(String)) -> Res<()> {
    match pack {
        Pack::Kokoro => install(c, report),
        Pack::Languages => helper("ipa", c, report),
        Pack::Pocket => {
            let current = pocket_dir();
            let own = data_dir().join("Engines/pocket-tts-english-q8_0");
            let mut reuse = true;
            for (file, n, hash) in FILES_POCKET {
                report(format!("Checking {file}"));
                if !matches_file(&current.join(file), n, hash, c)? {
                    reuse = false;
                    break;
                }
            }
            if !reuse {
                for (file, n, hash) in FILES_POCKET {
                    fetch(
                        &own.join(file),
                        &format!("{POCKET}/{file}"),
                        n,
                        hash,
                        file,
                        c,
                        report,
                    )?;
                }
            }
            helper("pocket", c, report)?;
            if !reuse && data_dir().join("Pocket.json").exists() {
                fs::remove_file(data_dir().join("Pocket.json"))?;
            }
            Ok(())
        }
    }
}
