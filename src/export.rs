use std::fs;


use crate::model::*;
use crate::util::*;
use crate::pages::*;

// ---------------------------------------------------------------------------
// V13: statische site genereren
// ---------------------------------------------------------------------------

/// V13: knop in de paginabalk die de statische site genereert (route /export).
pub(crate) const EXPORT_LINK_HTML: &str = " <a class=\"editlink\" href=\"/export\" title=\"Genereer een statische website in de buurmap site/\">🌐 Statische site</a>";

/// Uitvoerpad van een pagina in de statische site: .md -> .html.
/// Bijlagen (pdf/docx/xlsx/xml) worden gekopieerd en krijgen hun viewer ernaast als .html.
pub(crate) fn page_out_file(rel: &str) -> String {
    if is_markdown(rel) {
        format!("{}.html", rel.strip_suffix(".md").unwrap_or(rel))
    } else {
        format!("{}.html", rel)
    }
}

/// Aantal ../-stappen van een uitvoerbestand naar de hoofdmap van de statische site.
pub(crate) fn rel_prefix(out: &str) -> String {
    "../".repeat(out.matches('/').count())
}

/// Relatief pad van het ene uitvoerbestand naar het andere (beide binnen site/).
pub(crate) fn rel_href(from_out: &str, to_out: &str) -> String {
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
pub(crate) fn strip_editlinks(html: &str) -> String {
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
pub(crate) fn rewrite_url(url: &str, prefix: &str, from_out: &str) -> String {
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
pub(crate) fn staticize(html: &str, out: &str) -> String {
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
pub(crate) fn collect_dirs(node: &DirNode, prefix: &str, out: &mut Vec<String>) {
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
pub(crate) fn json_str(s: &str) -> String {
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
pub(crate) fn zoekpage_html() -> String {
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
pub(crate) fn export_site(wiki: &Wiki) -> std::io::Result<(usize, String)> {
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
pub(crate) fn render_export_result(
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
