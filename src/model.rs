use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};


use crate::util::*;

// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub(crate) struct Page {
    /// Relatief pad t.o.v. de wiki-root, met `/` als scheidingsteken, bijv. `gidsen/installatie.md`.
    pub(crate) rel_path: String,
    /// Naam zonder extensie, bijv. `installatie`.
    pub(crate) slug: String,
    /// Titel uit frontmatter, anders eerste kop, anders slug.
    pub(crate) title: String,
    /// Ruwe inhoud na frontmatter.
    pub(crate) body: String,
    /// V6: true voor .xml-bestanden (ArchiMate-exchange-XML), geen markdown-pagina.
    pub(crate) is_xml: bool,
    /// V8: true voor .docx-bestanden, gerenderd in de browser met docx-preview.
    pub(crate) is_docx: bool,
    /// V8: true voor .xlsx-bestanden, gerenderd in de browser met SheetJS.
    pub(crate) is_xlsx: bool,
    /// V12: true voor .pdf-bestanden, gerenderd in de browser met pdf.js.
    pub(crate) is_pdf: bool,
}

/// Boom voor de zijkbalt: mappen -> kinderen (mappen en pagina's).
#[derive(Debug, Default)]
pub(crate) struct DirNode {
    pub(crate) subdirs: BTreeMap<String, DirNode>,
    pub(crate) pages: Vec<Page>,
}

impl DirNode {
    pub(crate) fn insert(&mut self, rel_dir: &str, page: Page) {
        let mut node = self;
        for part in rel_dir.split('/').filter(|p| !p.is_empty()) {
            node = node.subdirs.entry(part.to_string()).or_default();
        }
        node.pages.push(page);
    }
}

pub(crate) struct Wiki {
    pub(crate) root: PathBuf,
}

// ---------------------------------------------------------------------------
// Wiki inlezen (live, bij elk verzoek opnieuw)
// ---------------------------------------------------------------------------

/// Splitst optionele YAML-frontmatter (--- ... ---) van de inhoud.
pub(crate) fn split_frontmatter(raw: &str) -> (Option<String>, &str) {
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

pub(crate) fn fm_title(fm: &str) -> Option<String> {
    for line in fm.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("title:") {
            return Some(v.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    None
}

pub(crate) fn first_heading(body: &str) -> Option<String> {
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
    pub(crate) fn scan(&self) -> (Vec<Page>, DirNode) {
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

    pub(crate) fn walk(&self, dir: &Path, rel: &str, out: &mut Vec<Page>) {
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
    pub(crate) fn resolve(&self, pages: &[Page], link: &str, from_rel_dir: &str) -> Option<Page> {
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
    pub(crate) fn backlinks(&self, pages: &[Page], target: &Page) -> Vec<(String, String, String)> {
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

pub(crate) fn is_markdown(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".md") || name.to_ascii_lowercase().ends_with(".markdown")
}

/// V6: .xml-bestanden worden als mogelijke ArchiMate-modellen meegelezen.
pub(crate) fn is_xml(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".xml")
}

/// V8: .docx-bestanden worden als document-pagina's meegelezen (viewer in de browser).
pub(crate) fn is_docx(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".docx")
}

/// V8: .xlsx-bestanden worden als spreadsheet-pagina's meegelezen (viewer in de browser).
pub(crate) fn is_xlsx(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".xlsx")
}

/// V12: .pdf-bestanden worden als document-pagina's meegelezen (viewer in de browser).
pub(crate) fn is_pdf(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".pdf")
}

/// V8: icoon per paginatype in boom, maplijsten en startscherm.
pub(crate) fn page_icon(p: &Page) -> &'static str {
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
pub(crate) fn looks_like_archimate(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    lower.contains("xsd/archimate")
        || lower.contains("archimate:")
        || (lower.contains("<view") && lower.contains("xsi:type"))
}

pub(crate) fn stem(name: &str) -> String {
    let n = name.replace('\\', "/");
    let file = n.rsplit('/').next().unwrap_or(&n);
    match file.rfind('.') {
        Some(i) if i > 0 => file[..i].to_string(),
        _ => file.to_string(),
    }
}

pub(crate) fn dir_of(rel: &str) -> &str {
    match rel.rfind('/') {
        Some(i) => &rel[..i],
        None => "",
    }
}

pub(crate) fn in_dir(rel: &str, dir: &str) -> bool {
    dir_of(rel) == dir
}
