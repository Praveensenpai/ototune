use crate::app::{ActiveTab, AppState};
use crate::mpd_client::{MpdCommand, MpdController, PlaybackState};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_key_event(app: &mut AppState, controller: &mut MpdController, key: KeyEvent) {
    if app.show_archive_settings {
        handle_archive_modal_key(app, key.code);
        return;
    }
    if app.search_mode {
        handle_search_key(app, controller, key.code);
        return;
    }
    if app.show_help {
        if matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
            app.show_help = false;
        }
        return;
    }

    if !handle_playback_or_global_key(app, controller, key) {
        handle_navigation_or_browser_key(app, controller, key.code);
    }
}

fn handle_archive_modal_key(app: &mut AppState, code: KeyCode) {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => {
            app.show_archive_settings = false;
            app.save_current_state();
            app.set_notification("📦 Saved Auto-Archive Settings");
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.archive_settings_selected = app.archive_settings_selected.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.archive_settings_selected = (app.archive_settings_selected + 1).min(3);
        }
        KeyCode::Left | KeyCode::Char('h') => adjust_archive_setting(app, false),
        KeyCode::Right | KeyCode::Char('l') | KeyCode::Char(' ') | KeyCode::Enter => {
            adjust_archive_setting(app, true);
        }
        _ => {}
    }
}

fn adjust_archive_setting(app: &mut AppState, increase: bool) {
    let cfg = &mut app.persistent_state.auto_archive;
    match app.archive_settings_selected {
        0 => cfg.enabled = !cfg.enabled,
        1 if increase => cfg.completion_percent = (cfg.completion_percent + 5).min(100),
        1 => cfg.completion_percent = cfg.completion_percent.saturating_sub(5).max(50),
        2 if increase => cfg.required_listens = (cfg.required_listens + 1).min(20),
        2 => cfg.required_listens = cfg.required_listens.saturating_sub(1).max(1),
        _ => {}
    }
    app.save_current_state();
}

fn handle_search_key(app: &mut AppState, controller: &mut MpdController, code: KeyCode) {
    match code {
        KeyCode::Esc => app.search_mode = false,
        KeyCode::Enter => {
            app.search_mode = false;
            if let Some(song_idx) = app.selected_song_index() {
                let _ = controller.execute(MpdCommand::PlayIndex(song_idx));
                app.set_notification("▶ Playing selected track");
            }
        }
        KeyCode::Backspace => {
            app.search_query.pop();
            app.update_filtered_indices();
        }
        KeyCode::Char(c) => {
            app.search_query.push(c);
            app.update_filtered_indices();
        }
        _ => {}
    }
}

fn handle_playback_or_global_key(
    app: &mut AppState,
    controller: &mut MpdController,
    key: KeyEvent,
) -> bool {
    match key.code {
        KeyCode::Char('A') | KeyCode::Char('a')
            if key.modifiers.contains(KeyModifiers::SHIFT) || key.code == KeyCode::Char('A') =>
        {
            app.show_archive_settings = true;
        }
        KeyCode::Char('q') => app.running = false,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => app.running = false,
        KeyCode::Char('?') => app.show_help = true,
        KeyCode::Tab => {
            app.active_tab = match app.active_tab {
                ActiveTab::Playlist => ActiveTab::Browser,
                ActiveTab::Browser => ActiveTab::Playlist,
            };
        }
        KeyCode::Char(' ') => toggle_play_pause(app, controller),
        KeyCode::Char('n') => {
            let _ = controller.execute(MpdCommand::Next);
            app.set_notification("⏭ Next Track");
        }
        KeyCode::Char('p') => {
            let _ = controller.execute(MpdCommand::Prev);
            app.set_notification("⏮ Previous Track");
        }
        KeyCode::Char('+') | KeyCode::Char('=') => adjust_volume(app, controller, 5),
        KeyCode::Char('-') => adjust_volume(app, controller, -5),
        KeyCode::Right => {
            let _ = controller.execute(MpdCommand::SeekRelative(5));
            app.set_notification("⏩ +5s");
        }
        KeyCode::Left => {
            let _ = controller.execute(MpdCommand::SeekRelative(-5));
            app.set_notification("⏪ -5s");
        }
        KeyCode::Char('m') => toggle_resume_mode(app),
        KeyCode::Char('r') => toggle_random(app, controller),
        KeyCode::Char('e') => toggle_repeat(app, controller),
        KeyCode::Char('l') => toggle_single(app, controller),
        KeyCode::Char('i') => trigger_context_immersion(app, controller),
        KeyCode::Char('I') => trigger_global_immersion(app, controller),
        KeyCode::Char('u') | KeyCode::Char('U') => {
            let _ = controller.execute(MpdCommand::UpdateDb);
            app.set_notification("🔄 Triggered MPD Database Update");
        }
        KeyCode::Char('.') => toggle_hidden_files(app, controller),
        _ => return false,
    }
    true
}

