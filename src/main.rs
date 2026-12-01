use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use pulldown_cmark::{html, Options, Parser};

// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct Page {
    /// Relatief pad t.o.v. de wiki-root, met `/` als scheidingsteken, bijv. `gidsen/installatie.md`.
    rel_path: String,
    /// Naam zonder extensie, bijv. `installatie`.
    slug: String,
    /// Titel uit frontmatter, anders eerste kop, anders slug.
    title: String,
    /// Ruwe inhoud na frontmatter.
    body: String,
    /// V6: true voor .xml-bestanden (ArchiMate-exchange-XML), geen markdown-pagina.
    is_xml: bool,
    /// V8: true voor .docx-bestanden, gerenderd in de browser met docx-preview.
    is_docx: bool,
    /// V8: true voor .xlsx-bestanden, gerenderd in de browser met SheetJS.
    is_xlsx: bool,
    /// V12: true voor .pdf-bestanden, gerenderd in de browser met pdf.js.
    is_pdf: bool,
}

/// Boom voor de zijkbalt: mappen -> kinderen (mappen en pagina's).
#[derive(Debug, Default)]
struct DirNode {
    subdirs: BTreeMap<String, DirNode>,
    pages: Vec<Page>,
}

impl DirNode {
    fn insert(&mut self, rel_dir: &str, page: Page) {
        let mut node = self;
        for part in rel_dir.split('/').filter(|p| !p.is_empty()) {
            node = node.subdirs.entry(part.to_string()).or_default();
        }
        node.pages.push(page);
    }
}

struct Wiki {
    root: PathBuf,
}

// ---------------------------------------------------------------------------
// Wiki inlezen (live, bij elk verzoek opnieuw)
// ---------------------------------------------------------------------------

/// Splitst optionele YAML-frontmatter (--- ... ---) van de inhoud.
fn split_frontmatter(raw: &str) -> (Option<String>, &str) {
    let rest = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    if let Some(after) = rest.strip_prefix("---") {
        if let Some(end) = after.find("\n---") {
            let fm = after[..end].trim().to_string();
            let body = &after[end + 4..];
            let body = body.strip_prefix('\n').unwrap_or(body);
            return (Some(fm), body);
        }
    }
    (None, rest)
}

fn fm_title(fm: &str) -> Option<String> {
    for line in fm.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("title:") {
            return Some(v.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    None
}

fn first_heading(body: &str) -> Option<String> {
    for line in body.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            return Some(t.trim_start_matches('#').trim().to_string());
        }
        if !t.is_empty() && !t.starts_with("---") {
            return None;
        }
    }
    None
}

impl Wiki {
    fn scan(&self) -> (Vec<Page>, DirNode) {
        let mut pages = Vec::new();
        self.walk(&self.root.clone(), "", &mut pages);
        let mut tree = DirNode::default();
        for p in &pages {
            let dir = match p.rel_path.rfind('/') {
                Some(i) => &p.rel_path[..i],
                None => "",
            };
            tree.insert(dir, p.clone());
        }
        (pages, tree)
    }

    fn walk(&self, dir: &Path, rel: &str, out: &mut Vec<Page>) {
        let mut entries: Vec<_> = match fs::read_dir(dir) {
            Ok(rd) => rd.filter_map(|e| e.ok()).collect(),
            Err(_) => return,
        };
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name.eq_ignore_ascii_case("node_modules") {
                continue;
            }
            let path = entry.path();
            let rel_child = if rel.is_empty() {
                name.clone()
            } else {
                format!("{}/{}", rel, name)
            };
            if path.is_dir() {
                self.walk(&path, &rel_child, out);
            } else if is_xml(&name) {
                if let Ok(raw) = fs::read_to_string(&path) {
                    let slug = stem(&name);
                    out.push(Page {
                        rel_path: rel_child,
                        slug: slug.clone(),
                        title: slug,
                        body: raw,
                        is_xml: true,
                        is_docx: false,
                        is_xlsx: false,
                        is_pdf: false,
                    });
                }
            } else if is_docx(&name) {
                let slug = stem(&name);
                out.push(Page {
                    rel_path: rel_child,
                    slug: slug.clone(),
                    title: slug,
                    body: String::new(),
                    is_xml: false,
                    is_docx: true,
                    is_xlsx: false,
                    is_pdf: false,
                });
            } else if is_xlsx(&name) {
                let slug = stem(&name);
                out.push(Page {
                    rel_path: rel_child,
                    slug: slug.clone(),
                    title: slug,
                    body: String::new(),
                    is_xml: false,
                    is_docx: false,
                    is_xlsx: true,
                    is_pdf: false,
                });
            } else if is_pdf(&name) {
                let slug = stem(&name);
                out.push(Page {
                    rel_path: rel_child,
                    slug: slug.clone(),
                    title: slug,
                    body: String::new(),
                    is_xml: false,
                    is_docx: false,
                    is_xlsx: false,
                    is_pdf: true,
                });
            } else if is_markdown(&name) {
                if let Ok(raw) = fs::read_to_string(&path) {
                    let (fm, body) = split_frontmatter(&raw);
                    let slug = stem(&name);
                    let title = fm
                        .as_deref()
                        .and_then(fm_title)
                        .or_else(|| first_heading(body))
                        .unwrap_or_else(|| slug.clone());
                    out.push(Page {
                        rel_path: rel_child,
                        slug,
                        title,
                        body: body.to_string(),
                        is_xml: false,
                        is_docx: false,
                        is_xlsx: false,
                        is_pdf: false,
                    });
                }
            }
        }
    }

    /// Zoekt een pagina op basis van een wiki-link ([[naam]] of [[map/naam]]).
    fn resolve(&self, pages: &[Page], link: &str, from_rel_dir: &str) -> Option<Page> {
        let link = link.trim();
        let link_norm = link.replace('\\', "/");
        for p in pages {
            if p.rel_path == format!("{}.md", link_norm)
                || p.rel_path == format!("{}.markdown", link_norm)
            {
                return Some(p.clone());
            }
        }
        for p in pages {
            if in_dir(&p.rel_path, from_rel_dir) && p.slug.eq_ignore_ascii_case(&stem(&link_norm)) {
                return Some(p.clone());
            }
        }
        let stem = stem(&link_norm);
        let hits: Vec<&Page> = pages
            .iter()
            .filter(|p| p.slug.eq_ignore_ascii_case(&stem))
            .collect();
        match hits.len() {
            1 => Some(hits[0].clone()),
            _ => hits.first().map(|p| (*p).clone()),
        }
    }

    /// Backlinks: alle pagina's die via een wiki-link naar deze pagina verwijzen.
    fn backlinks(&self, pages: &[Page], target: &Page) -> Vec<(String, String, String)> {
        let target_slugs: Vec<String> = vec![target.slug.clone(), target.rel_path.clone()];
        let mut out = Vec::new();
        for p in pages {
            if p.rel_path == target.rel_path {
                continue;
            }
            for m in wiki_link_iter(&p.body) {
                let (name, _, _, _) = m;
                if let Some(resolved) = self.resolve(pages, name, dir_of(&p.rel_path)) {
                    if resolved.rel_path == target.rel_path
                        || target_slugs.iter().any(|s| s.eq_ignore_ascii_case(name.trim()))
                    {
                        out.push((p.title.clone(), p.rel_path.clone(), context_around(&p.body, m.2)));
                        break;
                    }
                }
            }
        }
        out
    }
}

fn is_markdown(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".md") || name.to_ascii_lowercase().ends_with(".markdown")
}

/// V6: .xml-bestanden worden als mogelijke ArchiMate-modellen meegelezen.
fn is_xml(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".xml")
}

/// V8: .docx-bestanden worden als document-pagina's meegelezen (viewer in de browser).
fn is_docx(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".docx")
}

/// V8: .xlsx-bestanden worden als spreadsheet-pagina's meegelezen (viewer in de browser).
fn is_xlsx(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".xlsx")
}

/// V12: .pdf-bestanden worden als document-pagina's meegelezen (viewer in de browser).
fn is_pdf(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".pdf")
}

/// V8: icoon per paginatype in boom, maplijsten en startscherm.
fn page_icon(p: &Page) -> &'static str {
    if p.is_xml {
        "🗺"
    } else if p.is_docx {
        "📘"
    } else if p.is_xlsx {
        "📊"
    } else if p.is_pdf {
        "📕"
    } else {
        "📄"
    }
}

/// V6: ruwe snuif-check of XML als ArchiMate-exchange-model herkend kan worden.
/// Herkent de Open Group-exchange-namespace en Archi's EMF-typen (archimate:...).
fn looks_like_archimate(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    lower.contains("xsd/archimate")
        || lower.contains("archimate:")
        || (lower.contains("<view") && lower.contains("xsi:type"))
}

fn stem(name: &str) -> String {
    let n = name.replace('\\', "/");
    let file = n.rsplit('/').next().unwrap_or(&n);
    match file.rfind('.') {
        Some(i) if i > 0 => file[..i].to_string(),
        _ => file.to_string(),
    }
}

fn dir_of(rel: &str) -> &str {
    match rel.rfind('/') {
        Some(i) => &rel[..i],
        None => "",
    }
}

fn in_dir(rel: &str, dir: &str) -> bool {
    dir_of(rel) == dir
}

// ---------------------------------------------------------------------------
// Wiki-links: [[Naam]] of [[Naam|Label]] of [[map/naam]]
// ---------------------------------------------------------------------------

