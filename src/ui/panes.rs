use crate::app::{ActiveTab, AppState};
use crate::mpd_client::SongInfo;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
    Frame,
};

pub fn render_body(frame: &mut Frame, app: &AppState, area: Rect) {
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
        .split(area);

    render_browser_pane(frame, app, body_chunks[0]);
    render_playlist_pane(frame, app, body_chunks[1]);
}

pub fn render_footer(frame: &mut Frame, area: Rect) {
    let keybinds = vec![
        Span::styled(" [Tab] ", Style::default().fg(Color::LightYellow)),
        Span::raw("Switch Pane  "),
        Span::styled(" [Space] ", Style::default().fg(Color::LightYellow)),
        Span::raw("Play/Pause  "),
        Span::styled(
            " [i] ",
            Style::default()
                .fg(Color::LightMagenta)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("Immersion  "),
        Span::styled(
            " [A] ",
            Style::default()
                .fg(Color::LightCyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("Auto-Archive  "),
        Span::styled(" [m] ", Style::default().fg(Color::LightYellow)),
        Span::raw("Resume  "),
        Span::styled(" [r] ", Style::default().fg(Color::LightGreen)),
        Span::raw("Random  "),
        Span::styled(" [e] ", Style::default().fg(Color::LightGreen)),
        Span::raw("Repeat  "),
        Span::styled(" [l] ", Style::default().fg(Color::LightCyan)),
        Span::raw("Single  "),
        Span::styled(" [.] ", Style::default().fg(Color::LightCyan)),
        Span::raw("Hidden  "),
        Span::styled(" [+/-] ", Style::default().fg(Color::LightYellow)),
        Span::raw("Vol  "),
        Span::styled(" [/] ", Style::default().fg(Color::LightYellow)),
        Span::raw("Search  "),
        Span::styled(" [?] ", Style::default().fg(Color::White)),
        Span::raw("Help  "),
        Span::styled(" [q] ", Style::default().fg(Color::LightRed)),
        Span::raw("Quit"),
    ];

    let paragraph = Paragraph::new(Line::from(keybinds))
        .alignment(Alignment::Center)
        .style(Style::default().bg(Color::Rgb(20, 20, 30)));
    frame.render_widget(paragraph, area);
}

fn render_browser_pane(frame: &mut Frame, app: &AppState, area: Rect) {
    let is_active = app.active_tab == ActiveTab::Browser;
    let border_color = if is_active {
        Color::Rgb(255, 182, 193)
    } else {
        Color::DarkGray
    };
    let path_display = if app.browser_path.is_empty() {
        "Root"
    } else {
        &app.browser_path
    };
    let title_text = if app.show_hidden {
        format!(" 📂 Library [{}] (All) ", path_display)
    } else {
        format!(" 📂 Library [{}] ", path_display)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(if is_active {
            BorderType::Double
        } else {
            BorderType::Rounded
        })
        .border_style(Style::default().fg(border_color))
        .title(Span::styled(
            title_text,
            Style::default().fg(if is_active {
                Color::LightCyan
            } else {
                Color::Gray
            }),
        ));

    let items: Vec<ListItem> = app
        .browser_entries
        .iter()
        .enumerate()
        .map(|(idx, entry)| {
            let is_selected = is_active && idx == app.browser_selected;
            let icon = if entry.is_dir { "📁 " } else { "🎵 " };
            let style = browser_entry_style(is_selected, entry.is_dir);
            let prefix = if is_selected { "▸ " } else { "  " };
            ListItem::new(Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(icon, style),
                Span::styled(&entry.name, style),
            ]))
        })
        .collect();

    frame.render_widget(List::new(items).block(block), area);
}

fn browser_entry_style(is_selected: bool, is_dir: bool) -> Style {
    if is_selected {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Rgb(255, 182, 193))
            .add_modifier(Modifier::BOLD)
    } else if is_dir {
        Style::default().fg(Color::LightCyan)
    } else {
        Style::default().fg(Color::White)
    }
}

fn render_playlist_pane(frame: &mut Frame, app: &AppState, area: Rect) {
    let is_active = app.active_tab == ActiveTab::Playlist;
    let border_color = if is_active {
        Color::Rgb(255, 182, 193)
    } else {
        Color::DarkGray
    };
    let title = playlist_title(app);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(if is_active {
            BorderType::Double
        } else {
            BorderType::Rounded
        })
        .border_style(Style::default().fg(border_color))
        .title(Span::styled(
            title,
            Style::default().fg(if is_active {
                Color::LightMagenta
            } else {
                Color::Gray
            }),
        ));

    let filtered = app.search_mode || !app.search_query.is_empty();
    let items_count = if filtered {
        app.filtered_queue_indices.len()
    } else {
        app.queue.len()
    };
    let current_pos = app.status.current_song.as_ref().map(|s| s.pos);

    let items: Vec<ListItem> = (0..items_count)
        .map(|idx| {
            let song_idx = if filtered {
                app.filtered_queue_indices[idx]
            } else {
                idx
            };
            let song = &app.queue[song_idx];
            let is_selected = is_active && idx == app.playlist_selected;
            let is_playing = current_pos == Some(song.pos);
            build_playlist_item(app, song, is_selected, is_playing)
        })
        .collect();

    frame.render_widget(List::new(items).block(block), area);
}

fn playlist_title(app: &AppState) -> String {
    if app.search_mode {
        format!(" 🔍 SEARCH: {}█ ", app.search_query)
    } else if !app.search_query.is_empty() {
        format!(" 🔍 Filtered: '{}' ", app.search_query)
    } else {
        format!(" 🎵 Queue ({}) ", app.queue.len())
    }
}

fn build_playlist_item<'a>(
    app: &AppState,
    song: &'a SongInfo,
    is_selected: bool,
    is_playing: bool,
) -> ListItem<'a> {
    let cursor = match (is_playing, is_selected) {
        (true, true) => "▶▸",
        (true, false) => "▶ ",
        (false, true) => "▸ ",
        (false, false) => "  ",
    };
    let (pos_st, title_st, artist_st, dur_st, badge_st) =
        playlist_row_styles(is_selected, is_playing);
    let dur_str = song
        .duration
        .map(|d| format!("{:02}:{:02}", d.as_secs() / 60, d.as_secs() % 60))
        .unwrap_or_else(|| "--:--".into());

    let line_spans = vec![
        Span::styled(format!("{:2} ", cursor), title_st),
        Span::styled(format!("{:3}. ", song.pos + 1), pos_st),
        Span::styled(format!("{} ", song.title), title_st),
        Span::styled(format!("— {} ", song.artist), artist_st),
        Span::styled(format!("({})", dur_str), dur_st),
        playlist_archive_badge(app, song, badge_st),
    ];
    ListItem::new(Line::from(line_spans))
}

