use std::fs;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

mod model;
mod util;
mod search;
mod git;
mod markdown;
mod pages;
mod http;
mod export;
mod import;

use crate::{model::*, util::*, git::*, pages::*, http::*, export::*, import::*};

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
