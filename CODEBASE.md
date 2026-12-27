# CODEBASE.md: ototune Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/app/tests.rs` (Role: general, Lines: 64)
- **Responsibility**: Core general logic in src/app/tests.rs
- **Imports**: use super :: * , use std :: io :: { BufRead , BufReader , Write } , use std :: net :: TcpListener 

### `src/app.rs` (Role: general, Lines: 391)
- **Responsibility**: Core general logic in src/app.rs
- **Imports**: use crate :: archive :: { candidate_music_bases , directory_fallback_candidates , read_mpd_music_directory , resolve_archive_paths , } , use crate :: mpd_client :: { DirEntry , MpdCommand , MpdController , MpdStatus , PlaybackState , SongInfo } , use crate :: state :: PersistentState , use std :: path :: PathBuf , use std :: time :: { Duration , Instant } 
- **Types & Enums**:
  ```rust
  pub enum ActiveTab
  pub struct AppState
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new () -> Self
  fn load_initial_directory (& mut self , controller : & mut MpdController)
  fn attempt_resume_playback (& mut self , controller : & mut MpdController)
  fn check_auto_archive (& mut self , controller : & mut MpdController , delta_secs : f64)
  fn save_current_state (& mut self)
  fn set_notification (& mut self , msg : impl Into < String >)
  fn get_active_notification (& self) -> Option < & str >
  fn update_filtered_indices (& mut self)
  fn selected_song_index (& self) -> Option < usize >
  fn next_item (& mut self)
  fn prev_item (& mut self)
  fn page_down (& mut self)
  fn page_up (& mut self)
  ```

### `src/archive.rs` (Role: general, Lines: 184)
- **Responsibility**: Core general logic in src/archive.rs
- **Imports**: use std :: fs , use std :: path :: { Path , PathBuf } 
- **Public Functions & Signatures**:
  ```rust
  fn parse_mpd_music_directory (content : & str , home : & Path) -> Option < PathBuf >
  fn read_mpd_music_directory (home : & Path) -> Option < PathBuf >
  fn candidate_music_bases (home : & Path , mpd_music_dir : Option < PathBuf >) -> Vec < PathBuf >
  fn resolve_archive_paths (rel_path : & str , archive_dir_name : & str , bases : & [PathBuf] ,) -> Option < (PathBuf , PathBuf) >
  fn directory_fallback_candidates (initial_path : & str) -> Vec < String >
  ```

### `src/input.rs` (Role: general, Lines: 338)
- **Responsibility**: Core general logic in src/input.rs
- **Imports**: use crate :: app :: { ActiveTab , AppState } , use crate :: mpd_client :: { MpdCommand , MpdController , PlaybackState } , use crossterm :: event :: { KeyCode , KeyEvent , KeyModifiers } 
- **Public Functions & Signatures**:
  ```rust
  fn handle_key_event (app : & mut AppState , controller : & mut MpdController , key : KeyEvent)
  ```

### `src/main.rs` (Role: general, Lines: 178)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: Result , use app :: AppState , use clap :: Parser , use crossterm :: { event :: { self , Event } , execute , terminal :: { disable_raw_mode , enable_raw_mode , EnterAlternateScreen , LeaveAlternateScreen } , } , use mpd_client :: { MpdCommand , MpdController } , use ratatui :: { backend :: CrosstermBackend , Terminal } , use std :: { env , io :: { stdout , Stdout } , time :: { Duration , Instant } , } 

### `src/mpd_client/types.rs` (Role: cli, Lines: 71)
- **Responsibility**: Core cli logic in src/mpd_client/types.rs
- **Imports**: use std :: time :: Duration 
- **Types & Enums**:
  ```rust
  pub enum PlaybackState
  pub struct SongInfo
  pub struct MpdStatus
  pub struct DirEntry
  pub enum MpdCommand
  ```

### `src/mpd_client.rs` (Role: cli, Lines: 332)
- **Responsibility**: Core cli logic in src/mpd_client.rs
- **Imports**: pub use types :: { DirEntry , MpdCommand , MpdStatus , PlaybackState , SongInfo } , use anyhow :: { Context , Result } , use mpd :: State as MpdPlayState , use std :: time :: Duration 
- **Types & Enums**:
  ```rust
  pub struct MpdController
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (addr : String) -> Self
  fn fetch_status (& mut self) -> MpdStatus
  fn fetch_queue (& mut self) -> Vec < SongInfo >
  fn fetch_directory (& mut self , path : & str , show_hidden : bool) -> Vec < DirEntry >
  fn push_path_recursive (& mut self , path : & str) -> Result < () >
  fn execute (& mut self , cmd : MpdCommand) -> Result < () >
  ```

### `src/state.rs` (Role: general, Lines: 83)
- **Responsibility**: Core general logic in src/state.rs
- **Imports**: use serde :: { Deserialize , Serialize } , use std :: collections :: HashMap , use std :: fs , use std :: path :: PathBuf 
- **Types & Enums**:
  ```rust
  pub struct AutoArchiveConfig
  pub struct PersistentState
  ```
- **Public Functions & Signatures**:
  ```rust
  fn config_path () -> Option < PathBuf >
  fn load () -> Self
  fn save (& self)
  ```

### `src/ui/header.rs` (Role: tui, Lines: 187)
- **Responsibility**: Core tui logic in src/ui/header.rs
- **Imports**: use crate :: app :: AppState , use crate :: mpd_client :: PlaybackState , use ratatui :: { layout :: { Constraint , Direction , Layout , Rect } , style :: { Color , Modifier , Style } , text :: { Line , Span } , widgets :: { Block , BorderType , Borders , Gauge , Paragraph } , Frame , } 
- **Public Functions & Signatures**:
  ```rust
  fn render_header (frame : & mut Frame , app : & AppState , area : Rect)
  ```

### `src/ui/modals.rs` (Role: tui, Lines: 246)
- **Responsibility**: Core tui logic in src/ui/modals.rs
- **Imports**: use crate :: app :: AppState , use ratatui :: { layout :: { Alignment , Rect } , style :: { Color , Modifier , Style } , text :: { Line , Span } , widgets :: { Block , BorderType , Borders , Clear , Paragraph , Wrap } , Frame , } 
- **Public Functions & Signatures**:
  ```rust
  fn render_archive_settings_modal (frame : & mut Frame , app : & AppState)
  fn render_help_modal (frame : & mut Frame)
  ```

### `src/ui/panes.rs` (Role: tui, Lines: 302)
- **Responsibility**: Core tui logic in src/ui/panes.rs
- **Imports**: use crate :: app :: { ActiveTab , AppState } , use crate :: mpd_client :: SongInfo , use ratatui :: { layout :: { Alignment , Constraint , Direction , Layout , Rect } , style :: { Color , Modifier , Style } , text :: { Line , Span } , widgets :: { Block , BorderType , Borders , List , ListItem , Paragraph } , Frame , } 
- **Public Functions & Signatures**:
  ```rust
  fn render_body (frame : & mut Frame , app : & AppState , area : Rect)
  fn render_footer (frame : & mut Frame , area : Rect)
  ```

### `src/ui.rs` (Role: tui, Lines: 30)
- **Responsibility**: Core tui logic in src/ui.rs
- **Imports**: use crate :: app :: AppState , use ratatui :: { layout :: { Constraint , Direction , Layout } , Frame , } 
- **Public Functions & Signatures**:
  ```rust
  fn render_ui (frame : & mut Frame , app : & AppState)
  ```

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