fn handle_navigation_or_browser_key(
    app: &mut AppState,
    controller: &mut MpdController,
    code: KeyCode,
) {
    match code {
        KeyCode::Char('j') | KeyCode::Down => app.next_item(),
        KeyCode::Char('k') | KeyCode::Up => app.prev_item(),
        KeyCode::PageDown => app.page_down(),
        KeyCode::PageUp => app.page_up(),
        KeyCode::Char('/') => {
            app.search_mode = true;
            app.active_tab = ActiveTab::Playlist;
        }
        KeyCode::Esc if !app.search_query.is_empty() => {
            app.search_query.clear();
            app.update_filtered_indices();
            app.set_notification("🔍 Search Filter Cleared");
        }
        KeyCode::Enter => handle_enter_key(app, controller),
        KeyCode::Char('a') if app.active_tab == ActiveTab::Browser => {
            queue_selected_browser_entry(app, controller, "Queued");
        }
        KeyCode::Backspace | KeyCode::Char('h') if app.active_tab == ActiveTab::Browser => {
            navigate_parent_directory(app, controller);
        }
        KeyCode::Char('d') | KeyCode::Delete if app.active_tab == ActiveTab::Playlist => {
            delete_selected_queue_track(app, controller);
        }
        KeyCode::Char('c') if app.active_tab == ActiveTab::Playlist => {
            let _ = controller.execute(MpdCommand::ClearQueue);
            app.queue.clear();
            app.update_filtered_indices();
            app.set_notification("🗑 Cleared Queue");
        }
        _ => {}
    }
}

fn toggle_play_pause(app: &mut AppState, controller: &mut MpdController) {
    let _ = controller.execute(MpdCommand::TogglePause);
    app.status = controller.fetch_status();
    match app.status.state {
        PlaybackState::Playing => app.set_notification("▶ Playing"),
        PlaybackState::Paused => app.set_notification("⏸ Paused"),
        _ => {}
    }
}

fn adjust_volume(app: &mut AppState, controller: &mut MpdController, delta: i8) {
    let _ = controller.execute(MpdCommand::ChangeVolume(delta));
    app.status = controller.fetch_status();
    app.set_notification(format!("🔊 Volume: {}%", app.status.volume));
}

fn toggle_resume_mode(app: &mut AppState) {
    app.resume_mode = !app.resume_mode;
    app.save_current_state();
    if app.resume_mode {
        app.set_notification("📍 Resume Mode Enabled (Remember exact position)");
    } else {
        app.set_notification("➡️ Resume Mode Disabled (Start from beginning)");
    }
}

fn toggle_random(app: &mut AppState, controller: &mut MpdController) {
    let _ = controller.execute(MpdCommand::ToggleRandom);
    app.status = controller.fetch_status();
    let msg = if app.status.random {
        "🔀 Random Playback Enabled"
    } else {
        "➡️ Random Playback Disabled"
    };
    app.set_notification(msg);
}

fn toggle_repeat(app: &mut AppState, controller: &mut MpdController) {
    let _ = controller.execute(MpdCommand::ToggleRepeat);
    app.status = controller.fetch_status();
    let msg = if app.status.repeat {
        "🔁 Repeat Mode Enabled"
    } else {
        "➡️ Repeat Mode Disabled"
    };
    app.set_notification(msg);
}

