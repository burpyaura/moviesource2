mod api;
mod app;
mod config;
mod ui;

use anyhow::Result;
use app::{App, Cmd, Msg};
use clap::Parser;
use crossterm::event::{self, Event, KeyEvent};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::style::Color;
use ratatui::Terminal;
use std::io::stdout;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Parser, Debug)]
#[command(name = "pikashow-tui", version, about = "Browse and stream your AI video library from the terminal")]
struct Cli {
    /// Path to a config file.
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Force demo mode with bundled sample clips.
    #[arg(long)]
    demo: bool,

    /// Override the external player command (default: mpv).
    #[arg(long)]
    player: Option<String>,

    /// Write an example config to the default location and exit.
    #[arg(long)]
    init_config: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.init_config {
        let path = cli
            .config
            .clone()
            .or_else(config::Config::default_path)
            .unwrap_or_else(|| PathBuf::from("pikashow-tui.toml"));
        config::Config::default().write_example(&path)?;
        println!("Wrote example config to {}", path.display());
        return Ok(());
    }

    let mut cfg = config::Config::load(cli.config.as_deref())?;

    if cli.demo {
        cfg.api.demo = true;
    }
    if let Some(player) = cli.player {
        cfg.player.command = player;
    }

    let demo = cfg.api.demo;
    let accent = parse_color(&cfg.ui.accent);
    let player = cfg.player.clone();
    let client = api::ApiClient::new(cfg)?;

    install_panic_hook();
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend)?;

    let result = run(&mut terminal, client, demo, accent, player).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

async fn run(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    client: api::ApiClient,
    demo: bool,
    accent: Color,
    player: config::PlayerConfig,
) -> Result<()> {
    let mut app = App::new(demo, accent);

    let (tx, mut rx) = mpsc::channel::<Msg>(64);
    let (ktx, mut krx) = mpsc::unbounded_channel::<KeyEvent>();

    std::thread::spawn(move || loop {
        match event::read() {
            Ok(Event::Key(k)) => {
                if ktx.send(k).is_err() {
                    break;
                }
            }
            Ok(_) => {}
            Err(_) => break,
        }
    });

    spawn_cmd(Cmd::List, client.clone(), tx.clone(), player.clone());

    let mut ticker = tokio::time::interval(Duration::from_millis(250));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        tokio::select! {
            maybe_key = krx.recv() => {
                if let Some(key) = maybe_key {
                    if let Some(cmd) = app.handle_key(key) {
                        spawn_cmd(cmd, client.clone(), tx.clone(), player.clone());
                    }
                }
            }
            maybe_msg = rx.recv() => {
                if let Some(msg) = maybe_msg {
                    app.on_msg(msg);
                }
            }
            _ = ticker.tick() => {}
        }

        if app.quit {
            break;
        }
    }

    Ok(())
}

fn spawn_cmd(
    cmd: Cmd,
    client: api::ApiClient,
    tx: mpsc::Sender<Msg>,
    player: config::PlayerConfig,
) {
    tokio::spawn(async move {
        match cmd {
            Cmd::List => match client.list().await {
                Ok(v) => {
                    let _ = tx.send(Msg::Videos(v)).await;
                }
                Err(e) => {
                    let _ = tx.send(Msg::Error(e.to_string())).await;
                }
            },
            Cmd::Search(q) => match client.search(&q).await {
                Ok(v) => {
                    let _ = tx.send(Msg::Videos(v)).await;
                }
                Err(e) => {
                    let _ = tx.send(Msg::Error(e.to_string())).await;
                }
            },
            Cmd::Detail(id) => match client.detail(&id).await {
                Ok(v) => {
                    let _ = tx.send(Msg::Detail(v)).await;
                }
                Err(e) => {
                    let _ = tx.send(Msg::Error(e.to_string())).await;
                }
            },
            Cmd::Play(video) => match client.stream_url(&video).await {
                Ok(url) => {
                    let mut command = std::process::Command::new(&player.command);
                    command.args(&player.args).arg(&url);
                    match command.spawn() {
                        Ok(_) => {
                            let _ = tx
                                .send(Msg::Status(format!(
                                    "Playing “{}” in {}",
                                    video.title, player.command
                                )))
                                .await;
                        }
                        Err(e) => {
                            let _ = tx
                                .send(Msg::Error(format!(
                                    "could not launch {}: {e}",
                                    player.command
                                )))
                                .await;
                        }
                    }
                }
                Err(e) => {
                    let _ = tx.send(Msg::Error(e.to_string())).await;
                }
            },
        }
    });
}

fn parse_color(name: &str) -> Color {
    match name.to_lowercase().as_str() {
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "gray" | "grey" => Color::Gray,
        _ => Color::Cyan,
    }
}

fn install_panic_hook() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);
        hook(info);
    }));
}
