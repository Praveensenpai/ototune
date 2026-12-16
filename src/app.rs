use crate::archive::{
    candidate_music_bases, directory_fallback_candidates, read_mpd_music_directory,
    resolve_archive_paths,
};
use crate::mpd_client::{DirEntry, MpdCommand, MpdController, MpdStatus, PlaybackState, SongInfo};
use crate::state::PersistentState;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Playlist,
    Browser,
}

pub struct AppState {
    pub active_tab: ActiveTab,
    pub status: MpdStatus,
    pub queue: Vec<SongInfo>,
    pub playlist_selected: usize,

    pub browser_path: String,
    pub browser_entries: Vec<DirEntry>,
    pub browser_selected: usize,
    pub browser_history: Vec<String>,
    pub show_hidden: bool,
    pub resume_mode: bool,

    pub search_mode: bool,
    pub search_query: String,
    pub filtered_queue_indices: Vec<usize>,

    pub show_help: bool,
    pub show_archive_settings: bool,
    pub archive_settings_selected: usize,

    pub notification: Option<(String, Instant)>,
    pub running: bool,

    pub persistent_state: PersistentState,
    pub last_tracked_song: Option<String>,
}

impl AppState {
    pub fn new() -> Self {
        let persistent = PersistentState::load();

        Self {
            active_tab: ActiveTab::Playlist,
            status: MpdStatus::default(),
            queue: Vec::new(),
            playlist_selected: 0,

            browser_path: persistent.last_folder.clone(),
            browser_entries: Vec::new(),
            browser_selected: 0,
            browser_history: Vec::new(),
            show_hidden: persistent.show_hidden,
            resume_mode: persistent.resume_mode,

            search_mode: false,
            search_query: String::new(),
            filtered_queue_indices: Vec::new(),

            show_help: false,
            show_archive_settings: false,
            archive_settings_selected: 0,

            notification: None,
            running: true,

            persistent_state: persistent,
            last_tracked_song: None,
        }
    }

    /// Loads `browser_path` or falls back to parent directories / Root if empty or missing.
    pub fn load_initial_directory(&mut self, controller: &mut MpdController) {
        let initial = self.browser_path.clone();
        for candidate in directory_fallback_candidates(&initial) {
            let entries = controller.fetch_directory(&candidate, self.show_hidden);
            if entries.is_empty() && !candidate.is_empty() {
                continue;
            }
            if candidate != initial && !initial.is_empty() {
                let target_label = if candidate.is_empty() {
                    "Root"
                } else {
                    &candidate
                };
                self.set_notification(format!(
                    "Folder '{}' unavailable; opened {}",
                    initial, target_label
                ));
            }
            self.browser_path = candidate;
            self.browser_entries = entries;
            self.browser_selected = 0;
            return;
        }
    }

    /// Attempts to restore the last played track and timestamp when `resume_mode` is enabled.
    pub fn attempt_resume_playback(&mut self, controller: &mut MpdController) {
        let Some(last_file) = self.persistent_state.last_file.clone() else {
            return;
        };
        if controller
            .execute(MpdCommand::AddPath(last_file.clone()))
            .is_err()
        {
            self.set_notification(format!(
                "Could not resume missing track: '{}'",
                get_filename_fallback(&last_file)
            ));
            return;
        }

        self.queue = controller.fetch_queue();
        self.update_filtered_indices();
        if self.queue.is_empty() {
            self.set_notification(format!(
                "Could not resume track: '{}'",
                get_filename_fallback(&last_file)
            ));
            return;
        }

        let last_secs = self.persistent_state.last_elapsed_secs;
        if last_secs > 0 {
            let _ = controller.execute(MpdCommand::SeekRelative(last_secs as i64));
            self.set_notification(format!(
                "📍 Resumed playback position: {:02}:{:02}",
                last_secs / 60,
                last_secs % 60
            ));
        } else {
            self.set_notification("📍 Resumed last track!");
        }
    }

    pub fn check_auto_archive(&mut self, controller: &mut MpdController, delta_secs: f64) {
        let current_file = self.status.current_song.as_ref().map(|s| s.file.clone());
        if self.last_tracked_song != current_file {
            if let Some(prev_file) = self.last_tracked_song.take() {
                self.try_archive_completed_track(&prev_file, controller);
            }
            self.last_tracked_song = current_file;
        }

        if self.status.state != PlaybackState::Playing {
            return;
        }
        let Some(song) = self.status.current_song.clone() else {
            return;
        };
        self.record_listen_progress(&song, delta_secs);
    }

    fn try_archive_completed_track(&mut self, prev_file: &str, controller: &mut MpdController) {
        let accum_secs = self
            .persistent_state
            .listen_times_secs
            .get(prev_file)
            .copied()
            .unwrap_or(0.0);
        let total_dur = self
            .queue
            .iter()
            .find(|s| s.file == prev_file)
            .and_then(|s| s.duration)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        if total_dur <= 0.0 || !self.persistent_state.auto_archive.enabled {
            return;
        }

        let req_listens = self.persistent_state.auto_archive.required_listens as f64;
        let comp_ratio = self.persistent_state.auto_archive.completion_percent as f64 / 100.0;
        if accum_secs < req_listens * comp_ratio * total_dur {
            return;
        }

        if self.archive_file_on_disk(prev_file, controller) {
            self.persistent_state.listen_times_secs.remove(prev_file);
            self.persistent_state.play_counts.remove(prev_file);
            self.set_notification(format!(
                "📦 Auto-archived completed track: '{}'",
                get_filename_fallback(prev_file)
            ));
        }
    }

