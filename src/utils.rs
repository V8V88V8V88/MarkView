use gtk4::gio;
use gtk4::gio::prelude::*;
use std::path::{Path, PathBuf};

pub fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("data")];
    if let Some(exe_dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) {
        dirs.push(exe_dir.join("data"));
        if let Some(prefix) = exe_dir.parent() {
            dirs.push(prefix.join("Resources").join("data"));
            dirs.push(prefix.join("share").join("markview"));
        }
    }
    dirs.retain(|d| d.is_dir());
    dirs
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn base_uri_for_preview(current_file: Option<&gio::File>) -> String {
    if let Some(parent) = current_file.and_then(|f| f.parent()) {
        let mut uri = parent.uri().to_string();
        if !uri.ends_with('/') {
            uri.push('/');
        }
        return uri;
    }
    std::env::current_dir()
        .ok()
        .and_then(|path| path.canonicalize().ok())
        .map(|path| gio::File::for_path(path).uri().to_string() + "/")
        .unwrap_or_else(|| "file:///".into())
}

pub fn display_name(file: &gio::File) -> String {
    file.basename()
        .map(|b| b.to_string_lossy().into_owned())
        .unwrap_or_else(|| file.parse_name().to_string())
}

pub fn display_folder(file: &gio::File) -> String {
    let Some(parent) = file.parent() else {
        return String::new();
    };
    match parent.path() {
        Some(path) => {
            let home = gtk4::glib::home_dir();
            match path.strip_prefix(&home) {
                Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
                Ok(rest) => format!("~/{}", rest.display()),
                Err(_) => path.display().to_string(),
            }
        }
        None => parent.parse_name().to_string(),
    }
}

pub fn is_markdown_uri(uri: &str) -> bool {
    let path = uri.split(['#', '?']).next().unwrap_or(uri).to_ascii_lowercase();
    path.ends_with(".md") || path.ends_with(".markdown")
}

const SKIPPED_DIRS: &[&str] = &["node_modules", "target", "build", "dist", "out", "vendor", "__pycache__"];
const MAX_SCAN_DEPTH: usize = 10;
const MAX_SCAN_FILES: usize = 5000;

pub fn scan_markdown(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                if depth < MAX_SCAN_DEPTH && !name.starts_with('.') && !SKIPPED_DIRS.contains(&name.as_ref()) {
                    stack.push((entry.path(), depth + 1));
                }
            } else if is_markdown_uri(&name)
                && let Ok(rel) = entry.path().strip_prefix(root)
            {
                found.push(rel.to_path_buf());
                if found.len() >= MAX_SCAN_FILES {
                    stack.clear();
                    break;
                }
            }
        }
    }
    let key = |p: &PathBuf| {
        let parent = p.parent().map(|d| d.to_string_lossy().to_lowercase()).unwrap_or_default();
        let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        (parent, name)
    };
    found.sort_by_key(key);
    found
}
