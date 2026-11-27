//! Load player-facing documentation from the documentation/ folder.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct DocPage {
    pub file_name: String,
    pub title: String,
    pub body: String,
    pub lines: Vec<String>,
}

fn documentation_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            roots.push(parent.join("documentation"));
            roots.push(parent.join("..").join("documentation"));
            roots.push(parent.join("..").join("..").join("documentation"));
        }
    }
    roots.push(PathBuf::from("documentation"));
    roots
}

pub fn documentation_dir() -> Option<PathBuf> {
    for r in documentation_roots() {
        if r.is_dir() {
            return Some(r);
        }
    }
    None
}

fn title_from_markdown(text: &str, fallback: &str) -> String {
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("# ") {
            return rest.trim().to_string();
        }
    }
    fallback.to_string()
}

fn wrap_line(s: &str, width: usize) -> Vec<String> {
    if s.is_empty() {
        return vec![String::new()];
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        if cur.is_empty() {
            cur = word.to_string();
        } else if cur.len() + 1 + word.len() <= width {
            cur.push(' ');
            cur.push_str(word);
        } else {
            out.push(cur);
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn markdown_to_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for raw in text.lines() {
        let t = raw.trim_end();
        if t.starts_with("# ") {
            lines.push(t.trim_start_matches('#').trim().to_string());
            lines.push(String::new());
            continue;
        }
        if t.starts_with("## ") {
            lines.push(t.trim_start_matches('#').trim().to_string());
            continue;
        }
        if t.starts_with("### ") {
            lines.push(t.trim_start_matches('#').trim().to_string());
            continue;
        }
        if t.starts_with('|') {
            // keep tables roughly readable
            let cells: Vec<&str> = t.split('|').map(|c| c.trim()).filter(|c| !c.is_empty()).collect();
            if cells.iter().all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch.is_whitespace())) {
                continue;
            }
            lines.push(cells.join("  —  "));
            continue;
        }
        if t.starts_with("- ") || t.starts_with("* ") {
            for w in wrap_line(&format!("• {}", &t[2..]), 88) {
                lines.push(w);
            }
            continue;
        }
        if t.is_empty() {
            lines.push(String::new());
            continue;
        }
        for w in wrap_line(t, 88) {
            lines.push(w);
        }
    }
    lines
}

pub fn load_all_pages() -> Vec<DocPage> {
    let Some(dir) = documentation_dir() else {
        return vec![DocPage {
            file_name: "missing.md".into(),
            title: "Documentation missing".into(),
            body: "Could not find the documentation folder next to the game.".into(),
            lines: vec![
                "Could not find the documentation folder next to the game.".into(),
                "Keep the documentation folder beside the executable.".into(),
            ],
        }];
    };
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .ok()
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("md"))
                .collect()
        })
        .unwrap_or_default();
    paths.sort();
    let mut pages = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("doc.md")
            .to_string();
        let body = std::fs::read_to_string(&path).unwrap_or_else(|_| "(Could not read file.)".into());
        let title = title_from_markdown(&body, &name);
        let lines = markdown_to_lines(&body);
        pages.push(DocPage {
            file_name: name,
            title,
            body,
            lines,
        });
    }
    if pages.is_empty() {
        pages.push(DocPage {
            file_name: "empty.md".into(),
            title: "Documentation empty".into(),
            body: String::new(),
            lines: vec!["No markdown files found in documentation/.".into()],
        });
    }
    pages
}

pub fn topic_titles(pages: &[DocPage]) -> Vec<String> {
    pages.iter().map(|p| p.title.clone()).collect()
}

#[allow(dead_code)]
pub fn resolve_doc_path(file_name: &str) -> Option<PathBuf> {
    let dir = documentation_dir()?;
    let p = dir.join(file_name);
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

pub fn dir_label() -> String {
    documentation_dir()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "(documentation folder not found)".into())
}
