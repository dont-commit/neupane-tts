// Optional standalone eSpeak NG bridge. Run once per text chunk, receiving UTF-8 over stdin.
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
use std::{
    ffi::{CStr, CString, c_void},
    io::{self, Read},
};
#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn dlopen(path: *const i8, flags: i32) -> *mut c_void;
    fn dlsym(module: *mut c_void, name: *const i8) -> *mut c_void;
}
#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(path: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const i8) -> *mut c_void;
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::var_os("NEUPANE_IPA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or(
            std::env::current_exe()?
                .parent()
                .unwrap()
                .join("engines/ipa"),
        );
    #[cfg(windows)]
    let dll: Vec<u16> = dir
        .join("espeak-ng.dll")
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let root = CString::new(dir.to_str().ok_or("Invalid engine directory")?)?;
    let language = CString::new(std::env::args().nth(1).ok_or("Language required")?)?;
    let mut s = String::new();
    io::stdin().read_to_string(&mut s)?;
    let input = CString::new(s)?;
    unsafe {
        #[cfg(target_os = "macos")]
        let m = dlopen(
            CString::new(
                dir.join("libespeak-ng.dylib")
                    .as_os_str()
                    .as_encoded_bytes(),
            )?
            .as_ptr(),
            2,
        );
        #[cfg(windows)]
        let m = LoadLibraryW(dll.as_ptr());
        if m.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        let symbol = |n: &CStr| {
            #[cfg(target_os = "macos")]
            let p = dlsym(m, n.as_ptr());
            #[cfg(windows)]
            let p = GetProcAddress(m, n.as_ptr());
            assert!(!p.is_null());
            p
        };
        let init: unsafe extern "C" fn(i32, i32, *const i8, i32) -> i32 =
            std::mem::transmute(symbol(c"espeak_Initialize"));
        let set: unsafe extern "C" fn(*const i8) -> i32 =
            std::mem::transmute(symbol(c"espeak_SetVoiceByName"));
        let ipa: unsafe extern "C" fn(*mut *const c_void, i32, i32) -> *const i8 =
            std::mem::transmute(symbol(c"espeak_TextToPhonemes"));
        if init(2, 0, root.as_ptr(), 0x8000) <= 0 || set(language.as_ptr()) != 0 {
            return Err("Language unavailable".into());
        }
        let mut t = input.as_ptr().cast::<c_void>();
        while !t.is_null() {
            let prev = t;
            let out = ipa(&mut t, 1, 2);
            if out.is_null() || t == prev {
                return Err("Phonemization failed".into());
            }
            println!("{}", CStr::from_ptr(out).to_str()?.trim());
        }
    }
    Ok(())
}
