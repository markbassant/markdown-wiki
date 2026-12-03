

use crate::model::*;
use crate::util::*;

// ---------------------------------------------------------------------------
// Zoeken (V2)
// ---------------------------------------------------------------------------

pub(crate) struct SearchHit {
    pub(crate) title: String,
    pub(crate) rel_path: String,
    pub(crate) snippet: String,
}

/// Fragment rond de eerste (hoofdletterongevoelige) treffer, met <mark>.
pub(crate) fn snippet_around(body: &str, q: &str) -> Option<String> {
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

pub(crate) fn search(pages: &[Page], q: &str) -> Vec<SearchHit> {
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
