#![windows_subsystem = "windows"]

use std::env;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, utype: u32) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = std::ffi::OsStr::new(s).encode_wide().collect();
    v.push(0);
    v
}

fn msg(text: &str, title: &str) {
    unsafe {
        MessageBoxW(0, wide(text).as_ptr(), wide(title).as_ptr(), 0x40);
    }
}

fn find_webview(dir: &Path, depth: usize) -> Option<PathBuf> {
    if depth > 5 {
        return None;
    }
    let rd = fs::read_dir(dir).ok()?;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_webview(&p, depth + 1) {
                return Some(f);
            }
        } else if e
            .file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case("msedgewebview2.exe")
        {
            return Some(p);
        }
    }
    None
}

fn find_uxs(dir: &Path, depth: usize) -> Option<PathBuf> {
    if depth > 3 {
        return None;
    }
    let rd = fs::read_dir(dir).ok()?;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_uxs(&p, depth + 1) {
                return Some(f);
            }
        } else if e.file_name().to_string_lossy().eq_ignore_ascii_case("uxs.exe") {
            return Some(p);
        }
    }
    None
}

fn main() {
    let exe = env::current_exe().unwrap_or_default();
    let dir = exe
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();

    let wv = match find_webview(&dir, 0) {
        Some(p) => p,
        None => {
            msg(
                "同目录下没有找到 WebView2 运行时。\n\n请把 WebView2运行时-ARM64.zip 解压到本启动器所在的同一个文件夹，\n保持 EdgeWebView 文件夹完整。",
                "uXueScript 启动器",
            );
            return;
        }
    };

    let rt_dir = wv.parent().unwrap_or(Path::new(".")).to_path_buf();
    env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &rt_dir);

    let uxs = match find_uxs(&dir, 0) {
        Some(p) => p,
        None => {
            msg(
                "同目录下没有找到 uxs.exe。\n\n请把 uxs.exe 放在本启动器旁边。",
                "uXueScript 启动器",
            );
            return;
        }
    };

    if let Err(e) = Command::new(&uxs).current_dir(&dir).spawn() {
        msg(
            &format!("启动 uxs.exe 失败：{}\n\n运行时目录：{}", e, rt_dir.display()),
            "uXueScript 启动器",
        );
    }
}
