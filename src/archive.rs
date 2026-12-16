use std::fs;
use std::path::{Path, PathBuf};

/// Parses `music_directory` from an MPD configuration file body.
pub fn parse_mpd_music_directory(content: &str, home: &Path) -> Option<PathBuf> {
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(rest) = line.strip_prefix("music_directory") else {
            continue;
        };
        if !rest.starts_with(char::is_whitespace) {
            continue;
        }
        let value = rest.trim().trim_matches('"').trim_matches('\'');
        if value.is_empty() {
            return None;
        }
        return Some(expand_home_tilde(value, home));
    }
    None
}

/// Reads `music_directory` from user or system MPD configuration files.
pub fn read_mpd_music_directory(home: &Path) -> Option<PathBuf> {
    let candidates = [
        home.join(".config").join("mpd").join("mpd.conf"),
        PathBuf::from("/etc/mpd.conf"),
    ];
    for path in candidates {
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        if let Some(dir) = parse_mpd_music_directory(&content, home) {
            return Some(dir);
        }
    }
    None
}

/// Builds deduplicated candidate base directories for resolving MPD-relative paths.
pub fn candidate_music_bases(home: &Path, mpd_music_dir: Option<PathBuf>) -> Vec<PathBuf> {
    let mut bases = Vec::new();
    if let Some(dir) = mpd_music_dir {
        push_unique(&mut bases, dir);
    }
    push_unique(&mut bases, home.join("Music").join("immersionpod"));
    push_unique(&mut bases, home.join("Music"));
    bases
}

/// Resolves an MPD-relative track path and target archive directory across candidate bases.
pub fn resolve_archive_paths(
    rel_path: &str,
    archive_dir_name: &str,
    bases: &[PathBuf],
) -> Option<(PathBuf, PathBuf)> {
    let clean_rel = rel_path.trim_start_matches('/');
    if clean_rel.is_empty() {
        return None;
    }

    for base in bases {
        let src_path = base.join(clean_rel);
        if !src_path.exists() {
            continue;
        }
        let archive_root = if clean_rel.starts_with("immersionpod/") {
            base.join("immersionpod")
        } else {
            base.clone()
        };
        return Some((src_path, archive_root.join(archive_dir_name)));
    }
    None
}

/// Walks up parent path segments to produce fallback candidates ending at root `""`.
pub fn directory_fallback_candidates(initial_path: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    let mut current = initial_path.trim_matches('/').to_string();
    candidates.push(current.clone());

    while let Some((parent, _)) = current.rsplit_once('/') {
        current = parent.to_string();
        candidates.push(current.clone());
    }
    if !candidates.iter().any(String::is_empty) {
        candidates.push(String::new());
    }
    candidates
}

fn expand_home_tilde(raw: &str, home: &Path) -> PathBuf {
    if raw == "~" {
        return home.to_path_buf();
    }
    if let Some(stripped) = raw.strip_prefix("~/") {
        return home.join(stripped);
    }
    if let Some(stripped) = raw.strip_prefix("$HOME/") {
        return home.join(stripped);
    }
    PathBuf::from(raw)
}

fn push_unique(bases: &mut Vec<PathBuf>, candidate: PathBuf) {
    if !bases.contains(&candidate) {
        bases.push(candidate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mpd_music_directory_with_tilde() {
        let home = Path::new("/home/tester");
        let conf = r#"
# comment
music_directory    "~/Music/immersionpod"
playlist_directory "~/.local/share/mpd/playlists"
"#;
        let parsed = parse_mpd_music_directory(conf, home);
        assert_eq!(
            parsed,
            Some(PathBuf::from("/home/tester/Music/immersionpod"))
        );
    }

    #[test]
    fn ignores_commented_music_directory() {
        let home = Path::new("/home/tester");
        let conf = r#"# music_directory "~/OldMusic""#;
        assert_eq!(parse_mpd_music_directory(conf, home), None);
    }

    #[test]
    fn resolves_archive_under_music_or_immersionpod() {
        let tmp = std::env::temp_dir().join(format!("ototune_arch_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let immersion_dir = tmp.join("Music").join("immersionpod").join("current");
        fs::create_dir_all(&immersion_dir).expect("create test dir");
        let file = immersion_dir.join("ep01.opus");
        fs::write(&file, b"audio").expect("write test audio");

        let bases = candidate_music_bases(&tmp, Some(tmp.join("Music")));
        let resolved = resolve_archive_paths("immersionpod/current/ep01.opus", "archive", &bases);
        assert_eq!(
            resolved,
            Some((
                file.clone(),
                tmp.join("Music").join("immersionpod").join("archive")
            ))
        );

        let bases_direct =
            candidate_music_bases(&tmp, Some(tmp.join("Music").join("immersionpod")));
        let resolved_direct = resolve_archive_paths("current/ep01.opus", "archive", &bases_direct);
        assert_eq!(
            resolved_direct,
            Some((file, tmp.join("Music").join("immersionpod").join("archive")))
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn builds_parent_fallback_chain_to_root() {
        assert_eq!(
            directory_fallback_candidates("anime/season1/current"),
            vec![
                "anime/season1/current".to_string(),
                "anime/season1".to_string(),
                "anime".to_string(),
                String::new(),
            ]
        );
        assert_eq!(directory_fallback_candidates(""), vec![String::new()]);
    }
}