fn wiki_link_iter(body: &str) -> Vec<(&str, &str, usize, usize)> {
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

fn context_around(body: &str, off: usize) -> String {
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
// Zoeken (V2)
// ---------------------------------------------------------------------------

struct SearchHit {
    title: String,
    rel_path: String,
    snippet: String,
}

/// Fragment rond de eerste (hoofdletterongevoelige) treffer, met <mark>.
fn snippet_around(body: &str, q: &str) -> Option<String> {
    let lower_body = body.to_lowercase();
    let lower_q = q.to_lowercase();
    let idx = lower_body.find(&lower_q)?;
    let q_len = lower_q.len();
    let start = idx.saturating_sub(60);
    let end = (idx + q_len + 80).min(body.len());
    Some(format!(
        "…{}<mark>{}</mark>{}…",
        esc_html(&body[start..idx]),
        esc_html(&body[idx..idx + q_len]),
        esc_html(&body[idx + q_len..end])
    ))
}

fn search(pages: &[Page], q: &str) -> Vec<SearchHit> {
    if q.trim().is_empty() {
        return Vec::new();
    }
    let q = q.trim();
    let mut title_hits = Vec::new();
    let mut path_hits = Vec::new();
    let mut body_hits = Vec::new();
    for p in pages {
        if p.title.to_lowercase().contains(&q.to_lowercase()) {
            title_hits.push(SearchHit {
                title: p.title.clone(),
                rel_path: p.rel_path.clone(),
                snippet: esc_html(&p.body.lines().find(|l| !l.trim().is_empty()).unwrap_or("")),
            });
        } else if p.rel_path.to_lowercase().contains(&q.to_lowercase()) {
            path_hits.push(SearchHit {
                title: p.title.clone(),
                rel_path: p.rel_path.clone(),
                snippet: esc_html(&p.body.lines().find(|l| !l.trim().is_empty()).unwrap_or("")),
            });
        } else if let Some(snip) = snippet_around(&p.body, q) {
            body_hits.push(SearchHit { title: p.title.clone(), rel_path: p.rel_path.clone(), snippet: snip });
        }
    }
    let mut out = title_hits;
    out.extend(path_hits);
    out.extend(body_hits);
    out
}

// ---------------------------------------------------------------------------
// Git (V3, via de git-cli; optioneel)
// ---------------------------------------------------------------------------

fn git_run(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Branch + korte commit-hash, als de wiki-root in een git-repo ligt.
fn git_repo_info(root: &Path) -> Option<(String, String)> {
    let branch = git_run(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let commit = git_run(root, &["rev-parse", "--short", "HEAD"])?;
    if branch.is_empty() || commit.is_empty() {
        return None;
    }
    Some((branch, commit))
}

/// Laatste wijziging (datum, auteur) van een bestand in de repo.
fn git_last_change(root: &Path, rel: &str) -> Option<(String, String)> {
    let s = git_run(root, &["log", "-1", "--format=%cs|%an", "--", rel])?;
    let mut it = s.splitn(2, '|');
    let date = it.next()?.to_string();
    let author = it.next().unwrap_or("?").to_string();
    if date.is_empty() {
        return None;
    }
    Some((date, author))
}

// ---------------------------------------------------------------------------
// Git-repo als bron (V7): URL i.p.v. lokale map
// ---------------------------------------------------------------------------

/// Herkent git-URL's (http(s), git://, git@, file://).
fn is_git_url(s: &str) -> bool {
    let s = s.trim();
    s.starts_with("http://")
        || s.starts_with("https://")
        || s.starts_with("git://")
        || s.starts_with("git@")
        || s.starts_with("file://")
}

/// Kloont de repo (shallow) in de repos-map naast de opstart-directory, of werkt
/// een bestaande kloof bij. Map: <opstartmap>/repos/<naam-uit-url>.
fn prepare_repo(url: &str, branch: Option<&str>) -> Result<PathBuf, String> {
    let base = url
        .trim()
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("repo")
        .trim_end_matches(".git");
    if base.is_empty() || base.starts_with('.') {
        return Err(format!("kan geen mapnaam afleiden uit '{}'", url));
    }
    let cwd = std::env::current_dir().map_err(|e| format!("kan opstartmap niet bepalen: {}", e))?;
    let dir = cwd.join("repos").join(base);
    if dir.join(".git").exists() {
        // Bestaande kloof bijwerken (best-effort; bij fout doorgaan met de oude inhoud).
        let out = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["pull", "--ff-only"])
            .output();
        match out {
            Ok(o) if !o.status.success() => eprintln!(
                "Waarschuwing: git pull faalde ({}), gebruik bestaande kloof",
                String::from_utf8_lossy(&o.stderr).trim()
            ),
            Err(e) => eprintln!("Waarschuwing: git pull kon niet draaien: {}", e),
            _ => {}
        }
    } else {
        fs::create_dir_all(dir.parent().unwrap_or(&dir))
            .map_err(|e| format!("kan cache-map niet aanmaken: {}", e))?;
        let mut cmd = Command::new("git");
        cmd.arg("clone").arg("--depth").arg("1");
        if let Some(b) = branch {
            cmd.arg("--branch").arg(b);
        }
        let out = cmd.arg(url).arg(&dir).output();
        match out {
            Ok(o) if o.status.success() => {}
            Ok(o) => {
                return Err(format!(
                    "git clone faalde: {}",
                    String::from_utf8_lossy(&o.stderr).trim()
                ))
            }
            Err(e) => return Err(format!("git clone kon niet draaien: {}", e)),
        }
    }
    Ok(dir)
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn url_encode(s: &str) -> String {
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
fn query_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(s: &str) -> String {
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

/// Vervangt wiki-links door interne HTML-links, buiten code-blokken en inline code.
/// Werkt op de ruwe tekst vóór parsing (pulldown-cmark splitst `[[x]]` namelijk
/// in losse tekst-events, waardoor event-gebaseerde vervanging faalt).
fn render_markdown(body: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
    let linked = replace_wiki_links(body, pages, rel_dir, wiki);
    let linked = render_mermaid_blocks(&linked);
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(&linked, opts);
    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);
    html_out
}

/// Per regel: gesloten code-blokken overslaan (``` of ~~~).
fn replace_wiki_links(body: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in body.split_inclusive('\n') {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence {
            out.push_str(line);
        } else {
            out.push_str(&replace_line_wiki_links(line, pages, rel_dir, wiki));
        }
    }
    out
}

/// Per regel: inline code tussen backticks (`...`) laten staan.
fn replace_line_wiki_links(line: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
    let mut out = String::new();
    let mut rest = line;
    loop {
        match rest.find('`') {
            None => {
                out.push_str(&replace_links_in_text(rest, pages, rel_dir, wiki));
                break;
            }
            Some(i) => {
                out.push_str(&replace_links_in_text(&rest[..i], pages, rel_dir, wiki));
                match rest[i + 1..].find('`') {
                    Some(j) => {
                        out.push_str(&rest[i..i + 2 + j]);
                        rest = &rest[i + 2 + j..];
                    }
                    None => {
                        out.push_str(&rest[i..]);
                        break;
                    }
                }
            }
        }
    }
    out
}

fn replace_links_in_text(text: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
    let links = wiki_link_iter(text);
    if links.is_empty() {
        return text.to_string();
    }
    let mut s = String::with_capacity(text.len());
    let mut last = 0;
    for (name, label, start, end) in links {
        s.push_str(&text[last..start]);
        let shown = if label.is_empty() { name } else { label };
        match wiki.resolve(pages, name, rel_dir) {
            Some(p) => s.push_str(&format!(
                "<a href=\"/page/{}\">{}</a>",
                url_encode(&p.rel_path),
                esc_html(shown)
            )),
            // Ontbrekende pagina: klikbaar om aan te maken
            None => s.push_str(&format!(
                "<a class=\"wikilink-missing\" title=\"Deze pagina bestaat nog niet: klik om aan te maken\" href=\"/new?name={}&dir={}\">{}</a>",
                query_encode(name.trim()),
                query_encode(rel_dir),
                esc_html(shown)
            )),
        }
        last = end;
    }
    s.push_str(&text[last..]);
    s
}

// ---------------------------------------------------------------------------
// Mermaid (V4)
// ---------------------------------------------------------------------------

fn is_fence_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("```") || t.starts_with("~~~")
}

fn fence_lang(line: &str) -> &str {
    let t = line.trim_start();
    let t = t.trim_start_matches(['`', '~']);
    t.trim().split_whitespace().next().unwrap_or("")
}

/// Zet ```mermaid code-blokken om naar <pre class="mermaid"> HTML-blokken.
/// De inhoud wordt HTML-geëscaped en verder ongemoeid gelaten (geen wiki-links,
/// geen markdown). De browser rendert het diagram met assets/mermaid.min.js;
/// lukt dat niet, dan blijft de platte diagramcode leesbaar staan.
fn render_mermaid_blocks(text: &str) -> String {
    let mut out = String::new();
    let mut in_mermaid = false;
    for line in text.split_inclusive('\n') {
        if !in_mermaid {
            if is_fence_line(line) && fence_lang(line).eq_ignore_ascii_case("mermaid") {
                in_mermaid = true;
                out.push_str("<pre class=\"mermaid\">\n");
            } else {
                out.push_str(line);
            }
        } else if is_fence_line(line) {
            in_mermaid = false;
            out.push_str("</pre>\n");
        } else {
            out.push_str(&esc_html(line));
        }
    }
    if in_mermaid {
        out.push_str("</pre>\n"); // onafgesloten blok netjes sluiten
    }
    out
}

const STYLE: &str = r#"
:root{--bg:#f8fafc;--bg2:#fff;--fg:#111827;--muted:#6b7280;--border:#e5e7eb;--accent:#2563eb;--accent2:#eff6ff;--code:#f1f5f9;--missing:#dc2626;--ok:#059669}
@media(prefers-color-scheme:dark){:root{--bg:#0f172a;--bg2:#1e293b;--fg:#e2e8f0;--muted:#94a3b8;--border:#334155;--accent:#60a5fa;--accent2:#1e3a5f;--code:#273549;--missing:#f87171;--ok:#34d399}}
*{box-sizing:border-box}
html,body{margin:0;padding:0}
body{font:16px/1.7 -apple-system,"Segoe UI",system-ui,sans-serif;background:var(--bg);color:var(--fg)}
a{color:var(--accent);text-decoration:none}a:hover{text-decoration:underline}
button{font:inherit;cursor:pointer}
#layout{display:flex;min-height:100vh}
#sidebar{width:280px;min-width:280px;background:var(--bg2);border-right:1px solid var(--border);padding:16px;overflow-y:auto;max-height:100vh;position:sticky;top:0}
#sidebar h1{font-size:17px;margin:0 0 4px}
#sidebar .path{font-size:12px;color:var(--muted);margin-bottom:8px;word-break:break-all}
.gitbadge{font-size:12px;color:var(--muted);margin-bottom:12px;font-family:ui-monospace,SFMono-Regular,monospace}
#search{width:100%;padding:7px 10px;border:1px solid var(--border);border-radius:6px;background:var(--bg);color:inherit;margin-bottom:12px;font:inherit;font-size:14px}
#toggle{display:none;margin-bottom:12px;padding:6px 10px;border:1px solid var(--border);background:var(--bg);border-radius:6px;color:inherit}
#tree ul{list-style:none;padding-left:0;margin:0}
#tree ul ul{padding-left:14px}
#tree li{margin:1px 0}
#tree .dir>button{background:none;border:none;color:inherit;text-align:left;width:100%;padding:3px 4px;border-radius:6px;font-weight:600}
#tree .dir>button:hover{background:var(--accent2)}
#tree .dir>button::before{content:"▸ ";color:var(--muted);font-size:11px}
#tree .dir.open>button::before{content:"▾ "}
#tree .dir>ul{display:none}
#tree .dir.open>ul{display:block}
#tree a{display:block;padding:3px 4px;border-radius:6px;color:var(--fg)}
#tree a:hover{background:var(--accent2);text-decoration:none}
#tree a.active{background:var(--accent2);color:var(--accent);font-weight:600}
#main{flex:1;padding:32px 48px;max-width:900px}
#pagebar{display:flex;justify-content:space-between;align-items:baseline;gap:12px}
#crumbs{font-size:13px;color:var(--muted);margin-bottom:8px}
#crumbs a{color:var(--muted)}
#crumbs .sep{margin:0 6px}
.editlink{font-size:13px;white-space:nowrap}
#content h1:first-child{margin-top:0}
#content table{border-collapse:collapse;margin:1em 0}
#content th,#content td{border:1px solid var(--border);padding:6px 12px}
#content th{background:var(--code)}
#content code{background:var(--code);border-radius:4px;padding:1px 5px;font-size:0.9em}
#content pre{background:var(--code);border-radius:8px;padding:14px;overflow-x:auto}
#content pre code{background:none;padding:0}
#content blockquote{margin:1em 0;padding:2px 16px;border-left:4px solid var(--accent);color:var(--muted)}
#content img{max-width:100%}
a.wikilink-missing{color:var(--missing);border-bottom:1px dashed var(--missing)}
.backlinks{margin-top:48px;padding-top:16px;border-top:1px solid var(--border)}
.backlinks h2{font-size:14px;color:var(--muted);text-transform:uppercase;letter-spacing:.05em;margin:0 0 8px}
.backlinks ul{list-style:none;padding:0;margin:0}
.backlinks li{margin:6px 0;font-size:14px}
.backlinks .ctx{color:var(--muted);display:block;font-size:13px}
.gitline{color:var(--muted);font-size:13px;margin-top:24px;font-family:ui-monospace,SFMono-Regular,monospace}
.startscreen a{display:block;padding:8px 12px;border:1px solid var(--border);border-radius:8px;margin:8px 0;background:var(--bg2)}
mark{background:#fde68a;color:inherit;border-radius:2px}
@media(prefers-color-scheme:dark){mark{background:#92400e;color:#fef3c7}}
.searchresult{border:1px solid var(--border);border-radius:8px;padding:12px 16px;margin:10px 0;background:var(--bg2)}
.searchresult .where{color:var(--muted);font-size:12px;word-break:break-all}
.searchresult .snip{font-size:14px;color:var(--muted);margin-top:4px}
.editform textarea{width:100%;min-height:60vh;font-family:ui-monospace,SFMono-Regular,monospace;font-size:14px;line-height:1.6;padding:12px;border:1px solid var(--border);border-radius:8px;background:var(--bg2);color:inherit;resize:vertical}
.editform .bar{display:flex;justify-content:space-between;align-items:center;gap:8px;margin-top:12px;flex-wrap:wrap}
.btn{padding:8px 16px;border-radius:8px;border:1px solid var(--border);background:var(--bg2);color:inherit;font-size:14px}
.btn:hover{background:var(--accent2);text-decoration:none}
.btn-primary{background:var(--accent);color:#fff;border-color:var(--accent)}
.btn-primary:hover{background:var(--accent);filter:brightness(1.1)}
.editform .hint{color:var(--muted);font-size:13px}
.EasyMDEContainer .CodeMirror{border-radius:8px;border:1px solid var(--border);height:auto;min-height:60vh;font-family:ui-monospace,SFMono-Regular,monospace}
.EasyMDEContainer .CodeMirror-scroll{min-height:60vh}
.editor-toolbar{border:1px solid var(--border);border-radius:8px 8px 0 0;background:var(--bg2)}
.editor-preview{background:var(--bg2)}
@media(prefers-color-scheme:dark){.EasyMDEContainer .CodeMirror{background:var(--code);color:var(--fg)}.editor-preview{color:var(--fg)}.editor-toolbar button.active,.editor-toolbar button:hover{background:var(--accent2);color:var(--fg)}}
.newform fieldset{border:1px solid var(--border);border-radius:8px;padding:12px 16px;margin:14px 0}
.newform legend{font-weight:600;font-size:14px;padding:0 6px}
.newform input[type=text]{width:100%;padding:10px 12px;border:1px solid var(--border);border-radius:8px;background:var(--bg2);color:inherit;font:inherit;margin:8px 0}
.savedflash{background:var(--ok);color:#fff;padding:10px 16px;border-radius:8px;margin-bottom:16px}
pre.mermaid{background:var(--bg2);border:1px solid var(--border);text-align:center;overflow-x:auto;font-family:ui-monospace,SFMono-Regular,monospace;font-size:13px;color:var(--muted)}
pre.mermaid svg{max-width:100%;height:auto}
pre.mermaid[data-fallback]{text-align:left;background:var(--code)}
@media(max-width:900px){#layout{flex-direction:column}#sidebar{position:static;width:auto;min-width:0;max-height:40vh}#toggle{display:inline-block}#main{padding:16px}}
"#;

const SCRIPT: &str = r#"
document.addEventListener('click',function(e){
  var t=e.target.closest('#tree .dir>button');
  if(t){t.parentElement.classList.toggle('open');}
});
function expandTo(el){
  var p=el.closest('.dir');
  while(p){p.classList.add('open');p=p.parentElement.closest('.dir');}
  if(el.scrollIntoView)el.scrollIntoView({block:'center'});
}
var act=document.querySelector('#tree a.active');
if(act)expandTo(act);
document.getElementById('toggle').addEventListener('click',function(){
  var s=document.getElementById('sidebar');
  s.style.display=(s.style.display==='none')?'':'none';
});
// Mermaid (V4): diagramen laden vanaf de eigen server, met fallback naar platte code.
(function(){
  var mms=document.querySelectorAll('pre.mermaid');
  if(!mms.length)return;
  function fallback(){
    mms.forEach(function(el){el.setAttribute('data-fallback','1');});
  }
  var s=document.createElement('script');
  s.src='/assets/mermaid.min.js';
  s.onerror=fallback;
  s.onload=function(){
    try{
      var dark=window.matchMedia&&window.matchMedia('(prefers-color-scheme: dark)').matches;
      mermaid.initialize({startOnLoad:false,theme:dark?'dark':'default'});
      mermaid.run({querySelector:'pre.mermaid'}).catch(fallback);
    }catch(e){fallback();}
  };
  document.head.appendChild(s);
})();
"#;

fn breadcrumbs(rel: Option<&str>) -> String {
    let mut h = String::from("<div id=\"crumbs\"><a href=\"/\">Wiki</a>");
    if let Some(rel) = rel {
        let mut acc = String::new();
        for part in rel.split('/') {
            acc.push_str(part);
            if is_markdown(part) {
                h.push_str(&format!(" <span class=\"sep\">/</span> {}", esc_html(&stem(part))));
            } else {
                h.push_str(&format!(
                    " <span class=\"sep\">/</span> <a href=\"/dir/{}\">{}</a>",
                    url_encode(&acc),
                    esc_html(part)
                ));
                acc.push('/');
            }
        }
    }
    h.push_str("</div>");
    h
}

fn tree_html(node: &DirNode, current: &str) -> String {
    let mut h = String::from("<ul>");
    for (name, sub) in &node.subdirs {
        let has_index = sub.pages.iter().any(|p| p.slug == "index");
        let head = if has_index {
            let idx = sub.pages.iter().find(|p| p.slug == "index").unwrap();
            format!(
                "<a href=\"/page/{}\">{}</a>",
                url_encode(&idx.rel_path),
                esc_html(name)
            )
        } else {
            format!("<button>{}/</button>", esc_html(name))
        };
        h.push_str(&format!("<li class=\"dir open\"><div>{}</div>", head));
        h.push_str(&tree_html(sub, current));
        h.push_str("</li>");
    }
    let mut pages: Vec<&Page> = node.pages.iter().collect();
    pages.sort_by(|a, b| {
        let ai = a.slug == "index";
        let bi = b.slug == "index";
        bi.cmp(&ai).then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    for p in pages {
        let active = if p.rel_path == current { " class=\"active\"" } else { "" };
        let icon = if page_icon(p) == "📄" { String::new() } else { format!("{} ", page_icon(p)) };
        h.push_str(&format!(
            "<li><a href=\"/page/{}\"{}>{}{}</a></li>",
            url_encode(&p.rel_path),
            active,
            icon,
            esc_html(&p.title)
        ));
    }
    h.push_str("</ul>");
    h
}

/// Rondt de pagina-shell: zijkbalk (zoekveld, git-badge, boom) + hoofdgedeelte.
/// `edit_link` is optionele HTML voor de Bewerk-knop in de paginabalk.
fn page_shell(
    wiki_root: &str,
    git_badge: &str,
    crumbs: String,
    edit_link: &str,
    tree: &DirNode,
    current: &str,
    body: String,
) -> String {
    format!(
        "<!doctype html><html lang=\"nl\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>Markdown Wiki</title><style>{}</style></head><body>\
<div id=\"layout\"><nav id=\"sidebar\">\
<h1>Markdown Wiki</h1><div class=\"path\">{}</div>{}\
<form action=\"/search\" method=\"get\"><input id=\"search\" type=\"search\" name=\"q\" placeholder=\"Zoek in de wiki…\" autocomplete=\"off\"></form>\
<button id=\"toggle\">☰ Menu</button>\
<div id=\"tree\">{}</div>\
</nav><main id=\"main\"><div id=\"pagebar\">{}{}</div>{}\
</main></div>\
<script>{}</script></body></html>",
        STYLE,
        esc_html(wiki_root),
        git_badge,
        tree_html(tree, current),
        crumbs,
        &format!("{}{}", edit_link, EXPORT_LINK_HTML),
        body,
        SCRIPT,
    )
}

fn git_badge_html(root: &Path) -> String {
    match git_repo_info(root) {
        Some((branch, commit)) => format!(
            "<div class=\"gitbadge\">⎇ {} · {}</div>",
            esc_html(&branch),
            esc_html(&commit)
        ),
        None => String::new(),
    }
}

fn edit_link_html(rel: &str) -> String {
    format!(
        "<a class=\"editlink\" href=\"/edit/{}\">✏️ Bewerken</a> <a class=\"editlink\" href=\"/edit/{}?editor=tui\" title=\"Bewerken met de Toast UI Editor\">📝 Toast UI</a>",
        url_encode(rel),
        url_encode(rel)
    )
}

/// Knop voor nieuwe pagina of map, verwijst naar het aanmaakformulier.
/// V14: plus een import-knop (bestand uit de wiki-map kiezen en uploaden).
fn new_link_html(dir: &str) -> String {
    format!(
        "<a class=\"editlink\" href=\"/new?dir={}\" title=\"Nieuwe pagina of map aanmaken\">➕ Nieuw</a> <a class=\"editlink\" href=\"/import?dir={}\" title=\"Bestand in de wiki importeren\">📥 Importeren</a>",
        query_encode(dir),
        query_encode(dir)
    )
}

/// Formulier voor een nieuwe pagina of een nieuwe map.
fn render_new_form(wiki: &Wiki, tree: &DirNode, dir: &str, git_badge: &str) -> String {
    let shown_dir = if dir.trim().is_empty() {
        "wiki-hoofdmap".to_string()
    } else {
        dir.to_string()
    };
    // Ongeldige dirs toon je niet in het formulier; aanmaken valideert opnieuw.
    let safe_dir = if dir.starts_with('/') || dir.contains("..") { "" } else { dir };
    let content = format!(
        "<div id=\"content\"><h1>Nieuw</h1>\
<p>Aanmaken in: <code>{}</code></p>\
<form class=\"editform newform\" action=\"/new\" method=\"get\">\
<fieldset><legend>Nieuwe pagina (.md)</legend>\
<input type=\"hidden\" name=\"dir\" value=\"{}\">\
<input type=\"text\" name=\"name\" placeholder=\"Naam van de pagina\" required autofocus>\
<div class=\"bar\"><button class=\"btn btn-primary\" type=\"submit\">📄 Pagina aanmaken</button></div>\
</fieldset></form>\
<form class=\"editform newform\" action=\"/mkdir\" method=\"post\">\
<fieldset><legend>Nieuwe map</legend>\
<input type=\"hidden\" name=\"dir\" value=\"{}\">\
<input type=\"text\" name=\"name\" placeholder=\"Naam van de map\" required>\
<div class=\"bar\"><button class=\"btn\" type=\"submit\">📁 Map aanmaken</button></div>\
</fieldset></form>\
</div>",
        esc_html(&shown_dir),
        esc_html(safe_dir),
        esc_html(safe_dir),
    );
    page_shell(&wiki.root.display().to_string(), git_badge, breadcrumbs(None), "", tree, "", content)
}

fn render_page(wiki: &Wiki, pages: &[Page], tree: &DirNode, page: &Page, git_badge: &str) -> String {
    let rel_dir = dir_of(&page.rel_path);
    let body = render_markdown(&page.body, pages, rel_dir, wiki);
    let mut back = String::new();
    let links = wiki.backlinks(pages, page);
    if !links.is_empty() {
        back.push_str("<div class=\"backlinks\"><h2>Verwijzigingen naar deze pagina</h2><ul>");
        for (title, path, ctx) in links {
            back.push_str(&format!(
                "<li><a href=\"/page/{}\">{}</a><span class=\"ctx\">…{}…</span></li>",
                url_encode(&path),
                esc_html(&title),
                ctx
            ));
        }
        back.push_str("</ul></div>");
    }
    // Git: laatste wijziging van deze pagina (optioneel)
    let git_line = match git_last_change(&wiki.root, &page.rel_path) {
        Some((date, author)) => format!(
            "<div class=\"gitline\">Laatst gewijzigd: {} door {}</div>",
            esc_html(&date),
            esc_html(&author)
        ),
        None => String::new(),
    };
    let content = format!("<div id=\"content\">{}</div>{}{}", body, git_line, back);
    page_shell(
        &wiki.root.display().to_string(),
        git_badge,
        breadcrumbs(Some(&page.rel_path)),
        &format!("{}{}", edit_link_html(&page.rel_path), new_link_html(rel_dir)),
        tree,
        &page.rel_path,
        content,
    )
}

/// V6: ArchiMate-exchange-XML (.xml in de wikimap) als diagram-pagina.
/// Kan de XML niet als ArchiMate herkend worden, dan volgt een nette code-weergave.
fn render_archimate_page(
    wiki: &Wiki,
    tree: &DirNode,
    page: &Page,
    git_badge: &str,
) -> String {
    let rel_dir = dir_of(&page.rel_path);
    let raw_url = format!("/raw/{}", url_encode(&page.rel_path));
    let content = if looks_like_archimate(&page.body) {
        format!(
            "<div id=\"content\"><h1>🗺 {}</h1>\
<p>ArchiMate-model (exchange-XML). De views worden in de browser gerenderd.</p>\
<div id=\"archimate-views\" data-src=\"{}\">\
<p style=\"color:#c33\">ArchiMate-renderen mislukt: JavaScript staat uit, of <code>assets/archimate-renderer.min.js</code> ontbreekt.</p>\
</div>\
<script src=\"/assets/archimate-renderer.min.js\"></script>\
<script>(function(){{\
var box=document.getElementById('archimate-views');\
box.textContent='Model laden…';\
fetch(box.dataset.src).then(function(r){{return r.text();}}).then(function(xml){{\
var rd=new window.ArchiMateRenderer.ArchiMateRenderer();\
rd.loadXml(xml);\
var views=rd.getViews();\
box.textContent='';\
views.forEach(function(v){{\
var h=document.createElement('h2');\
h.textContent=v.name||v.id||'View';\
var d=document.createElement('div');\
d.className='archimate-view';\
d.style.cssText='overflow-x:auto;border:1px solid var(--border,#ccc);border-radius:8px;padding:12px;margin:12px 0';\
var svg=rd.renderView(v);\
d.innerHTML=svg;\
var s=d.querySelector('svg');\
if(s){{s.removeAttribute('width');s.removeAttribute('height');s.style.maxWidth='100%';s.style.height='auto';}}\
box.appendChild(h);box.appendChild(d);\
}});\
}}).catch(function(err){{\
box.innerHTML='<p style=\"color:#c33\">ArchiMate-renderen mislukt: '+String(err)+'</p>';\
}});\
}})();</script></div>"
            ,
            esc_html(&page.title),
            raw_url
        )
    } else {
        format!(
            "<div id=\"content\"><h1>{}</h1>\
<p>Dit XML-bestand lijkt geen ArchiMate-exchange-model; hier is de ruwe inhoud:</p>\
<pre><code>{}</code></pre></div>",
            esc_html(&page.title),
            esc_html(&page.body)
        )
    };
    page_shell(
        &wiki.root.display().to_string(),
        git_badge,
        breadcrumbs(Some(&page.rel_path)),
        &new_link_html(rel_dir),
        tree,
        &page.rel_path,
        content,
    )
}

/// V8: .docx/.xlsx-bestanden in de wikimap als viewer-pagina.
/// De server levert het bestand via /raw/; de browser rendert met lokale
/// assets (docx-preview + jszip, SheetJS; MIT/Apache-2.0, geen CDN).
fn render_office_page(wiki: &Wiki, tree: &DirNode, page: &Page, git_badge: &str) -> String {
    let rel_dir = dir_of(&page.rel_path);
    let raw_url = format!("/raw/{}", url_encode(&page.rel_path));
    let (icon, soort) = if page.is_docx {
        ("📘", "Word-document")
    } else if page.is_pdf {
        ("📕", "PDF-document")
    } else {
        ("📊", "Spreadsheet")
    };
    // V11/V12: conversieknop voor .docx en .pdf; maakt naam.md naast het origineel (server bouwt
    // de doelpaden, de browser converteert met mammoth resp. pdf.js en slaat op via /save).
    let md_bar = if page.is_docx || page.is_pdf {
        let suffix = if page.is_docx { ".docx" } else { ".pdf" };
        let md_rel = format!(
            "{}.md",
            page.rel_path.strip_suffix(suffix).unwrap_or(&page.rel_path)
        );
        format!(
            "<p><button class=\"btn\" id=\"mkmd\" data-rel=\"{}\" data-raw=\"{}\" data-edit=\"{}\">📝 Markdown-versie maken</button> <span class=\"hint\">maakt <code>{}</code> naast het origineel en opent die in de editor</span></p>",
            esc_html(&md_rel),
            format!("/raw/{}", url_encode(&md_rel)),
            format!("/edit/{}", url_encode(&md_rel)),
            esc_html(&md_rel)
        )
    } else {
        String::new()
    };
    let content = format!(
        "<div id=\"content\"><h1>{} {}</h1>\
<p>{} <code>{}</code>. De inhoud wordt in de browser gerenderd.</p>\
{}\
<div id=\"office-view\" data-src=\"{}\" data-kind=\"{}\">\
<p style=\"color:#c33\">Weergave mislukt: JavaScript staat uit, of de benodigde assets ontbreken.</p>\
</div></div>",
        icon,
        esc_html(&page.title),
        soort,
        esc_html(&page.rel_path),
        md_bar,
        raw_url,
        if page.is_docx { "docx" } else if page.is_pdf { "pdf" } else { "xlsx" }
    );
    // De viewerscripts: pdf.js voor .pdf, jszip + docx-preview voor .docx, SheetJS voor .xlsx.
    let scripts = if page.is_pdf {
        "<script src=\"/assets/pdf.min.js\"></script>\
<script>(function(){\
var box=document.getElementById('office-view');\
box.textContent='PDF laden…';\
if(window.pdfjsLib){window.pdfjsLib.GlobalWorkerOptions.workerSrc='/assets/pdf.worker.min.js';}\
fetch(box.dataset.src).then(function(r){return r.arrayBuffer();}).then(function(buf){\
return window.pdfjsLib.getDocument({data:buf}).promise;\
}).then(function(pdf){\
box.textContent='';\
var seq=Promise.resolve();\
for(var n=1;n<=pdf.numPages;n++){\
(function(i){seq=seq.then(function(){return pdf.getPage(i).then(function(pg){\
var vp=pg.getViewport({scale:1.5});\
var c=document.createElement('canvas');c.width=vp.width;c.height=vp.height;\
c.style.cssText='max-width:100%;height:auto;border:1px solid var(--border,#ccc);border-radius:8px;margin:8px 0;box-shadow:0 1px 3px rgba(0,0,0,.12)';\
box.appendChild(c);\
return pg.render({canvasContext:c.getContext('2d'),viewport:vp}).promise;\
});});})(n);\
}\
return seq;\
}).catch(function(err){\
box.innerHTML='<p style=\"color:#c33\">PDF-weergave mislukt: '+String(err)+'</p>';\
});\
function pdfToMarkdown(pdf){\
var pages=[],heights=[],seq=Promise.resolve();\
for(var n=1;n<=pdf.numPages;n++){\
(function(i){seq=seq.then(function(){return pdf.getPage(i).then(function(pg){\
return pg.getTextContent().then(function(tc){\
var lines={};\
tc.items.forEach(function(it){\
if(!it.str||!it.str.trim()){return;}\
var h=Math.abs(it.transform[3])||Math.abs(it.transform[0])||10;\
var key=String(Math.round(it.transform[5]/2)*2);\
(lines[key]=lines[key]||[]).push({x:it.transform[4],s:it.str,h:h});\
});\
var ys=Object.keys(lines).map(Number).sort(function(a,b){return b-a;});\
var pageLines=ys.map(function(y){\
var its=lines[String(y)].sort(function(a,b){return a.x-b.x;});\
return {text:its.map(function(o){return o.s;}).join('').replace(/\\s+/g,' ').trim(),h:Math.max.apply(null,its.map(function(o){return o.h;}))};\
}).filter(function(l){return l.text;});\
pageLines.forEach(function(l){heights.push(Math.round(l.h));});\
pages.push(pageLines);\
});\
});});})(n);\
}\
return seq.then(function(){\
var counts={};heights.forEach(function(h){counts[h]=(counts[h]||0)+1;});\
var body=10,best=0;Object.keys(counts).forEach(function(h){if(counts[h]>best){best=counts[h];body=+h;}});\
var md=[];\
pages.forEach(function(pageLines){\
pageLines.forEach(function(l){\
var m='';\
if(l.h>=body*1.9){m='# ';}else if(l.h>=body*1.45){m='## ';}else if(l.h>=body*1.2){m='### ';}\
if(m&&md.length&&!/^#{1,3} /.test(md[md.length-1])){md.push('');}\
md.push(m+l.text);md.push('');\
});\
if(md.length){md.push('');}\
});\
return md.join('\\n').replace(/\\n{3,}/g,'\\n\\n').trim()+'\\n';\
});\
}\
var mk=document.getElementById('mkmd');\
if(mk&&window.pdfjsLib){\
mk.addEventListener('click',function(){\
mk.disabled=true;mk.textContent='Converteren…';\
fetch(mk.dataset.raw).then(function(r){\
if(r.ok&&!confirm('Er bestaat al een markdown-versie van dit document. Overschrijven?')){\
throw new Error('geannuleerd');\
}\
return fetch(box.dataset.src);\
}).then(function(r){return r.arrayBuffer();}).then(function(buf){\
return window.pdfjsLib.getDocument({data:buf}).promise;\
}).then(function(pdf){\
return pdfToMarkdown(pdf);\
}).then(function(md){\
return fetch('/save',{method:'POST',headers:{'Content-Type':'application/x-www-form-urlencoded'},body:'rel='+encodeURIComponent(mk.dataset.rel)+'&content='+encodeURIComponent(md)});\
}).then(function(){\
location.href=mk.dataset.edit;\
}).catch(function(err){\
mk.disabled=false;mk.textContent='📝 Markdown-versie maken';\
if(String(err)!='Error: geannuleerd'){alert('Conversie mislukt: '+String(err));}\
});\
});\
}\
})();</script>"
    } else if page.is_docx {
        "<script src=\"/assets/jszip.min.js\"></script>\
<script src=\"/assets/docx-preview.min.js\"></script>\
<script src=\"/assets/mammoth.browser.min.js\"></script>\
<script>(function(){\
var box=document.getElementById('office-view');\
box.textContent='Document laden…';\
fetch(box.dataset.src).then(function(r){return r.arrayBuffer();}).then(function(buf){\
return window.docx.renderAsync(buf,box,null,{inWrapper:true});\
}).catch(function(err){\
box.innerHTML='<p style=\"color:#c33\">Docx-weergave mislukt: '+String(err)+'</p>';\
});\
var mk=document.getElementById('mkmd');\
if(mk&&window.mammoth){\
mk.addEventListener('click',function(){\
mk.disabled=true;mk.textContent='Converteren…';\
fetch(mk.dataset.raw).then(function(r){\
if(r.ok&&!confirm('Er bestaat al een markdown-versie van dit document. Overschrijven?')){\
throw new Error('geannuleerd');\
}\
return fetch(box.dataset.src);\
}).then(function(r){return r.arrayBuffer();}).then(function(buf){\
return window.mammoth.convertToMarkdown({arrayBuffer:buf});\
}).then(function(res){\
var md=res.value.replace(/!\\[[^\\]]*\\]\\(data:[^)]*\\)/g,'');\
return fetch('/save',{method:'POST',headers:{'Content-Type':'application/x-www-form-urlencoded'},body:'rel='+encodeURIComponent(mk.dataset.rel)+'&content='+encodeURIComponent(md)});\
}).then(function(){\
location.href=mk.dataset.edit;\
}).catch(function(err){\
mk.disabled=false;mk.textContent='📝 Markdown-versie maken';\
if(String(err)!='Error: geannuleerd'){alert('Conversie mislukt: '+String(err));}\
});\
});\
}\
})();</script>"
    } else {
        "<script src=\"/assets/xlsx.full.min.js\"></script>\
<script>(function(){\
var box=document.getElementById('office-view');\
box.textContent='Spreadsheet laden…';\
fetch(box.dataset.src).then(function(r){return r.arrayBuffer();}).then(function(buf){\
var wb=XLSX.read(buf,{type:'array'});\
box.textContent='';\
wb.SheetNames.forEach(function(name,i){\
var h=document.createElement('h2');h.textContent=name;box.appendChild(h);\
var d=document.createElement('div');d.className='sheet-wrap';\
d.style.cssText='overflow-x:auto;border:1px solid var(--border,#ccc);border-radius:8px;padding:8px;margin:8px 0';\
d.innerHTML=XLSX.utils.sheet_to_html(wb.Sheets[name],{header:''});\
box.appendChild(d);\
});\
}).catch(function(err){\
box.innerHTML='<p style=\"color:#c33\">Xlsx-weergave mislukt: '+String(err)+'</p>';\
});\
})();</script>"
    };
    page_shell(
        &wiki.root.display().to_string(),
        git_badge,
        breadcrumbs(Some(&page.rel_path)),
        &new_link_html(rel_dir),
        tree,
        &page.rel_path,
        format!("{}{}", content, scripts),
    )
}

fn render_dir(wiki: &Wiki, pages: &[Page], tree: &DirNode, dir_rel: &str, git_badge: &str) -> Option<String> {
    let wanted = if dir_rel.is_empty() {
        "index.md".to_string()
    } else {
        format!("{}/index.md", dir_rel)
    };
    if let Some(p) = pages.iter().find(|p| p.rel_path.eq_ignore_ascii_case(&wanted)) {
        return Some(render_page(wiki, pages, tree, p, git_badge));
    }
    static EMPTY: DirNode = DirNode { subdirs: BTreeMap::new(), pages: Vec::new() };
    let mut node = tree;
    let mut found = true;
    if !dir_rel.is_empty() {
        for part in dir_rel.split('/') {
            match node.subdirs.get(part) {
                Some(n) => node = n,
                None => {
                    found = false;
                    break;
                }
            }
        }
    }
    // Nette lege map (net aangemaakt, nog zonder pagina's) bestaat wel op schijf.
    let node = if found {
        node
    } else if !dir_rel.is_empty() && wiki.root.join(dir_rel).is_dir() {
        &EMPTY
    } else {
        return None;
    };
    let mut list = String::new();
    for (name, _sub) in &node.subdirs {
        list.push_str(&format!(
            "<a href=\"/dir/{}\">📁 {}/</a>",
            url_encode(&format!("{}/{}", dir_rel, name).trim_start_matches('/')),
            esc_html(name)
        ));
    }
    let mut pgs: Vec<&Page> = node.pages.iter().collect();
    pgs.sort_by_key(|p| p.title.to_lowercase());
    for p in pgs {
        let icon = page_icon(p);
        list.push_str(&format!(
            "<a href=\"/page/{}\">{} {}</a>",
            url_encode(&p.rel_path),
            icon,
            esc_html(&p.title)
        ));
    }
    let content = if list.is_empty() {
        "<div id=\"content\"><h1>Lege map</h1><p>Er zijn geen markdown-bestanden in deze map.</p></div>".to_string()
    } else {
        format!(
            "<div id=\"content\"><h1>{}</h1><p>Pagina's in deze map:</p><div class=\"startscreen\">{}</div></div>",
            esc_html(dir_rel),
            list
        )
    };
    Some(page_shell(
        &wiki.root.display().to_string(),
        git_badge,
        breadcrumbs(if dir_rel.is_empty() { None } else { Some(dir_rel) }),
        &new_link_html(dir_rel),
        tree,
        "",
        content,
    ))
}

fn render_start(wiki: &Wiki, pages: &[Page], tree: &DirNode, git_badge: &str) -> String {
    let mut list = String::new();
    for p in pages.iter().take(200) {
        let icon = page_icon(p);
        list.push_str(&format!(
            "<a href=\"/page/{}\">{} {} <small>{}</small></a>",
            url_encode(&p.rel_path),
            icon,
            esc_html(&p.title),
            esc_html(&p.rel_path)
        ));
    }
    let content = format!(
        "<div id=\"content\"><h1>Welkom bij de wiki</h1>\
<p>Deze map bevat geen <code>index.md</code> in de hoofdmap. Kies een pagina om te beginnen:</p>\
<div class=\"startscreen\">{}</div></div>",
        list
    );
    page_shell(&wiki.root.display().to_string(), git_badge, breadcrumbs(None), "", tree, "", content)
}

fn render_search(wiki: &Wiki, tree: &DirNode, q: &str, git_badge: &str) -> String {
    let pages: Vec<Page> = wiki
        .scan()
        .0
        .into_iter()
        .filter(|p| !(p.is_xml || p.is_docx || p.is_xlsx || p.is_pdf))
        .collect();
    let hits = search(&pages, q);
    let results = if q.trim().is_empty() {
        "<p>Typ een zoekterm in het zoekveld.</p>".to_string()
    } else if hits.is_empty() {
        format!("<p>Geen resultaten voor <strong>{}</strong>.</p>", esc_html(q.trim()))
    } else {
        format!(
            "<p>{} resultaat(en) voor <strong>{}</strong>:</p>{}",
            hits.len(),
            esc_html(q.trim()),
            hits.iter()
                .map(|h| format!(
                    "<div class=\"searchresult\"><a href=\"/page/{}\"><strong>{}</strong></a><div class=\"where\">{}</div><div class=\"snip\">{}</div></div>",
                    url_encode(&h.rel_path),
                    esc_html(&h.title),
                    esc_html(&h.rel_path),
                    h.snippet
                ))
                .collect::<String>()
        )
    };
    let content = format!("<div id=\"content\"><h1>Zoeken</h1>{}</div>", results);
    page_shell(&wiki.root.display().to_string(), git_badge, breadcrumbs(None), "", tree, "", content)
}

/// Editor-formulier (bestaande pagina of nieuwe pagina).
fn render_edit(
    wiki: &Wiki,
    tree: &DirNode,
    rel: &str,
    raw: &str,
    is_new: bool,
    git_badge: &str,
    tui: bool,
) -> String {
    let heading = if is_new { "Nieuwe pagina" } else { "Bewerken" };
    // Annuleren: bestaande pagina -> die pagina; nieuwe pagina -> de map (de pagina bestaat immers nog niet).
    let cancel_url = if is_new {
        let dir = dir_of(rel);
        if dir.is_empty() {
            "/".to_string()
        } else {
            format!("/dir/{}", url_encode(dir))
        }
    } else {
        format!("/page/{}", url_encode(rel))
    };
    // V10: wissellink tussen EasyMDE en Toast UI. Voor een nieuwe pagina loopt dit via /new,
    // want onder /edit/ bestaat de pagina nog niet.
    let switch_link = if tui {
        if is_new {
            format!(
                "<a class=\"editlink\" href=\"/new?name={}&dir={}\">✏️ EasyMDE gebruiken</a>",
                query_encode(&new_page_name(rel)),
                query_encode(dir_of(rel))
            )
        } else {
            format!("<a class=\"editlink\" href=\"/edit/{}\">✏️ EasyMDE gebruiken</a>", url_encode(rel))
        }
    } else if is_new {
        format!(
            "<a class=\"editlink\" href=\"/new?name={}&dir={}&editor=tui\">📝 Toast UI gebruiken</a>",
            query_encode(&new_page_name(rel)),
            query_encode(dir_of(rel))
        )
    } else {
        format!(
            "<a class=\"editlink\" href=\"/edit/{}?editor=tui\">📝 Toast UI gebruiken</a>",
            url_encode(rel)
        )
    };
    let (assets_html, init_js) = if tui {
        (
            r#"<link rel="stylesheet" href="/assets/toastui-editor.min.css">\
<link rel="stylesheet" href="/assets/toastui-editor-dark.min.css" media="(prefers-color-scheme:dark)">\
<script src="/assets/toastui-editor.min.js?v=10.1"></script>\
<script src="/assets/toastui-i18n-nl-nl.min.js"></script>"#,
            r#"(function(){
var ta=document.getElementById('editor');
if(ta&&window.toastui&&window.toastui.Editor){
ta.style.display='none';
var holder=document.createElement('div');
ta.parentNode.insertBefore(holder,ta);
var opts={el:holder,height:'70vh',initialEditType:'markdown',previewStyle:'vertical',initialValue:ta.value,usageStatistics:false,language:'nl-NL'};
var ed=new window.toastui.Editor(opts);
ta.closest('form').addEventListener('submit',function(){ta.value=ed.getMarkdown();});
}
})();"#
        )
    } else {
        (
            r#"<link rel="stylesheet" href="/assets/fontawesome.min.css">\
<link rel="stylesheet" href="/assets/easymde.min.css">\
<script src="/assets/easymde.min.js"></script>"#,
            r#"(function(){
var ta=document.getElementById('editor');
if(ta&&window.EasyMDE){
var mde=new EasyMDE({element:ta,spellChecker:false,status:false,
toolbar:['bold','italic','heading','|','unordered-list','ordered-list','checklist','|','link','image','quote','code','table','|','preview','side-by-side','|','guide']});
ta.closest('form').addEventListener('submit',function(){ta.value=mde.value();});
}
})();"#
        )
    };
    let content = format!(
        "<div id=\"content\"><h1>{} <small style=\"font-size:14px;color:var(--muted)\">{}</small></h1>\
<form class=\"editform\" method=\"post\" action=\"/save\">\
<input type=\"hidden\" name=\"rel\" value=\"{}\">\
<textarea id=\"editor\" name=\"content\" spellcheck=\"false\">{}</textarea>\
<div class=\"bar\">\
<button class=\"btn btn-primary\" type=\"submit\">💾 Opslaan</button>\
<a class=\"btn\" href=\"{}\">Annuleren</a>\
{} \
<span class=\"hint\">{} Je bewerkt rechtstreeks het bestand op schijf.</span>\
</div></form>\
<style>#main{{max-width:none;padding:24px 32px}}\
.EasyMDEContainer{{max-width:100%}}\
.EasyMDEContainer .CodeMirror{{width:100%}}\
.editor-preview-side{{max-height:70vh;overflow-y:auto}}\
.toastui-editor-defaultUI{{border:1px solid var(--border);border-radius:8px}}</style>\
{}\
<script>{}</script></div>",
        heading,
        esc_html(rel),
        esc_html(rel),
        esc_html(raw),
        cancel_url,
        switch_link,
        if is_new { "Nieuw bestand wordt aangemaakt in de wiki-map." } else { "" },
        assets_html,
        init_js
    );
    page_shell(&wiki.root.display().to_string(), git_badge, breadcrumbs(Some(rel)), "", tree, "", content)
}

/// V10: bestandsnaam zonder .md-extensie, voor de wissel-editor-link bij een nieuwe pagina.
fn new_page_name(rel: &str) -> String {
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
fn safe_rel(rel: &str) -> Option<String> {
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
fn safe_raw_rel(rel: &str) -> Option<(String, &'static str)> {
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
fn slugify_file(name: &str) -> String {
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
fn new_page_path(root: &Path, name: &str, dir: &str) -> Option<String> {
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
fn safe_new_dir(dir: &str, name: &str) -> Option<String> {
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
fn parse_form(body: &str) -> Vec<(String, String)> {
    body.split('&')
        .filter(|kv| !kv.is_empty())
        .map(|kv| match kv.find('=') {
            Some(i) => (url_decode(&kv[..i]), url_decode(&kv[i + 1..])),
            None => (url_decode(kv), String::new()),
        })
        .collect()
}

fn form_param<'a>(form: &'a [(String, String)], key: &str) -> Option<&'a str> {
    form.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// V10: true als de querystring `editor=tui` bevat (Toast UI Editor i.p.v. EasyMDE).
fn editor_param(query: &str) -> bool {
    let form = parse_form(query);
    matches!(form_param(&form, "editor"), Some("tui"))
}

// ---------------------------------------------------------------------------
// HTTP-server (std-only, thread-per-connection)
// ---------------------------------------------------------------------------

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

/// Statisch bestand met caching (voor de grote mermaid-bibliotheek).
fn respond_asset(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn respond_redirect(stream: &mut TcpStream, location: &str) {
    let head = format!(
        "HTTP/1.1 303 See Other\r\nLocation: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        location
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.flush();
}

/// Leest het volledige verzoek (headers + body volgens Content-Length).
/// V14: de body wordt ook als ruwe bytes teruggegeven (binaire uploads, bijv. pdf/docx).
fn read_request(stream: &mut TcpStream) -> Option<(String, String, String, Vec<u8>)> {
    const MAX: usize = 16 * 1024 * 1024;
    let mut data: Vec<u8> = Vec::with_capacity(8192);
    let mut tmp = [0u8; 8192];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        data.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_subsequence(&data, b"\r\n\r\n") {
            header_end = pos;
            break;
        }
        if data.len() > MAX {
            return None;
        }
    }
    let headers = String::from_utf8_lossy(&data[..header_end]).into_owned();
    let content_length: usize = headers
        .lines()
        .find_map(|l| {
            let l = l.to_ascii_lowercase();
            l.strip_prefix("content-length:")
                .and_then(|v| v.trim().parse::<usize>().ok())
        })
        .unwrap_or(0)
        .min(MAX);
    let mut body = data[header_end + 4..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_length);

    let mut lines = headers.lines();
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next().unwrap_or("/").to_string();
    Some((
        method,
        target,
        String::from_utf8_lossy(&body).into_owned(),
        body,
    ))
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn handle(stream: &mut TcpStream, wiki: &Arc<Wiki>) {
    let (method, target, body, raw_body) = match read_request(stream) {
        Some(r) => r,
        None => return,
    };
    let full = target.clone();
    let path = full.split('?').next().unwrap_or("/").to_string();
    let query_str = full.split_once('?').map(|(_, q)| q.to_string()).unwrap_or_default();

    // Statische bestanden (V4: mermaid; V6: generieke assets), vanuit de map waar de server draait.
    if method == "GET" || method == "HEAD" {
        if let Some(rest) = path.strip_prefix("/assets/") {
            // Alleen nette bestandsnamen: geen traversal, geen subpaden, geen verborgen bestanden.
            let ok = !rest.is_empty()
                && !rest.contains("..")
                && !rest.contains('/')
                && !rest.contains('\\')
                && !rest.starts_with('.');
            let ctype = match rest.rsplit('.').next() {
                Some("js") => Some("application/javascript; charset=utf-8"),
                Some("css") => Some("text/css; charset=utf-8"),
                Some("xml") => Some("application/xml; charset=utf-8"),
                Some("svg") => Some("image/svg+xml"),
                Some("png") => Some("image/png"),
                Some("woff2") => Some("font/woff2"),
                Some("json") => Some("application/json; charset=utf-8"),
                _ => None,
            };
            match (ok, ctype) {
                (true, Some(ct)) => {
                    let file = std::env::current_dir()
                        .ok()
                        .and_then(|cwd| fs::read(cwd.join("assets").join(rest)).ok());
                    match file {
                        Some(body) => {
                            respond_asset(stream, "200 OK", ct, &body);
                            return;
                        }
                        None => {
                            let msg = format!("assets/{} ontbreekt (start de server vanuit de projectmap)", rest);
                            respond(stream, "404 Not Found", "text/plain; charset=utf-8", msg.as_bytes());
                            return;
                        }
                    }
                }
                _ => {
                    respond(stream, "404 Not Found", "text/plain; charset=utf-8", b"ongeldig asset-pad");
                    return;
                }
            }
        }
    }

    // Live opnieuw inlezen: wijzigingen zijn direct zichtbaar.
    let (pages, tree) = wiki.scan();
    let badge = git_badge_html(&wiki.root);

    match (method.as_str(), path.as_str()) {
        ("GET", "/") | ("HEAD", "/") => {
            let body = match render_dir(wiki, &pages, &tree, "", &badge) {
                Some(h) => h,
                None => render_start(wiki, &pages, &tree, &badge),
            };
            respond(stream, "200 OK", "text/html; charset=utf-8", body.as_bytes());
        }
        ("GET", "/search") | ("HEAD", "/search") => {
            let q = parse_form(&query_str)
                .iter()
                .find(|(k, _)| k == "q")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let body = render_search(wiki, &tree, &q, &badge);
            respond(stream, "200 OK", "text/html; charset=utf-8", body.as_bytes());
        }
        // V13: statische site genereren in de buurmap site/
        ("GET", "/export") | ("HEAD", "/export") => match export_site(wiki) {
            Ok((n, dir)) => {
                let body = render_export_result(wiki, &tree, n, &dir, &badge);
                respond(stream, "200 OK", "text/html; charset=utf-8", body.as_bytes());
            }
            Err(e) => respond(
                stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                format!("Export mislukt: {}", e).as_bytes(),
            ),
        },
        // V14: importformulier (bestand kiezen en uploaden)
        ("GET", "/import") | ("HEAD", "/import") => {
            let form = parse_form(&query_str);
            let dir = form_param(&form, "dir").unwrap_or("");
            let body = render_import_form(wiki, &tree, dir, &badge);
            respond(stream, "200 OK", "text/html; charset=utf-8", body.as_bytes());
        }
        // V14: het bestand zelf (raw bytes in de body, naam en map in de querystring)
        ("POST", p) if p.starts_with("/import") => {
            let form = parse_form(&query_str);
            let dir = form_param(&form, "dir").unwrap_or("");
            let name = form_param(&form, "name").unwrap_or("");
            match safe_import(dir, name) {
                Some(rel) => {
                    let abs = wiki.root.join(&rel);
                    if let Some(parent) = abs.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    match fs::write(&abs, &raw_body) {
                        Ok(()) => respond(stream, "200 OK", "text/plain; charset=utf-8", rel.as_bytes()),
                        Err(_) => respond(stream, "500 Internal Server Error", "text/plain; charset=utf-8", b"Kan bestand niet opslaan"),
                    }
                }
                None => respond(stream, "400 Bad Request", "text/plain; charset=utf-8", b"Ongeldig bestand of pad"),
            }
        }
        ("GET", p) if p.starts_with("/page/") => {
            let rel = url_decode(p.strip_prefix("/page/").unwrap_or(""));
            match pages.iter().find(|pg| pg.rel_path == rel) {
                Some(pg) if pg.is_xml => respond(
                    stream,
                    "200 OK",
                    "text/html; charset=utf-8",
                    render_archimate_page(wiki, &tree, pg, &badge).as_bytes(),
                ),
                // V8: .docx/.xlsx als viewer-pagina (rendering in de browser).
                Some(pg) if pg.is_docx || pg.is_xlsx || pg.is_pdf => respond(
                    stream,
                    "200 OK",
                    "text/html; charset=utf-8",
                    render_office_page(wiki, &tree, pg, &badge).as_bytes(),
                ),
                Some(pg) => respond(
                    stream,
                    "200 OK",
                    "text/html; charset=utf-8",
                    render_page(wiki, &pages, &tree, pg, &badge).as_bytes(),
                ),
                None => respond(
                    stream,
                    "404 Not Found",
                    "text/html; charset=utf-8",
                    format!(
                        "<!doctype html><meta charset=\"utf-8\"><body><h1>404</h1><p>Pagina '{}' bestaat niet.</p><a href=\"/\">Terug naar de wiki</a>",
                        esc_html(&rel)
                    )
                    .as_bytes(),
                ),
            }
        }
        ("GET", p) if p.starts_with("/dir/") => {
            let dir = url_decode(p.strip_prefix("/dir/").unwrap_or(""));
            match render_dir(wiki, &pages, &tree, &dir, &badge) {
                Some(h) => respond(stream, "200 OK", "text/html; charset=utf-8", h.as_bytes()),
                None => respond(
                    stream,
                    "404 Not Found",
                    "text/html; charset=utf-8",
                    b"<!doctype html><meta charset=\"utf-8\"><body><h1>404</h1><p>Map bestaat niet.</p>",
                ),
            }
        }
        // V6/V8: ruwe bestanden uit de wikimap (.xml, .docx, .xlsx), voor rendering in de browser.
        ("GET", p) if p.starts_with("/raw/") => {
            let rel = url_decode(p.strip_prefix("/raw/").unwrap_or(""));
            match safe_raw_rel(&rel) {
                Some((safe, ctype)) => match fs::read(wiki.root.join(&safe)) {
                    Ok(body) => {
                        respond_asset(stream, "200 OK", ctype, &body);
                    }
                    Err(_) => respond(
                        stream,
                        "404 Not Found",
                        "text/plain; charset=utf-8",
                        b"Bestand bestaat niet.",
                    ),
                },
                None => respond(
                    stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    b"Ongeldig pad.",
                ),
            }
        }
        // V3: bestaande pagina bewerken
        ("GET", p) if p.starts_with("/edit/") => {
            let rel = url_decode(p.strip_prefix("/edit/").unwrap_or(""));
            match (safe_rel(&rel), pages.iter().find(|pg| pg.rel_path == rel)) {
                (Some(rel), Some(_)) => match fs::read_to_string(wiki.root.join(&rel)) {
                    Ok(raw) => respond(
                        stream,
                        "200 OK",
                        "text/html; charset=utf-8",
                        render_edit(wiki, &tree, &rel, &raw, false, &badge, editor_param(&query_str))
                            .as_bytes(),
                    ),
                    Err(_) => respond(stream, "500 Internal Server Error", "text/plain; charset=utf-8", b"Kan bestand niet lezen"),
                },
                _ => respond(stream, "404 Not Found", "text/html; charset=utf-8", b"<!doctype html><meta charset=\"utf-8\"><body><h1>404</h1><p>Pagina bestaat niet.</p>"),
            }
        }
        // V3/V5: nieuwe pagina aanmaken (?name=...&dir=...); zonder name -> formulier
        ("GET", "/new") => {
            let form = parse_form(&query_str);
            let name = form_param(&form, "name").unwrap_or("");
            let dir = form_param(&form, "dir").unwrap_or("");
            if name.trim().is_empty() {
                respond(
                    stream,
                    "200 OK",
                    "text/html; charset=utf-8",
                    render_new_form(wiki, &tree, dir, &badge).as_bytes(),
                );
                return;
            }
            match new_page_path(&wiki.root, name, dir) {
                Some(rel) => {
                    let title = name.trim();
                    let raw = format!("# {}\n\n", title);
                    respond(
                        stream,
                        "200 OK",
                        "text/html; charset=utf-8",
                        render_edit(wiki, &tree, &rel, &raw, true, &badge, editor_param(&query_str))
                            .as_bytes(),
                    );
                }
                None => respond(stream, "400 Bad Request", "text/html; charset=utf-8", b"<!doctype html><meta charset=\"utf-8\"><body><h1>Ongeldige naam</h1><a href=\"/\">Terug</a>"),
            }
        }
        // V3: opslaan (POST)
        ("POST", "/save") => {
            let form = parse_form(&body);
            let rel = form_param(&form, "rel").unwrap_or("");
            let content = form_param(&form, "content").unwrap_or("");
            match safe_rel(rel) {
                Some(rel) => {
                    let abs = wiki.root.join(&rel);
                    if let Some(parent) = abs.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    match fs::write(&abs, content) {
                        Ok(()) => respond_redirect(stream, &format!("/page/{}", url_encode(&rel))),
                        Err(_) => respond(stream, "500 Internal Server Error", "text/plain; charset=utf-8", b"Kan bestand niet opslaan"),
                    }
                }
                None => respond(stream, "400 Bad Request", "text/plain; charset=utf-8", b"Ongeldig pad"),
            }
        }
        // V5: nieuwe map aanmaken (POST)
        ("POST", "/mkdir") => {
            let form = parse_form(&body);
            let dir = form_param(&form, "dir").unwrap_or("");
            let name = form_param(&form, "name").unwrap_or("");
            match safe_new_dir(dir, name) {
                Some(rel) => {
                    match fs::create_dir_all(wiki.root.join(&rel)) {
                        Ok(()) => respond_redirect(stream, &format!("/dir/{}", url_encode(&rel))),
                        Err(_) => respond(stream, "500 Internal Server Error", "text/plain; charset=utf-8", b"Kan map niet aanmaken"),
                    }
                }
                None => respond(stream, "400 Bad Request", "text/plain; charset=utf-8", b"Ongeldige naam"),
            }
        }
        ("GET", _) | ("HEAD", _) => respond(
            stream,
            "404 Not Found",
            "text/html; charset=utf-8",
            b"<!doctype html><meta charset=\"utf-8\"><body><h1>404</h1><a href=\"/\">Terug naar de wiki</a>",
        ),
        _ => respond(stream, "405 Method Not Allowed", "text/plain; charset=utf-8", b"Method not allowed"),
    }
}

// ---------------------------------------------------------------------------
// V13: statische site genereren
// ---------------------------------------------------------------------------

/// V13: knop in de paginabalk die de statische site genereert (route /export).
const EXPORT_LINK_HTML: &str = " <a class=\"editlink\" href=\"/export\" title=\"Genereer een statische website in de buurmap site/\">🌐 Statische site</a>";

/// Uitvoerpad van een pagina in de statische site: .md -> .html.
/// Bijlagen (pdf/docx/xlsx/xml) worden gekopieerd en krijgen hun viewer ernaast als .html.
fn page_out_file(rel: &str) -> String {
    if is_markdown(rel) {
        format!("{}.html", rel.strip_suffix(".md").unwrap_or(rel))
    } else {
        format!("{}.html", rel)
    }
}

/// Aantal ../-stappen van een uitvoerbestand naar de hoofdmap van de statische site.
fn rel_prefix(out: &str) -> String {
    "../".repeat(out.matches('/').count())
}

/// Relatief pad van het ene uitvoerbestand naar het andere (beide binnen site/).
fn rel_href(from_out: &str, to_out: &str) -> String {
    let f: Vec<&str> = from_out.split('/').collect();
    let t: Vec<&str> = to_out.split('/').collect();
    let mut common = 0usize;
    while common + 1 < f.len() && common + 1 < t.len() && f[common] == t[common] {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..f.len().saturating_sub(1) {
        parts.push("..".to_string());
    }
    for seg in &t[common..] {
        parts.push((*seg).to_string());
    }
    parts.join("/")
}

/// Verwijdert alle editlink-ankers (bewerken/new/export werken alleen in de wiki zelf).
fn strip_editlinks(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    loop {
        match rest.find("<a class=\"editlink\"") {
            Some(i) => {
                out.push_str(&rest[..i]);
                match rest[i..].find("</a>") {
                    Some(j) => rest = &rest[i + j + 4..],
                    None => {
                        out.push_str(&rest[i..]);
                        break;
                    }
                }
            }
            None => {
                out.push_str(rest);
                break;
            }
        }
    }
    out
}

/// Herschrijft één absolute url uit de dynamische site naar een statische, relatieve verwijzing.
fn rewrite_url(url: &str, prefix: &str, from_out: &str) -> String {
    if let Some(r) = url.strip_prefix("/page/") {
        let rel = url_decode(r);
        rel_href(from_out, &page_out_file(&rel))
    } else if let Some(r) = url.strip_prefix("/dir/") {
        let d = url_decode(r);
        if d.is_empty() {
            rel_href(from_out, "index.html")
        } else {
            rel_href(from_out, &format!("{}/index.html", d))
        }
    } else if let Some(r) = url.strip_prefix("/raw/") {
        rel_href(from_out, &url_decode(r))
    } else if let Some(r) = url.strip_prefix("/assets/") {
        format!("{}assets/{}", prefix, r)
    } else if let Some(r) = url.strip_prefix("/edit/") {
        let rel = url_decode(r);
        if is_markdown(&rel) {
            rel_href(from_out, &page_out_file(&rel))
        } else {
            "#".to_string()
        }
    } else if url.starts_with("/new") {
        "#".to_string()
    } else if url.starts_with("/search") {
        format!("{}zoek.html", prefix)
    } else if url == "/" {
        format!("{}index.html", prefix)
    } else {
        url.to_string()
    }
}

/// Maakt server-HTML geschikt voor de statische site: relatieve links, geen
/// zoekformulier, geen editknoppen. `out` is het uitvoerpad binnen site/.
fn staticize(html: &str, out: &str) -> String {
    let prefix = rel_prefix(out);
    let mut s = strip_editlinks(html);
    // Zoekformulier werkt niet zonder server; vervang het door een link naar zoek.html.
    let search_form = "<form action=\"/search\" method=\"get\"><input id=\"search\" type=\"search\" name=\"q\" placeholder=\"Zoek in de wiki…\" autocomplete=\"off\"></form>";
    s = s.replace(
        search_form,
        &format!("<a id=\"search\" href=\"{}zoek.html\">🔍 Zoeken</a>", prefix),
    );
    // De conversieknop (docx/pdf -> markdown) heeft de /save-route nodig; weglaten.
    while let Some(i) = s.find("<p><button class=\"btn\" id=\"mkmd\"") {
        let tail = &s[i..];
        match tail.find("</p>") {
            Some(j) => {
                s = format!("{}{}", &s[..i], &tail[j + 4..]);
            }
            None => break,
        }
    }
    // Alle attributen met een absolute url (=\"/...\" of ='/...') herschrijven.
    let mut res = String::with_capacity(s.len() + 256);
    let mut rest = s.as_str();
    loop {
        let mut best: Option<(usize, char)> = None;
        for (marker, quote) in [("=\"/", '"'), ("='/", '\'')] {
            if let Some(i) = rest.find(marker) {
                if best.map_or(true, |(b, _)| i < b) {
                    best = Some((i, quote));
                }
            }
        }
        match best {
            Some((i, quote)) => {
                let start = i + 2; // de `/` hoort bij de url, anders herkent rewrite_url hem niet
                res.push_str(&rest[..start]);
                let tail = &rest[start..];
                match tail.find(quote) {
                    Some(j) => {
                        let url = &tail[..j];
                        res.push_str(&rewrite_url(url, &prefix, out));
                        res.push(quote);
                        rest = &tail[j + 1..];
                    }
                    None => {
                        res.push_str(tail);
                        break;
                    }
                }
            }
            None => {
                res.push_str(rest);
                break;
            }
        }
    }
    res
}

/// Verzamelt alle submappen van de boom (relatieve paden).
fn collect_dirs(node: &DirNode, prefix: &str, out: &mut Vec<String>) {
    for (name, sub) in &node.subdirs {
        let p = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", prefix, name)
        };
        out.push(p.clone());
        collect_dirs(sub, &p, out);
    }
}

/// Escape een string als inhoud van een JavaScript-string (zoekindex).
fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            '\n' | '\r' | '\t' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Statische zoekpagina: filtert client-side op de index in zoekdata.js
/// (inline data i.p.v. fetch, zodat het ook vanaf schijf werkt).
fn zoekpage_html() -> String {
    format!(
        "<!doctype html><html lang=\"nl\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>Zoeken · Markdown Wiki</title><style>{}</style></head><body>\
<div id=\"layout\"><main id=\"main\" style=\"max-width:800px;margin:0 auto;padding:24px\">\
<h1>Zoeken in de site</h1>\
<input id=\"q\" type=\"search\" placeholder=\"Zoekterm…\" style=\"width:100%;padding:8px\" autofocus>\
<div id=\"results\" style=\"margin-top:16px\"></div>\
</main></div>\
<script src=\"zoekdata.js\"></script>\
<script>(function(){{\
var q=document.getElementById('q'),r=document.getElementById('results');\
function esc(s){{return s.replace(/[&<>]/g,function(m){{return {{'&':'&amp;','<':'&lt;','>':'&gt;'}}[m];}});}}\
function run(){{\
var t=q.value.toLowerCase(),out='';\
(window.ZOEK||[]).forEach(function(p){{\
if(!t||p.t.toLowerCase().indexOf(t)>=0||p.b.toLowerCase().indexOf(t)>=0){{\
out+='<div style=\"margin:8px 0\"><a href=\"'+p.p+'\"><strong>'+esc(p.t)+'</strong></a></div>';\
}}\
}});\
r.innerHTML=out||'<p>Geen resultaten.</p>';\
}}\
q.addEventListener('input',run);run();\
}})();</script></body></html>",
        STYLE
    )
}

/// V13: genereert de complete statische site in de buurmap site/.
/// Geeft (aantal pagina's, pad van de site-map) terug.
fn export_site(wiki: &Wiki) -> std::io::Result<(usize, String)> {
    let (pages, tree) = wiki.scan();
    let site = wiki
        .root
        .parent()
        .map(|p| p.join("site"))
        .unwrap_or_else(|| wiki.root.join("site"));
    // Een nieuwe export vervangt de vorige site-map volledig.
    if site.exists() {
        fs::remove_dir_all(&site)?;
    }
    fs::create_dir_all(&site)?;
    // Assets meekopiëren zodat de site ook offline werkt.
    if let Ok(cwd) = std::env::current_dir() {
        let a = cwd.join("assets");
        if a.is_dir() {
            let dst = site.join("assets");
            fs::create_dir_all(&dst)?;
            for e in fs::read_dir(&a)? {
                let e = e?;
                if e.path().is_file() {
                    fs::copy(e.path(), dst.join(e.file_name()))?;
                }
            }
        }
    }
    let badge = git_badge_html(&wiki.root);
    let mut count = 0usize;
    // 1. Alle pagina's: markdown als .html, bijlagen gekopieerd met viewer ernaast.
    for p in &pages {
        let out = page_out_file(&p.rel_path);
        let dir = dir_of(&out);
        if !dir.is_empty() {
            fs::create_dir_all(site.join(dir))?;
        }
        if !is_markdown(&p.rel_path) {
            fs::copy(wiki.root.join(&p.rel_path), site.join(&p.rel_path))?;
        }
        let html = if p.is_xml {
            render_archimate_page(wiki, &tree, p, &badge)
        } else if p.is_docx || p.is_xlsx || p.is_pdf {
            render_office_page(wiki, &tree, p, &badge)
        } else {
            render_page(wiki, &pages, &tree, p, &badge)
        };
        fs::write(site.join(&out), staticize(&html, &out))?;
        count += 1;
    }
    // 2. Map-overzichten en startpagina (index.md heeft voorrang op een overzicht).
    let mut dirs = Vec::new();
    collect_dirs(&tree, "", &mut dirs);
    dirs.push(String::new()); // de hoofdmap
    for d in &dirs {
        let index_rel = if d.is_empty() {
            "index.md".to_string()
        } else {
            format!("{}/index.md", d)
        };
        if pages.iter().any(|p| p.rel_path.eq_ignore_ascii_case(&index_rel)) {
            continue;
        }
        let html = match render_dir(wiki, &pages, &tree, d, &badge) {
            Some(h) => h,
            None if d.is_empty() => render_start(wiki, &pages, &tree, &badge),
            None => continue,
        };
        let out = if d.is_empty() {
            "index.html".to_string()
        } else {
            format!("{}/index.html", d)
        };
        let dir = dir_of(&out);
        if !dir.is_empty() {
            fs::create_dir_all(site.join(dir))?;
        }
        fs::write(site.join(&out), staticize(&html, &out))?;
        count += 1;
    }
    // 3. Zoekpagina met inline index (alleen markdown-pagina's zijn doorzoekbaar).
    let mut data = String::from("window.ZOEK=[");
    for p in pages.iter().filter(|p| is_markdown(&p.rel_path)) {
        data.push_str(&format!(
            "{{\"t\":{},\"p\":{},\"b\":{}}},",
            json_str(&p.title),
            json_str(&page_out_file(&p.rel_path)),
            json_str(&p.body)
        ));
    }
    data.push_str("];");
    fs::write(site.join("zoekdata.js"), data)?;
    fs::write(site.join("zoek.html"), zoekpage_html())?;
    Ok((count, site.display().to_string()))
}

/// Resultaatpagina na het genereren van de statische site.
fn render_export_result(
    wiki: &Wiki,
    tree: &DirNode,
    count: usize,
    dir: &str,
    git_badge: &str,
) -> String {
    let content = format!(
        "<div id=\"content\"><h1>Statische site gegenereerd</h1>\
<p>Er zijn <strong>{}</strong> pagina's weggeschreven naar <code>{}</code>.</p>\
<p>Open <code>index.html</code> in die map in je browser, of zet de map ergens online. \
Zoeken werkt via <code>zoek.html</code>; bewerken kan alleen in de wiki zelf.</p>\
<p><a class=\"btn\" href=\"/\">Terug naar de wiki</a></p></div>",
        count,
        esc_html(dir)
    );
    page_shell(
        &wiki.root.display().to_string(),
        git_badge,
        breadcrumbs(None),
        "",
        tree,
        "",
        content,
    )
}

// ---------------------------------------------------------------------------
// V14: bestanden importeren (upload)
// ---------------------------------------------------------------------------

/// V14: importformulier. De browser leest het bestand als bytes en POST ze
/// naar /import?dir=...&name=...; de server schrijft ze weg en geeft het
/// doelpad terug als platte tekst (geen redirects volgen in fetch, dus de
/// browser stuurt zichzelf door).
fn render_import_form(wiki: &Wiki, tree: &DirNode, dir: &str, git_badge: &str) -> String {
    let shown_dir = if dir.trim().is_empty() {
        "wiki-hoofdmap".to_string()
    } else {
        dir.to_string()
    };
    // Ongeldige dirs toon je niet in het formulier; import valideert opnieuw.
    let safe_dir = if dir.starts_with('/') || dir.contains("..") { "" } else { dir };
    let cancel_url = if safe_dir.trim().is_empty() {
        "/".to_string()
    } else {
        format!("/dir/{}", url_encode(safe_dir))
    };
    let content = format!(
        "<div id=\"content\"><h1>Importeren</h1>\
<p>Bestand importeren in: <code>{}</code>. Toegestaan: <code>.md</code>, <code>.markdown</code>, <code>.xml</code>, <code>.docx</code>, <code>.xlsx</code>, <code>.pdf</code>; maximaal 16 MB.</p>\
<form class=\"editform newform\" id=\"impform\">\
<fieldset><legend>Bestand kiezen</legend>\
<input type=\"hidden\" id=\"impdir\" value=\"{}\">\
<input type=\"file\" id=\"impfile\" required autofocus>\
<div class=\"bar\"><button class=\"btn btn-primary\" type=\"submit\">📥 Importeren</button> \
<a class=\"btn\" href=\"{}\">Annuleren</a></div>\
<p class=\"hint\" id=\"impmsg\"></p>\
</fieldset></form>\
<script>(function(){{\
var f=document.getElementById('impform'),i=document.getElementById('impfile'),m=document.getElementById('impmsg');\
f.addEventListener('submit',function(e){{\
e.preventDefault();\
var file=i.files[0];\
if(!file){{return;}}\
if(file.size>16*1024*1024){{m.textContent='Bestand is groter dan 16 MB.';return;}}\
var dir=document.getElementById('impdir').value;\
var url='/import?dir='+encodeURIComponent(dir)+'&name='+encodeURIComponent(file.name);\
m.textContent='Uploaden…';\
fetch(url,{{method:'POST',body:file}}).then(function(r){{\
if(!r.ok){{return r.text().then(function(t){{throw new Error(t||'Import mislukt');}});}}\
return r.text();\
}}).then(function(rel){{\
if(rel){{location.href='/page/'+encodeURIComponent(rel);}}\
}}).catch(function(err){{\
m.textContent='Import mislukt: '+String(err);\
}});\
}});\
}})();</script></div>",
        esc_html(&shown_dir),
        esc_html(safe_dir),
        cancel_url
    );
    page_shell(&wiki.root.display().to_string(), git_badge, breadcrumbs(None), "", tree, "", content)
}

/// V14: valideert map + bestandsnaam voor een import. De naam wordt gesanitized
/// (slugify), de extensie moet op de whitelist staan. Geeft het relatieve doelpad terug.
fn safe_import(dir: &str, name: &str) -> Option<String> {
    if dir.starts_with('/') || dir.contains("..") {
        return None;
    }
    for part in dir.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.starts_with('.') {
            return None;
        }
    }
    let slug = slugify_file(name);
    if slug.is_empty() || slug.starts_with('.') || slug.matches('.').count() > 1 {
        return None;
    }
    let ext_ok = is_markdown(&slug) || is_xml(&slug) || is_docx(&slug) || is_xlsx(&slug) || is_pdf(&slug);
    if !ext_ok {
        return None;
    }
    if dir.trim().is_empty() {
        Some(slug)
    } else {
        Some(format!("{}/{}", dir.trim().trim_end_matches('/'), slug))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut root_arg: Option<PathBuf> = None;
    let mut port = 3000u16;
    let mut branch: Option<String> = None;
    let mut refresh_secs: u64 = 0;
    let mut it = args.iter().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--port" | "-p" => {
                if let Some(v) = it.next() {
                    if let Ok(p) = v.parse() {
                        port = p;
                    }
                }
            }
            "--branch" | "-b" => {
                if let Some(v) = it.next() {
                    branch = Some(v.clone());
                }
            }
            "--refresh" => {
                if let Some(v) = it.next() {
                    if let Ok(s) = v.parse() {
                        refresh_secs = s;
                    }
                }
            }
            other => root_arg = Some(PathBuf::from(other)),
        }
    }
    // V7.1: zonder pad-argument is de repos-map de standaard wiki-root.
    let root_arg = root_arg.unwrap_or_else(|| {
        std::env::current_dir()
            .map(|cwd| cwd.join("repos"))
            .unwrap_or_else(|_| PathBuf::from("."))
    });
    // V7: git-URL i.p.v. lokale map: kloont naar een cache-map en serveert die.
    let repo_url = root_arg.to_string_lossy().into_owned();
    let from_git_url = is_git_url(&repo_url);
    let root = if from_git_url {
        match prepare_repo(&repo_url, branch.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Fout: kan git-repo niet uitlezen: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        root_arg
    };
    let root = fs::canonicalize(&root).unwrap_or(root);
    if !root.is_dir() {
        eprintln!("Fout: '{}' is geen map. Gebruik: markdown-wiki <map-of-git-url> [--port 3000] [--branch b] [--refresh <sec>]", root.display());
        std::process::exit(1);
    }
    // V7: repos-map naast de opstart-directory aanmaken (hier komen gekloonde repo's).
    if let Ok(cwd) = std::env::current_dir() {
        let _ = fs::create_dir_all(cwd.join("repos"));
    }
    let wiki = Arc::new(Wiki { root: root.clone() });
    // V7: optioneel periodiek bijwerken (git pull, alleen zinvol bij een git-checkout).
    if refresh_secs > 0 {
        let pull_dir = root.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(refresh_secs));
            let _ = Command::new("git")
                .arg("-C")
                .arg(&pull_dir)
                .args(["pull", "--ff-only"])
                .output();
        });
    }

    let addr = format!("127.0.0.1:{}", port);
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Fout: kan niet luisteren op {}: {}", addr, e);
            std::process::exit(1);
        }
    };
    let git = git_repo_info(&wiki.root)
        .map(|(b, c)| format!("git: {} ({})", b, c))
        .unwrap_or_else(|| "geen git-repo".to_string());
    let mermaid = if std::env::current_dir()
        .map(|cwd| cwd.join("assets/mermaid.min.js").exists())
        .unwrap_or(false)
    {
        "mermaid: aan"
    } else {
        "mermaid: uit (assets/mermaid.min.js niet gevonden)"
    };
    println!("Markdown Wiki v0.5");
    if from_git_url {
        println!("  bron   : git-repo {}", repo_url);
        if branch.is_some() {
            println!("  branch : {}", branch.as_deref().unwrap_or(""));
        }
    }
    println!("  map    : {}", wiki.root.display());
    println!("  {}  url    : http://localhost:{}", git, port);
    println!("  {}", mermaid);
    println!("Druk op Ctrl-C om te stoppen.");

    for stream in listener.incoming() {
        match stream {
            Ok(mut s) => {
                let wiki = wiki.clone();
                std::thread::spawn(move || handle(&mut s, &wiki));
            }
            Err(_) => continue,
        }
    }
}
