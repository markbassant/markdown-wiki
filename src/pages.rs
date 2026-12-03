use std::collections::BTreeMap;
use std::path::Path;


use crate::model::*;
use crate::util::*;
use crate::search::*;
use crate::git::*;
use crate::markdown::*;
use crate::export::*;


pub(crate) const STYLE: &str = r#"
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

pub(crate) const SCRIPT: &str = r#"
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

pub(crate) fn breadcrumbs(rel: Option<&str>) -> String {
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

pub(crate) fn tree_html(node: &DirNode, current: &str) -> String {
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
pub(crate) fn page_shell(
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

pub(crate) fn git_badge_html(root: &Path) -> String {
    match git_repo_info(root) {
        Some((branch, commit)) => format!(
            "<div class=\"gitbadge\">⎇ {} · {}</div>",
            esc_html(&branch),
            esc_html(&commit)
        ),
        None => String::new(),
    }
}

pub(crate) fn edit_link_html(rel: &str) -> String {
    format!(
        "<a class=\"editlink\" href=\"/edit/{}\">✏️ Bewerken</a> <a class=\"editlink\" href=\"/edit/{}?editor=tui\" title=\"Bewerken met de Toast UI Editor\">📝 Toast UI</a>",
        url_encode(rel),
        url_encode(rel)
    )
}

/// Knop voor nieuwe pagina of map, verwijst naar het aanmaakformulier.
/// V14: plus een import-knop (bestand uit de wiki-map kiezen en uploaden).
pub(crate) fn new_link_html(dir: &str) -> String {
    format!(
        "<a class=\"editlink\" href=\"/new?dir={}\" title=\"Nieuwe pagina of map aanmaken\">➕ Nieuw</a> <a class=\"editlink\" href=\"/import?dir={}\" title=\"Bestand in de wiki importeren\">📥 Importeren</a>",
        query_encode(dir),
        query_encode(dir)
    )
}

/// Formulier voor een nieuwe pagina of een nieuwe map.
pub(crate) fn render_new_form(wiki: &Wiki, tree: &DirNode, dir: &str, git_badge: &str) -> String {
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

pub(crate) fn render_page(wiki: &Wiki, pages: &[Page], tree: &DirNode, page: &Page, git_badge: &str) -> String {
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
pub(crate) fn render_archimate_page(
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
pub(crate) fn render_office_page(wiki: &Wiki, tree: &DirNode, page: &Page, git_badge: &str) -> String {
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

pub(crate) fn render_dir(wiki: &Wiki, pages: &[Page], tree: &DirNode, dir_rel: &str, git_badge: &str) -> Option<String> {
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

pub(crate) fn render_start(wiki: &Wiki, pages: &[Page], tree: &DirNode, git_badge: &str) -> String {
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

pub(crate) fn render_search(wiki: &Wiki, tree: &DirNode, q: &str, git_badge: &str) -> String {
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
pub(crate) fn render_edit(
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
