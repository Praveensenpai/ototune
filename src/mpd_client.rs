mod types;

pub use types::{DirEntry, MpdCommand, MpdStatus, PlaybackState, SongInfo};

use anyhow::{Context, Result};
use mpd::State as MpdPlayState;
use std::time::Duration;

pub struct MpdController {
    addr: String,
    client: Option<mpd::Client>,
}

impl MpdController {
    pub fn new(addr: String) -> Self {
        Self { addr, client: None }
    }

    fn ensure_connected(&mut self) -> bool {
        if self.client.is_some() {
            return true;
        }

        match mpd::Client::connect(&self.addr) {
            Ok(client) => {
                self.client = Some(client);
                true
            }
            Err(_) => false,
        }
    }

    pub fn fetch_status(&mut self) -> MpdStatus {
        if !self.ensure_connected() {
            return MpdStatus::default();
        }
        let Some(client) = self.client.as_mut() else {
            return MpdStatus::default();
        };
        let Ok(status) = client.status() else {
            self.client = None;
            return MpdStatus::default();
        };

        let state = match status.state {
            MpdPlayState::Play => PlaybackState::Playing,
            MpdPlayState::Pause => PlaybackState::Paused,
            MpdPlayState::Stop => PlaybackState::Stopped,
        };
        let current_song = client.currentsong().ok().flatten().map(song_to_info);

        MpdStatus {
            state,
            volume: status.volume,
            repeat: status.repeat,
            random: status.random,
            single: status.single,
            elapsed: status.elapsed,
            total: status.duration,
            current_song,
        }
    }

    pub fn fetch_queue(&mut self) -> Vec<SongInfo> {
        if !self.ensure_connected() {
            return Vec::new();
        }
        let Some(client) = self.client.as_mut() else {
            return Vec::new();
        };
        match client.queue() {
            Ok(songs) => songs.into_iter().map(song_to_info).collect(),
            Err(_) => {
                self.client = None;
                Vec::new()
            }
        }
    }

