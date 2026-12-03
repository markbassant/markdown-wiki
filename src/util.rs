use std::path::Path;


use crate::model::*;

// ---------------------------------------------------------------------------
// Wiki-links: [[Naam]] of [[Naam|Label]] of [[map/naam]]
// ---------------------------------------------------------------------------

pub(crate) fn wiki_link_iter(body: &str) -> Vec<(&str, &str, usize, usize)> {
    let mut out = Vec::new();
    let b = body.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'[' && b[i + 1] == b'[' {
            if let Some(close) = body[i + 2..].find("]]") {
                let inner = &body[i + 2..i + 2 + close];
                let end = i + 2 + close + 2;
                let (name, label) = match inner.find('|') {
                    Some(p) => (&inner[..p], &inner[p + 1..]),
                    None => (inner, ""),
                };
                out.push((name, label, i, end));
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

pub(crate) fn context_around(body: &str, off: usize) -> String {
    let start = body[..off].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = body[off..].find('\n').map(|i| off + i).unwrap_or(body.len());
    let line = body[start..end].trim();
    let mut t = esc_html(line);
    if t.chars().count() > 120 {
        t = t.chars().take(120).collect::<String>() + "…";
    }
    t
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

pub(crate) fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(crate) fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'/' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// URL-codering voor query-waarden (geen `/`).
pub(crate) fn query_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub(crate) fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        if b[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(b[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// V10: bestandsnaam zonder .md-extensie, voor de wissel-editor-link bij een nieuwe pagina.
pub(crate) fn new_page_name(rel: &str) -> String {
    let fname = std::path::Path::new(rel)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    fname.strip_suffix(".md").map(|s| s.to_string()).unwrap_or(fname)
}

// ---------------------------------------------------------------------------
// Paden en opslaan (V3)
// ---------------------------------------------------------------------------

/// Valideert een relatief pad: geen `..`, geen absolute paden, moet markdown zijn.
pub(crate) fn safe_rel(rel: &str) -> Option<String> {
    let rel = rel.trim().replace('\\', "/");
    if rel.is_empty() || rel.starts_with('/') {
        return None;
    }
    for part in rel.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.starts_with('.') {
            return None;
        }
    }
    if !is_markdown(&rel) {
        return None;
    }
    Some(rel)
}

/// V6/V8: pad-validatie voor rauw te serveren bestanden (.xml, .docx, .xlsx;
/// dezelfde regels als safe_rel, andere extensies). Geeft het pad + mimetype terug.
pub(crate) fn safe_raw_rel(rel: &str) -> Option<(String, &'static str)> {
    let rel = rel.trim().replace('\\', "/");
    if rel.is_empty() || rel.starts_with('/') {
        return None;
    }
    for part in rel.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.starts_with('.') {
            return None;
        }
    }
    if is_docx(&rel) {
        return Some((
            rel,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        ));
    }
    if is_xlsx(&rel) {
        return Some((
            rel,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ));
    }
    if is_pdf(&rel) {
        return Some((rel, "application/pdf"));
    }
    if !is_xml(&rel) {
        return None;
    }
    Some((rel, "application/xml; charset=utf-8"))
}

/// Maakt een bestandsnaam veilig: spaties en bijzondere tekens worden streepjes.
pub(crate) fn slugify_file(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' => out.push(c),
            ' ' => out.push('-'),
            _ => {
                let l = c.to_lowercase().to_string();
                if l.chars().all(|x| matches!(x, 'a'..='z' | '0'..='9')) {
                    out.push_str(&l);
                } else {
                    out.push('-');
                }
            }
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "pagina".to_string()
    } else {
        trimmed
    }
}

/// Bepaalt het doelbestand voor een nieuwe pagina: <dir>/<slug>.md, zonder botsingen.
pub(crate) fn new_page_path(root: &Path, name: &str, dir: &str) -> Option<String> {
    if dir.starts_with('/') || dir.contains("..") {
        return None;
    }
    for part in dir.split('/') {
        if part == ".." || part == "." || part.starts_with('.') {
            return None;
        }
    }
    let slug = slugify_file(name);
    if slug.is_empty() || slug.starts_with('.') {
        return None;
    }
    let base = if dir.trim().is_empty() { String::new() } else { format!("{}/", dir.trim().trim_end_matches('/')) };
    let mut candidate = format!("{}{}.md", base, slug);
    let mut n = 1;
    while root.join(&candidate).exists() {
        n += 1;
        candidate = format!("{}{}-{}.md", base, slug, n);
    }
    Some(candidate)
}

/// Valideert en normaliseert een nieuwe mapnaam binnen een parent-map.
pub(crate) fn safe_new_dir(dir: &str, name: &str) -> Option<String> {
    if dir.starts_with('/') || dir.contains("..") {
        return None;
    }
    for part in dir.split('/') {
        if part == ".." || part == "." || part.starts_with('.') {
            return None;
        }
    }
    let slug = slugify_file(name);
    if slug.is_empty() || slug.starts_with('.') {
        return None;
    }
    if dir.trim().is_empty() {
        Some(slug)
    } else {
        Some(format!("{}/{}", dir.trim().trim_end_matches('/'), slug))
    }
}

/// Formulierdata parsen (application/x-www-form-urlencoded).
pub(crate) fn parse_form(body: &str) -> Vec<(String, String)> {
    body.split('&')
        .filter(|kv| !kv.is_empty())
        .map(|kv| match kv.find('=') {
            Some(i) => (url_decode(&kv[..i]), url_decode(&kv[i + 1..])),
            None => (url_decode(kv), String::new()),
        })
        .collect()
}

pub(crate) fn form_param<'a>(form: &'a [(String, String)], key: &str) -> Option<&'a str> {
    form.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// V10: true als de querystring `editor=tui` bevat (Toast UI Editor i.p.v. EasyMDE).
pub(crate) fn editor_param(query: &str) -> bool {
    let form = parse_form(query);
    matches!(form_param(&form, "editor"), Some("tui"))
}