    fn record_listen_progress(&mut self, song: &SongInfo, delta_secs: f64) {
        let total_duration_secs = song.duration.map(|d| d.as_secs_f64()).unwrap_or(0.0);
        if total_duration_secs <= 0.0 {
            return;
        }

        let entry = self
            .persistent_state
            .listen_times_secs
            .entry(song.file.clone())
            .or_insert(0.0);
        *entry += delta_secs;
        let accumulated_secs = *entry;

        let completion_ratio = self.persistent_state.auto_archive.completion_percent as f64 / 100.0;
        let single_listen_req = completion_ratio * total_duration_secs;
        if single_listen_req > 0.0 {
            let current_plays = (accumulated_secs / single_listen_req).floor() as u32;
            self.persistent_state
                .play_counts
                .insert(song.file.clone(), current_plays);
        }
    }

    fn archive_file_on_disk(&mut self, rel_path: &str, controller: &mut MpdController) -> bool {
        let Ok(home_str) = std::env::var("HOME") else {
            return false;
        };
        let home = PathBuf::from(home_str);
        let bases = candidate_music_bases(&home, read_mpd_music_directory(&home));
        let archive_dir_name = &self.persistent_state.auto_archive.archive_dir;
        let Some((src_path, archive_dir)) =
            resolve_archive_paths(rel_path, archive_dir_name, &bases)
        else {
            return false;
        };

        let Some(file_name) = src_path.file_name() else {
            return false;
        };
        if std::fs::create_dir_all(&archive_dir).is_err() {
            return false;
        }

        let dst_path = archive_dir.join(file_name);
        let moved = move_file(&src_path, &dst_path);
        if moved {
            let _ = controller.execute(MpdCommand::UpdateDb);
        }
        moved
    }

    pub fn save_current_state(&mut self) {
        self.persistent_state.last_folder = self.browser_path.clone();
        self.persistent_state.show_hidden = self.show_hidden;
        self.persistent_state.resume_mode = self.resume_mode;

        if let Some(song) = &self.status.current_song {
            self.persistent_state.last_file = Some(song.file.clone());
        }
        if let Some(elapsed) = self.status.elapsed {
            self.persistent_state.last_elapsed_secs = elapsed.as_secs();
        }
        self.persistent_state.save();
    }

    pub fn set_notification(&mut self, msg: impl Into<String>) {
        self.notification = Some((msg.into(), Instant::now()));
    }

    pub fn get_active_notification(&self) -> Option<&str> {
        let (msg, created) = self.notification.as_ref()?;
        if created.elapsed() < Duration::from_secs(3) {
            return Some(msg.as_str());
        }
        None
    }

    pub fn update_filtered_indices(&mut self) {
        if self.search_query.trim().is_empty() {
            self.filtered_queue_indices = (0..self.queue.len()).collect();
        } else {
            let query = self.search_query.to_lowercase();
            self.filtered_queue_indices = self
                .queue
                .iter()
                .enumerate()
                .filter(|(_, song)| {
                    song.title.to_lowercase().contains(&query)
                        || song.artist.to_lowercase().contains(&query)
                        || song.album.to_lowercase().contains(&query)
                        || song.file.to_lowercase().contains(&query)
                })
                .map(|(idx, _)| idx)
                .collect();
        }

        if self.playlist_selected >= self.filtered_queue_indices.len() {
            self.playlist_selected = self.filtered_queue_indices.len().saturating_sub(1);
        }
    }

    pub fn selected_song_index(&self) -> Option<usize> {
        if self.search_mode || !self.search_query.is_empty() {
            return self
                .filtered_queue_indices
                .get(self.playlist_selected)
                .copied();
        }
        if self.playlist_selected < self.queue.len() {
            Some(self.playlist_selected)
        } else {
            None
        }
    }

    pub fn next_item(&mut self) {
        match self.active_tab {
            ActiveTab::Playlist => {
                let count = self.visible_queue_len();
                if count > 0 && self.playlist_selected + 1 < count {
                    self.playlist_selected += 1;
                }
            }
            ActiveTab::Browser => {
                if !self.browser_entries.is_empty()
                    && self.browser_selected + 1 < self.browser_entries.len()
                {
                    self.browser_selected += 1;
                }
            }
        }
    }

    pub fn prev_item(&mut self) {
        match self.active_tab {
            ActiveTab::Playlist => {
                self.playlist_selected = self.playlist_selected.saturating_sub(1)
            }
            ActiveTab::Browser => self.browser_selected = self.browser_selected.saturating_sub(1),
        }
    }

    pub fn page_down(&mut self) {
        match self.active_tab {
            ActiveTab::Playlist => {
                let count = self.visible_queue_len();
                if count > 0 {
                    self.playlist_selected = (self.playlist_selected + 10).min(count - 1);
                }
            }
            ActiveTab::Browser => {
                if !self.browser_entries.is_empty() {
                    self.browser_selected =
                        (self.browser_selected + 10).min(self.browser_entries.len() - 1);
                }
            }
        }
    }

    pub fn page_up(&mut self) {
        match self.active_tab {
            ActiveTab::Playlist => {
                self.playlist_selected = self.playlist_selected.saturating_sub(10)
            }
            ActiveTab::Browser => self.browser_selected = self.browser_selected.saturating_sub(10),
        }
    }

    fn visible_queue_len(&self) -> usize {
        if self.search_mode || !self.search_query.is_empty() {
            self.filtered_queue_indices.len()
        } else {
            self.queue.len()
        }
    }
}

fn move_file(src: &PathBuf, dst: &PathBuf) -> bool {
    if std::fs::rename(src, dst).is_ok() {
        return true;
    }
    if std::fs::copy(src, dst).is_ok() {
        let _ = std::fs::remove_file(src);
        return true;
    }
    false
}

fn get_filename_fallback(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

#[cfg(test)]
mod tests;