    pub fn fetch_directory(&mut self, path: &str, show_hidden: bool) -> Vec<DirEntry> {
        if !self.ensure_connected() {
            return Vec::new();
        }
        let Some(client) = self.client.as_mut() else {
            return Vec::new();
        };
        let Ok(list) = client.listfiles(path) else {
            return Vec::new();
        };

        let mut entries: Vec<DirEntry> = list
            .into_iter()
            .filter_map(|(key, val)| parse_dir_entry(path, &key, val, show_hidden))
            .collect();

        entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });
        entries
    }

    pub fn push_path_recursive(&mut self, path: &str) -> Result<()> {
        if !self.ensure_connected() {
            anyhow::bail!("MPD not connected");
        }
        let initial_len = self.fetch_queue().len();

        if self.try_push_single(path, initial_len) {
            return Ok(());
        }
        if self.try_push_directory_entries(path, initial_len) {
            return Ok(());
        }
        if self.retry_push_after_db_update(path, initial_len) {
            return Ok(());
        }

        anyhow::bail!("Failed to add '{}' to MPD queue", path)
    }

    fn try_push_single(&mut self, path: &str, initial_len: usize) -> bool {
        let Some(client) = self.client.as_mut() else {
            return false;
        };
        let song = mpd::Song {
            file: path.to_string(),
            ..Default::default()
        };
        client.push(song).is_ok() && self.fetch_queue().len() > initial_len
    }

    fn try_push_directory_entries(&mut self, path: &str, initial_len: usize) -> bool {
        let entries = self.fetch_directory(path, false);
        if entries.is_empty() {
            return false;
        }
        for entry in &entries {
            if entry.is_dir {
                let _ = self.push_path_recursive(&entry.path);
            } else if let Some(client) = self.client.as_mut() {
                let song = mpd::Song {
                    file: entry.path.clone(),
                    ..Default::default()
                };
                let _ = client.push(song);
            }
        }
        self.fetch_queue().len() > initial_len
    }

    fn retry_push_after_db_update(&mut self, path: &str, initial_len: usize) -> bool {
        if let Some(client) = self.client.as_mut() {
            let _ = client.update();
        }
        std::thread::sleep(Duration::from_millis(150));
        self.try_push_single(path, initial_len)
    }

    pub fn execute(&mut self, cmd: MpdCommand) -> Result<()> {
        if !self.ensure_connected() {
            anyhow::bail!("MPD not connected");
        }
        match cmd {
            MpdCommand::TogglePause => self.toggle_pause()?,
            MpdCommand::Next => {
                if let Some(c) = self.client.as_mut() {
                    let _ = c.next();
                }
            }
            MpdCommand::Prev => {
                if let Some(c) = self.client.as_mut() {
                    let _ = c.prev();
                }
            }
            MpdCommand::ChangeVolume(delta) => self.change_volume(delta),
            MpdCommand::PlayIndex(pos) => {
                if let Some(c) = self.client.as_mut() {
                    let _ = c.switch(pos as u32);
                }
            }
            MpdCommand::DeleteIndex(id) => {
                if let Some(c) = self.client.as_mut() {
                    let _ = c.delete(mpd::Id(id));
                }
            }
            MpdCommand::ClearQueue => {
                if let Some(c) = self.client.as_mut() {
                    let _ = c.clear();
                }
            }
            MpdCommand::AddPath(path) => self.push_path_recursive(&path)?,
            MpdCommand::ImmersionMode(target) => self.start_immersion_mode(target)?,
            MpdCommand::ToggleSingle => self.toggle_flag(FlagKind::Single),
            MpdCommand::ToggleRandom => self.toggle_flag(FlagKind::Random),
            MpdCommand::ToggleRepeat => self.toggle_flag(FlagKind::Repeat),
            MpdCommand::SeekRelative(seconds) => self.seek_relative(seconds),
            MpdCommand::UpdateDb => {
                if let Some(c) = self.client.as_mut() {
                    let _ = c.update()?;
                }
            }
        }
        Ok(())
    }

    fn toggle_pause(&mut self) -> Result<()> {
        let client = self.client.as_mut().context("No MPD client")?;
        let st = client.status()?;
        match st.state {
            MpdPlayState::Play => client.pause(true)?,
            MpdPlayState::Pause => client.pause(false)?,
            MpdPlayState::Stop => client.play()?,
        }
        Ok(())
    }

    fn change_volume(&mut self, delta: i8) {
        let Some(client) = self.client.as_mut() else {
            return;
        };
        let current = client.status().map(|s| s.volume).unwrap_or(50);
        let _ = client.volume((current + delta).clamp(0, 100));
    }

    fn start_immersion_mode(&mut self, target: Option<String>) -> Result<()> {
        if let Some(client) = self.client.as_mut() {
            let _ = client.clear();
        }
        let path = target.unwrap_or_default();
        let target_path = if path == "/" { String::new() } else { path };
        self.push_path_recursive(&target_path)?;

        if let Some(client) = self.client.as_mut() {
            let _ = client.random(true);
            let _ = client.repeat(true);
            let _ = client.play();
        }
        Ok(())
    }

    fn toggle_flag(&mut self, kind: FlagKind) {
        let Some(client) = self.client.as_mut() else {
            return;
        };
        let Ok(st) = client.status() else {
            return;
        };
        let _ = match kind {
            FlagKind::Single => client.single(!st.single),
            FlagKind::Random => client.random(!st.random),
            FlagKind::Repeat => client.repeat(!st.repeat),
        };
    }

    fn seek_relative(&mut self, seconds: i64) {
        let Some(client) = self.client.as_mut() else {
            return;
        };
        let Ok(st) = client.status() else {
            return;
        };
        let (Some(elapsed), Some(place)) = (st.elapsed, st.song) else {
            return;
        };
        let new_secs = (elapsed.as_secs() as i64 + seconds).max(0);
        let _ = client.seek(place.pos, new_secs);
    }
}

enum FlagKind {
    Single,
    Random,
    Repeat,
}

fn song_to_info(song: mpd::Song) -> SongInfo {
    let title = get_tag(&song.tags, "Title").unwrap_or_else(|| get_filename_fallback(&song.file));
    let artist = get_tag(&song.tags, "Artist").unwrap_or_else(|| "Unknown Artist".into());
    let album = get_tag(&song.tags, "Album").unwrap_or_else(|| "Unknown Album".into());

    SongInfo {
        id: song.place.as_ref().map(|p| p.id.0).unwrap_or(0),
        pos: song.place.as_ref().map(|p| p.pos as usize).unwrap_or(0),
        file: song.file,
        title,
        artist,
        album,
        duration: song.duration,
    }
}

fn parse_dir_entry(path: &str, key: &str, val: String, show_hidden: bool) -> Option<DirEntry> {
    let is_dir = key == "directory";
    let is_file = key == "file";
    if !is_dir && !is_file {
        return None;
    }

    let name = std::path::Path::new(&val)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| val.clone());
    if !show_hidden && name.starts_with('.') {
        return None;
    }

    let full_path = if path.is_empty() || val.starts_with(path) {
        val
    } else {
        format!("{}/{}", path.trim_end_matches('/'), val)
    };
    Some(DirEntry {
        name,
        path: full_path,
        is_dir,
    })
}

fn get_tag(tags: &[(String, String)], key: &str) -> Option<String> {
    tags.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.clone())
}

fn get_filename_fallback(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}
