use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Paused,
    Stopped,
    Disconnected,
}

#[derive(Debug, Clone)]
pub struct SongInfo {
    pub id: u32,
    pub pos: usize,
    pub file: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Option<Duration>,
}

#[derive(Debug, Clone)]
pub struct MpdStatus {
    pub state: PlaybackState,
    pub volume: i8,
    pub repeat: bool,
    pub random: bool,
    pub single: bool,
    pub elapsed: Option<Duration>,
    pub total: Option<Duration>,
    pub current_song: Option<SongInfo>,
}

impl Default for MpdStatus {
    fn default() -> Self {
        Self {
            state: PlaybackState::Disconnected,
            volume: -1,
            repeat: false,
            random: false,
            single: false,
            elapsed: None,
            total: None,
            current_song: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}

pub enum MpdCommand {
    TogglePause,
    Next,
    Prev,
    ChangeVolume(i8),
    PlayIndex(usize),
    DeleteIndex(u32),
    ClearQueue,
    AddPath(String),
    ImmersionMode(Option<String>),
    ToggleSingle,
    ToggleRandom,
    ToggleRepeat,
    SeekRelative(i64),
    UpdateDb,
}
