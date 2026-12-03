

use crate::model::*;
use crate::util::*;
use crate::pages::*;

// ---------------------------------------------------------------------------
// V14: bestanden importeren (upload)
// ---------------------------------------------------------------------------

/// V14: importformulier. De browser leest het bestand als bytes en POST ze
/// naar /import?dir=...&name=...; de server schrijft ze weg en geeft het
/// doelpad terug als platte tekst (geen redirects volgen in fetch, dus de
/// browser stuurt zichzelf door).
pub(crate) fn render_import_form(wiki: &Wiki, tree: &DirNode, dir: &str, git_badge: &str) -> String {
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
pub(crate) fn safe_import(dir: &str, name: &str) -> Option<String> {
    if dir.starts_with('/') || dir.contains("..") {
        return None;
    }
    for part in dir.split('/') {
        if part == ".." || part == "." || part.starts_with('.') {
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
