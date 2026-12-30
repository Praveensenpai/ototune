mod app;
mod archive;
mod input;
mod mpd_client;
mod state;
mod ui;

use anyhow::Result;
use app::AppState;
use clap::Parser;
use crossterm::{
    event::{self, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use mpd_client::{MpdCommand, MpdController};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    env,
    io::{stdout, Stdout},
    time::{Duration, Instant},
};

#[derive(Parser, Debug)]
#[command(
    name = "ototune",
    author = "Praveen Senpai",
    version = env!("CARGO_PKG_VERSION"),
    disable_version_flag = true,
    about = "Minimal aesthetic Rust TUI MPD player tailored for daily listening and AJATT audio immersion"
)]
struct Args {
    /// MPD address (host:port or host)
    #[arg(short, long, default_value = "127.0.0.1:6600")]
    address: String,

    /// Start immediately in AJATT Immersion Mode
    #[arg(short, long)]
    immersion: bool,

    /// Show hidden files and folders (.stfolder, etc.)
    #[arg(short = 'H', long)]
    show_hidden: bool,

    /// Resume playback from last saved position
    #[arg(short, long)]
    resume: bool,

    /// Print version information (-v or -V or --version)
    #[arg(short = 'v', short_alias = 'V', long = "version", action = clap::ArgAction::Version)]
    version_flag: Option<bool>,
}

const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/ototune",
    "ototune",
    env!("CARGO_PKG_VERSION"),
    "OTOTUNE_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "ototune-linux-x86_64.tar.gz",
));

#[tokio::main]
async fn main() -> Result<()> {
    let raw_args: Vec<String> = env::args().collect();
    if raw_args.get(1).is_some_and(|a| a == "update") {
        let yes = raw_args.iter().skip(2).any(|a| a == "-y" || a == "--yes");
        koushin::run_update_cli(&UPDATE, yes).map_err(|e| anyhow::anyhow!(e))?;
        return Ok(());
    }
    let update_rx = koushin::spawn_background_check(&UPDATE);
    let args = Args::parse();
    let mut controller = MpdController::new(resolve_mpd_address(&args.address));
    if args.immersion {
        let _ = controller.execute(MpdCommand::ImmersionMode(None));
    }

    let mut terminal = init_terminal()?;
    let mut app = build_initial_app(&args, &mut controller);
    run_event_loop(&mut terminal, &mut app, &mut controller)?;
    app.save_current_state();

    let res = restore_terminal(&mut terminal);
    koushin::report_if_ready(&UPDATE, update_rx);
    res
}

fn resolve_mpd_address(arg_addr: &str) -> String {
    if arg_addr != "127.0.0.1:6600" {
        return arg_addr.to_string();
    }
    let host = env::var("MPD_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = env::var("MPD_PORT").unwrap_or_else(|_| "6600".into());
    format!("{}:{}", host, port)
}

fn init_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;
    Ok(Terminal::new(CrosstermBackend::new(out))?)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn build_initial_app(args: &Args, controller: &mut MpdController) -> AppState {
    let mut app = AppState::new();
    if args.show_hidden {
        app.show_hidden = true;
    }
    if args.resume {
        app.resume_mode = true;
    }

    app.status = controller.fetch_status();
    app.queue = controller.fetch_queue();
    app.update_filtered_indices();
    app.load_initial_directory(controller);

    if app.resume_mode && app.queue.is_empty() {
        app.attempt_resume_playback(controller);
    } else if args.immersion {
        app.set_notification("🎧 Started in AJATT Immersion Mode!");
    }
    app
}

fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut AppState,
    controller: &mut MpdController,
) -> Result<()> {
    let mut last_tick = Instant::now();
    let mut last_save = Instant::now();
    let tick_rate = Duration::from_millis(250);

    while app.running {
        terminal.draw(|f| ui::render_ui(f, app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                input::handle_key_event(app, controller, key);
            }
        }

        if last_tick.elapsed() < tick_rate {
            continue;
        }
        tick_refresh(
            app,
            controller,
            last_tick.elapsed().as_secs_f64(),
            &mut last_save,
        );
        last_tick = Instant::now();
    }
    Ok(())
}

fn tick_refresh(
    app: &mut AppState,
    controller: &mut MpdController,
    delta_secs: f64,
    last_save: &mut Instant,
) {
    app.status = controller.fetch_status();
    let new_queue = controller.fetch_queue();
    let len_changed = new_queue.len() != app.queue.len();
    app.queue = new_queue;
    if len_changed {
        app.update_filtered_indices();
    }
    app.check_auto_archive(controller, delta_secs);

    if last_save.elapsed() >= Duration::from_secs(1) {
        app.save_current_state();
        *last_save = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::Args;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Args::command().debug_assert();
    }
}
