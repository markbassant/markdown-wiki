
use pulldown_cmark::{html, Options, Parser};

use crate::model::*;
use crate::util::*;

/// Vervangt wiki-links door interne HTML-links, buiten code-blokken en inline code.
/// Werkt op de ruwe tekst vóór parsing (pulldown-cmark splitst `[[x]]` namelijk
/// in losse tekst-events, waardoor event-gebaseerde vervanging faalt).
pub(crate) fn render_markdown(body: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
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
pub(crate) fn replace_wiki_links(body: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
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
pub(crate) fn replace_line_wiki_links(line: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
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

pub(crate) fn replace_links_in_text(text: &str, pages: &[Page], rel_dir: &str, wiki: &Wiki) -> String {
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

pub(crate) fn is_fence_line(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("```") || t.starts_with("~~~")
}

pub(crate) fn fence_lang(line: &str) -> &str {
    let t = line.trim_start();
    let t = t.trim_start_matches(['`', '~']);
    t.trim().split_whitespace().next().unwrap_or("")
}

/// Zet ```mermaid code-blokken om naar <pre class="mermaid"> HTML-blokken.
/// De inhoud wordt HTML-geëscaped en verder ongemoeid gelaten (geen wiki-links,
/// geen markdown). De browser rendert het diagram met assets/mermaid.min.js;
/// lukt dat niet, dan blijft de platte diagramcode leesbaar staan.
pub(crate) fn render_mermaid_blocks(text: &str) -> String {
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