fn playlist_row_styles(is_selected: bool, is_playing: bool) -> (Style, Style, Style, Style, Style) {
    if is_selected {
        let bg = Color::Rgb(255, 192, 203);
        return (
            Style::default()
                .bg(bg)
                .fg(Color::Rgb(60, 20, 50))
                .add_modifier(Modifier::BOLD),
            Style::default()
                .bg(bg)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            Style::default().bg(bg).fg(Color::Rgb(50, 20, 60)),
            Style::default()
                .bg(bg)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            Style::default()
                .bg(bg)
                .fg(Color::Rgb(0, 40, 90))
                .add_modifier(Modifier::BOLD),
        );
    }
    let title_style = if is_playing {
        Style::default()
            .fg(Color::LightGreen)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let badge_style = if is_playing {
        Style::default()
            .fg(Color::LightGreen)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Rgb(255, 182, 193))
    };
    (
        Style::default().fg(Color::DarkGray),
        title_style,
        Style::default().fg(Color::LightCyan),
        Style::default().fg(Color::LightYellow),
        badge_style,
    )
}

fn playlist_archive_badge(app: &AppState, song: &SongInfo, style: Style) -> Span<'static> {
    let cfg = &app.persistent_state.auto_archive;
    let total_dur = song.duration.map(|d| d.as_secs_f64()).unwrap_or(0.0);
    if !cfg.enabled || total_dur <= 0.0 {
        return Span::raw("");
    }
    let accum_secs = app
        .persistent_state
        .listen_times_secs
        .get(&song.file)
        .copied()
        .unwrap_or(0.0);
    let single_req = (cfg.completion_percent as f64 / 100.0) * total_dur;
    let total_req = cfg.required_listens as f64 * single_req;
    let current_plays = if single_req > 0.0 {
        (accum_secs / single_req).floor() as u32
    } else {
        0
    };
    let remaining_secs = (total_req - accum_secs).max(0.0) as u64;
    Span::styled(
        format!(
            " [ {}/{}x • {:02}:{:02} left ]",
            current_plays,
            cfg.required_listens,
            remaining_secs / 60,
            remaining_secs % 60
        ),
        style,
    )
}
