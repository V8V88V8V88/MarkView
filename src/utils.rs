use gtk4::gio;
use gtk4::gio::prelude::*;
use std::collections::VecDeque;
use std::io::Read;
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

pub const MARKDOWN_EXTENSIONS: &[&str] = &["md", "markdown", "mdown", "mkd", "mkdn", "mdwn"];
pub const TEXT_EXTENSIONS: &[&str] = &["txt", "text", "log", "rst", "adoc", "asciidoc", "org"];
const SNIFF_BYTES: u64 = 4096;

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| extensions.iter().any(|known| e.eq_ignore_ascii_case(known)))
}

pub fn is_markdown_path(path: &Path) -> bool {
    has_extension(path, MARKDOWN_EXTENSIONS)
}

pub fn is_markdown_file(file: &gio::File) -> bool {
    file.basename().is_some_and(|name| is_markdown_path(&name))
}

fn looks_like_text(path: &Path) -> bool {
    if !std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return false;
    }
    let Ok(file) = std::fs::File::open(path) else { return false };
    let mut bytes = Vec::new();
    if file.take(SNIFF_BYTES).read_to_end(&mut bytes).is_err() || bytes.contains(&0) {
        return false;
    }
    std::str::from_utf8(&bytes).map_or_else(|e| e.error_len().is_none(), |_| true)
}

fn is_code_path(path: &Path) -> bool {
    let env = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with(".env."));
    path.extension().is_some() && !env && !has_extension(path, TEXT_EXTENSIONS)
}

pub fn is_readable_path(path: &Path) -> bool {
    is_markdown_path(path) || looks_like_text(path)
}

pub fn opens_in_browser(path: &Path) -> bool {
    has_extension(path, &["html", "htm", "xhtml", "svg"])
}

const SKIPPED_DIRS: &[&str] = &["node_modules", "target", "build", "dist", "out", "vendor", "__pycache__"];
const MAX_SCAN_DEPTH: usize = 10;
const MAX_SCAN_FILES: usize = 5000;
const MAX_TEXT_FILES: usize = 2000;

pub fn scan_documents(root: &Path, code_files: bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut text_files = Vec::new();
    let mut queue = VecDeque::from([(root.to_path_buf(), 0)]);
    while let Some((dir, depth)) = queue.pop_front() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                if depth < MAX_SCAN_DEPTH && !name.starts_with('.') && !SKIPPED_DIRS.contains(&name.as_ref()) {
                    queue.push_back((entry.path(), depth + 1));
                }
            } else if let Ok(rel) = entry.path().strip_prefix(root) {
                if is_markdown_path(rel) {
                    found.push(rel.to_path_buf());
                    if found.len() >= MAX_SCAN_FILES {
                        queue.clear();
                        break;
                    }
                } else if text_files.len() < MAX_TEXT_FILES
                    && (code_files || !is_code_path(rel))
                    && looks_like_text(&entry.path())
                {
                    text_files.push(rel.to_path_buf());
                }
            }
        }
    }
    found.append(&mut text_files);
    let key = |p: &PathBuf| {
        let parent = p.parent().map(|d| d.to_string_lossy().to_lowercase()).unwrap_or_default();
        let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        (parent, name)
    };
    found.sort_by_key(key);
    found
}
