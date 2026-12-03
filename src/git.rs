use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;



// ---------------------------------------------------------------------------
// Git (V3, via de git-cli; optioneel)
// ---------------------------------------------------------------------------

pub(crate) fn git_run(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Branch + korte commit-hash, als de wiki-root in een git-repo ligt.
pub(crate) fn git_repo_info(root: &Path) -> Option<(String, String)> {
    let branch = git_run(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let commit = git_run(root, &["rev-parse", "--short", "HEAD"])?;
    if branch.is_empty() || commit.is_empty() {
        return None;
    }
    Some((branch, commit))
}

/// Laatste wijziging (datum, auteur) van een bestand in de repo.
pub(crate) fn git_last_change(root: &Path, rel: &str) -> Option<(String, String)> {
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
pub(crate) fn is_git_url(s: &str) -> bool {
    let s = s.trim();
    s.starts_with("http://")
        || s.starts_with("https://")
        || s.starts_with("git://")
        || s.starts_with("git@")
        || s.starts_with("file://")
}

/// Kloont de repo (shallow) in de repos-map naast de opstart-directory, of werkt
/// een bestaande kloof bij. Map: <opstartmap>/repos/<naam-uit-url>.
pub(crate) fn prepare_repo(url: &str, branch: Option<&str>) -> Result<PathBuf, String> {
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
