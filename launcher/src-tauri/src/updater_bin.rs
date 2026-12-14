//! Replaces an install after the launcher has exited.
//!
//! Usage: guinness-updater.exe <pid> <zip> <install-dir> <launcher-exe>
//! The zip is extracted to a staging folder first. User data is never replaced.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const KEEP: &[&str] = &[
    "data",
    "cache",
    "logs",
    "saves",
    "webview",
    "launcher-config.json",
    "guinness-update.zip",
    "guinness-updater.exe",
];

fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(pid) = args.next().and_then(|s| s.to_string_lossy().parse::<u32>().ok()) else {
        eprintln!("usage: guinness-updater <pid> <zip> <install-dir> <launcher-exe>");
        std::process::exit(2);
    };
    let Some(zip) = args.next() else { std::process::exit(2) };
    let Some(dest) = args.next() else { std::process::exit(2) };
    let Some(launcher) = args.next() else { std::process::exit(2) };
    let dest = PathBuf::from(dest);
    let zip = PathBuf::from(zip);
    let launcher = PathBuf::from(launcher);
    wait_for_exit(pid);
    let staging = dest.join("update-staging");
    if let Err(error) = install(&zip, &dest, &staging) {
        eprintln!("update failed, the installed copy is unchanged: {error}");
        let _ = fs::remove_dir_all(&staging);
        std::process::exit(1);
    }
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::remove_file(&zip);
    let _ = Command::new(&launcher).current_dir(&dest).spawn();
}

fn install(zip: &Path, dest: &Path, staging: &Path) -> io::Result<()> {
    if staging.exists() {
        fs::remove_dir_all(staging)?;
    }
    fs::create_dir_all(staging)?;
    let file = fs::File::open(zip)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| io::Error::other(e))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| io::Error::other(e))?;
        let name = entry.enclosed_name().ok_or_else(|| io::Error::other("bad zip path"))?;
        if kept(&name) {
            continue;
        }
        let out = staging.join(name);
        if entry.is_dir() {
            fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::File::create(&out)?;
        io::copy(&mut entry, &mut file)?;
    }
    swap(staging, dest)
}

fn kept(path: &Path) -> bool {
    let first = path.components().next().and_then(|c| c.as_os_str().to_str()).unwrap_or("");
    KEEP.iter().any(|name| first.eq_ignore_ascii_case(name))
}

fn swap(staging: &Path, dest: &Path) -> io::Result<()> {
    for entry in walk(staging)? {
        let rel = entry.strip_prefix(staging).unwrap_or(&entry);
        if kept(rel) {
            continue;
        }
        let target = dest.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let staged_new = target.with_extension(format!(
            "{}.new",
            target.extension().and_then(|e| e.to_str()).unwrap_or("bin")
        ));
        fs::copy(&entry, &staged_new)?;
        if target.exists() {
            let backup = target.with_extension(format!(
                "{}.bak",
                target.extension().and_then(|e| e.to_str()).unwrap_or("bin")
            ));
            let _ = fs::remove_file(&backup);
            fs::rename(&target, &backup)?;
            if let Err(error) = fs::rename(&staged_new, &target) {
                let _ = fs::rename(&backup, &target);
                return Err(error);
            }
            let _ = fs::remove_file(&backup);
        } else if let Err(error) = fs::rename(&staged_new, &target) {
            let _ = fs::remove_file(&staged_new);
            return Err(error);
        }
    }
    Ok(())
}

fn walk(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                out.push(path);
            }
        }
    }
    Ok(out)
}

fn wait_for_exit(pid: u32) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut core::ffi::c_void;
        fn WaitForSingleObject(handle: *mut core::ffi::c_void, millis: u32) -> u32;
        fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    unsafe {
        let handle = OpenProcess(SYNCHRONIZE, 0, pid);
        if !handle.is_null() {
            WaitForSingleObject(handle, 60_000);
            CloseHandle(handle);
        }
    }
    std::thread::sleep(Duration::from_millis(400));
}