fn toggle_single(app: &mut AppState, controller: &mut MpdController) {
    let _ = controller.execute(MpdCommand::ToggleSingle);
    app.status = controller.fetch_status();
    let msg = if app.status.single {
        "🔁 Single Track Loop Enabled"
    } else {
        "➡️ Single Track Loop Disabled"
    };
    app.set_notification(msg);
}

fn trigger_context_immersion(app: &mut AppState, controller: &mut MpdController) {
    let target_path = if !app.browser_path.is_empty() {
        Some(app.browser_path.clone())
    } else if app.active_tab == ActiveTab::Browser {
        app.browser_entries
            .get(app.browser_selected)
            .map(|e| e.path.clone())
    } else {
        None
    };

    let notif_name = target_path.clone().unwrap_or_else(|| "Full Library".into());
    let _ = controller.execute(MpdCommand::ImmersionMode(target_path));
    app.queue = controller.fetch_queue();
    app.update_filtered_indices();
    app.set_notification(format!("🎧 Shuffled Immersion: '{}'", notif_name));
}

fn trigger_global_immersion(app: &mut AppState, controller: &mut MpdController) {
    let _ = controller.execute(MpdCommand::ImmersionMode(None));
    app.queue = controller.fetch_queue();
    app.update_filtered_indices();
    app.set_notification("🎧 Global Full Library Immersion Mode!");
}

fn toggle_hidden_files(app: &mut AppState, controller: &mut MpdController) {
    app.show_hidden = !app.show_hidden;
    app.browser_entries = controller.fetch_directory(&app.browser_path, app.show_hidden);
    app.browser_selected = 0;
    let msg = if app.show_hidden {
        "👁 Showing Hidden Files"
    } else {
        "🙈 Hiding Hidden Files"
    };
    app.set_notification(msg);
}

fn handle_enter_key(app: &mut AppState, controller: &mut MpdController) {
    match app.active_tab {
        ActiveTab::Playlist => {
            if let Some(song_idx) = app.selected_song_index() {
                let _ = controller.execute(MpdCommand::PlayIndex(song_idx));
                app.set_notification("▶ Playing track");
            }
        }
        ActiveTab::Browser => {
            let Some(entry) = app.browser_entries.get(app.browser_selected).cloned() else {
                return;
            };
            if entry.is_dir {
                app.browser_history.push(app.browser_path.clone());
                app.browser_path = entry.path;
                app.browser_entries =
                    controller.fetch_directory(&app.browser_path, app.show_hidden);
                app.browser_selected = 0;
            } else {
                queue_selected_browser_entry(app, controller, "Added");
            }
        }
    }
}

fn queue_selected_browser_entry(app: &mut AppState, controller: &mut MpdController, verb: &str) {
    let Some(entry) = app.browser_entries.get(app.browser_selected).cloned() else {
        return;
    };
    let was_empty = app.queue.is_empty();
    if controller.execute(MpdCommand::AddPath(entry.path)).is_err() {
        app.set_notification(format!("❌ Failed to queue '{}'", entry.name));
        return;
    }

    if was_empty || app.status.state == PlaybackState::Stopped {
        let _ = controller.execute(MpdCommand::TogglePause);
    }
    app.queue = controller.fetch_queue();
    app.update_filtered_indices();
    app.set_notification(format!("➕ {} '{}'", verb, entry.name));
}

fn navigate_parent_directory(app: &mut AppState, controller: &mut MpdController) {
    if let Some(parent) = app.browser_history.pop() {
        app.browser_path = parent;
        app.browser_entries = controller.fetch_directory(&app.browser_path, app.show_hidden);
        app.browser_selected = 0;
    } else if !app.browser_path.is_empty() {
        app.browser_path.clear();
        app.browser_entries = controller.fetch_directory("", app.show_hidden);
        app.browser_selected = 0;
    }
}

fn delete_selected_queue_track(app: &mut AppState, controller: &mut MpdController) {
    let Some(song_idx) = app.selected_song_index() else {
        return;
    };
    let Some(song) = app.queue.get(song_idx) else {
        return;
    };
    let _ = controller.execute(MpdCommand::DeleteIndex(song.id));
    app.queue = controller.fetch_queue();
    app.update_filtered_indices();
    app.set_notification("🗑 Removed track from Queue");
}
