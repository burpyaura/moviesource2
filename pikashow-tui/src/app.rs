use crate::api::Video;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Browse,
    Detail,
    Help,
}

#[derive(Debug)]
pub enum Msg {
    Videos(Vec<Video>),
    Detail(Video),
    Error(String),
    Status(String),
}

pub enum Cmd {
    List,
    Search(String),
    Detail(String),
    Play(Video),
}

pub struct App {
    pub screen: Screen,
    pub query: String,
    pub editing: bool,
    pub videos: Vec<Video>,
    pub selected: usize,
    pub detail: Option<Video>,
    pub detail_scroll: u16,
    pub status: String,
    pub loading: bool,
    pub quit: bool,
    pub demo: bool,
    pub accent: ratatui::style::Color,
}

impl App {
    pub fn new(demo: bool, accent: ratatui::style::Color) -> Self {
        Self {
            screen: Screen::Browse,
            query: String::new(),
            editing: false,
            videos: Vec::new(),
            selected: 0,
            detail: None,
            detail_scroll: 0,
            status: "Loading library…".to_string(),
            loading: true,
            quit: false,
            demo,
            accent,
        }
    }

    pub fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Videos(v) => {
                self.status = format!("{} videos", v.len());
                self.videos = v;
                self.selected = 0;
                self.loading = false;
            }
            Msg::Detail(v) => {
                self.detail = Some(v);
                self.detail_scroll = 0;
                self.screen = Screen::Detail;
                self.loading = false;
            }
            Msg::Error(e) => {
                self.status = format!("Error: {e}");
                self.loading = false;
            }
            Msg::Status(s) => {
                self.status = s;
                self.loading = false;
            }
        }
    }

    pub fn selected_video(&self) -> Option<&Video> {
        self.videos.get(self.selected)
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Option<Cmd> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return None;
        }

        if self.editing {
            match key.code {
                KeyCode::Enter => {
                    self.editing = false;
                    let q = self.query.trim().to_string();
                    self.loading = true;
                    self.status = if q.is_empty() {
                        "Loading library…".into()
                    } else {
                        format!("Searching “{q}”…")
                    };
                    return Some(if q.is_empty() {
                        Cmd::List
                    } else {
                        Cmd::Search(q)
                    });
                }
                KeyCode::Esc => {
                    self.editing = false;
                }
                KeyCode::Backspace => {
                    self.query.pop();
                }
                KeyCode::Char(c) => {
                    self.query.push(c);
                }
                _ => {}
            }
            return None;
        }

        match self.screen {
            Screen::Help => {
                self.screen = Screen::Browse;
                None
            }
            Screen::Detail => match key.code {
                KeyCode::Esc | KeyCode::Backspace | KeyCode::Char('h') => {
                    self.screen = Screen::Browse;
                    None
                }
                KeyCode::Char('j') | KeyCode::Down => {
                    self.detail_scroll = self.detail_scroll.saturating_add(1);
                    None
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    self.detail_scroll = self.detail_scroll.saturating_sub(1);
                    None
                }
                KeyCode::Char('p') | KeyCode::Enter => {
                    self.detail.clone().map(Cmd::Play)
                }
                KeyCode::Char('q') => {
                    self.quit = true;
                    None
                }
                _ => None,
            },
            Screen::Browse => match key.code {
                KeyCode::Char('q') => {
                    self.quit = true;
                    None
                }
                KeyCode::Char('?') => {
                    self.screen = Screen::Help;
                    None
                }
                KeyCode::Char('/') => {
                    self.editing = true;
                    self.query.clear();
                    None
                }
                KeyCode::Char('j') | KeyCode::Down => {
                    if !self.videos.is_empty() {
                        self.selected = (self.selected + 1).min(self.videos.len() - 1);
                    }
                    None
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    self.selected = self.selected.saturating_sub(1);
                    None
                }
                KeyCode::Char('g') | KeyCode::Home => {
                    self.selected = 0;
                    None
                }
                KeyCode::Char('G') | KeyCode::End => {
                    if !self.videos.is_empty() {
                        self.selected = self.videos.len() - 1;
                    }
                    None
                }
                KeyCode::Char('r') => {
                    self.loading = true;
                    self.status = "Refreshing…".into();
                    Some(Cmd::List)
                }
                KeyCode::Char('p') => {
                    self.selected_video().cloned().map(Cmd::Play)
                }
                KeyCode::Enter => self.selected_video().map(|v| Cmd::Detail(v.id.clone())),
                _ => None,
            },
        }
    }
}
