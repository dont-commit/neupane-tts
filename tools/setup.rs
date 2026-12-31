#![windows_subsystem = "windows"]
use std::{env, fs, io, os::windows::process::CommandExt, path::PathBuf, process::Command};
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(h: usize, msg: *const u16, title: *const u16, style: u32) -> i32;
}
fn message(text: &str) {
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    unsafe {
        MessageBoxW(0, w(text).as_ptr(), w("Neupane TTS Setup").as_ptr(), 16);
    }
}
fn install() -> io::Result<()> {
    let local = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap());
    let dir = local.join("Programs").join("Neupane TTS");
    let stage = local.join(format!("KokoroSetup-{}", std::process::id()));
    let zip = stage.join("Runner.zip");
    fs::create_dir(&stage)?;
    fs::write(&zip, include_bytes!(env!("RUNNER_ARCHIVE")))?;
    let setup = PathBuf::from(env::var_os("SystemRoot").unwrap())
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let cmd = r#"
 $ErrorActionPreference='Stop'
 $src=Join-Path $env:RUNNER_STAGE 'files'
 [IO.Directory]::CreateDirectory($src) | Out-Null
 & (Join-Path $env:SystemRoot 'System32\tar.exe') -xf (Join-Path $env:RUNNER_STAGE 'Runner.zip') -C $src
 if($LASTEXITCODE -ne 0){throw 'Failed to unpack the application.'}
 $dir=$env:RUNNER_DEST
 $exe=Join-Path $dir 'NeupaneTTS.exe'
 if(Get-Process NeupaneTTS -ErrorAction SilentlyContinue | Where-Object Path -eq $exe){throw 'Close Neupane TTS before installing.'}
 [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($dir)) | Out-Null
 if([IO.Directory]::Exists($dir)){Copy-Item -Path (Join-Path $src '*') -Destination $dir -Recurse -Force}else{[IO.Directory]::Move($src,$dir)}
 $menu=[Environment]::GetFolderPath('Programs')
 if($env:RUNNER_TEST -eq '1'){$menu=$dir}
 $link=(New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path $menu 'Neupane TTS.lnk'))
 $link.TargetPath=$exe
 $link.WorkingDirectory=$dir
 $link.Save()
 "#;
    let check = env::args().any(|x| x == "--test");
    let output = Command::new(setup)
        .creation_flags(0x08000000)
        .env("RUNNER_STAGE", &stage)
        .env("RUNNER_DEST", &dir)
        .env("RUNNER_TEST", if check { "1" } else { "0" })
        .args(["-NoProfile", "-NonInteractive", "-Command", cmd])
        .output()?;
    let _ = fs::remove_dir_all(stage);
    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }
    if !check {
        Command::new(dir.join("NeupaneTTS.exe")).spawn()?;
    }
    Ok(())
}
fn main() {
    if let Err(e) = install() {
        if !env::args().any(|x| x == "--test") {
            message(&e.to_string())
        } else {
            let _ = fs::write(
                PathBuf::from(env::var_os("LOCALAPPDATA").unwrap()).join("setup.err"),
                e.to_string(),
            );
        }
        std::process::exit(1)
    }
}
