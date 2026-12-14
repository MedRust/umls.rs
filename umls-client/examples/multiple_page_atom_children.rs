//! Browse multiple pages of UMLS atom children in a terminal UI using [`umls_client::children::Children`].
//!
//! The example requires a UMLS server base URL, API key, and optional release version.
//! These can be provided via environment variables or command-line arguments.
//!
//! | ENV | Argument | Description |
//! | :--- | :--- | :--- |
//! | `UMLS_BASE_URL` | `--base-url` | UMLS REST API base URL (ending in `/`) |
//! | `UMLS_API_KEY` | `--api-key` | UMLS REST API key |
//! | `UMLS_VERSION` | `--version` | UMLS release version (default: `current`) |
//! | — | `--aui` | Optional AUI to load immediately on startup (for example `A10134087`) |
//! | — | `--page-size` | Number of atom children requested per page (default: `25`) |
//!
//! # Example
//!
//! ```sh
//! cargo run -p umls-client --features reqwest --example multiple_page_atom_children -- \
//!     --base-url https://uts-ws.nlm.nih.gov/rest/ \
//!     --api-key YOUR_API_KEY \
//!     --aui A10134087
//! ```

mod common;

use std::{error::Error, num::NonZeroU64, time::Duration};

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Text},
    widgets::{Block, Cell, Paragraph, Row, Table, TableState, Wrap},
};
use umls_client::{
    children::Children,
    config::Config,
    core::aui::Aui,
    dto::{atom::AtomResponse, batch::Batch},
    search::Page,
    types,
};
use umls_http::reqwest;
use umls_util::Content;

type AtomChildrenPage =
    Page<Content<AtomResponse>, Children<reqwest::Client, types::Atom, Batch<Aui>>>;

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    common: common::Args,

    /// Optional Atom Unique Identifier (AUI) to fetch children for on startup.
    #[arg(long)]
    aui: Option<Aui>,

    /// Maximum number of atom children requested per page.
    #[arg(long, default_value = "25")]
    page_size: NonZeroU64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Input,
    Results,
}

struct App {
    input: String,
    active_aui: Option<Aui>,
    page_size: NonZeroU64,
    retry_target: Option<(Aui, NonZeroU64)>,
    page: Option<AtomChildrenPage>,
    focus: Focus,
    selection: TableState,
    status: String,
}

impl App {
    fn new(initial_aui: Option<&Aui>, page_size: NonZeroU64) -> Self {
        Self {
            input: initial_aui.map(ToString::to_string).unwrap_or_default(),
            active_aui: None,
            page_size,
            retry_target: None,
            page: None,
            focus: Focus::Input,
            selection: TableState::default(),
            status: "Enter an AUI (for example A10134087), then press Enter.".into(),
        }
    }

    fn move_selection(&mut self, next: bool) {
        let count = self
            .page
            .as_ref()
            .map_or(0, |page| page.content().list().len());
        if count == 0 {
            self.selection.select(None);
            return;
        }
        let target = self.selection.selected().map_or(0, |index| {
            if next {
                (index + 1).min(count - 1)
            } else {
                index.saturating_sub(1)
            }
        });
        self.selection.select(Some(target));
    }

    fn select_first(&mut self) {
        let count = self
            .page
            .as_ref()
            .map_or(0, |page| page.content().list().len());
        self.selection.select((count > 0).then_some(0));
    }

    fn select_last(&mut self) {
        let last = self
            .page
            .as_ref()
            .and_then(|page| page.content().list().len().checked_sub(1));
        self.selection.select(last);
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Cli::parse();
    let initial_aui = args.aui;
    let page_size = args.page_size;
    let config = common::config_from_args(args.common)?;

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &config, initial_aui, page_size).await;
    ratatui::restore();
    result
}

async fn run(
    terminal: &mut DefaultTerminal,
    config: &Config,
    initial_aui: Option<Aui>,
    page_size: NonZeroU64,
) -> Result<(), Box<dyn Error>> {
    let mut app = App::new(initial_aui.as_ref(), page_size);
    let client = reqwest::Client::default();

    if let Some(aui) = initial_aui {
        load_page(&mut app, aui, NonZeroU64::MIN, config, &client, terminal).await?;
    }

    loop {
        terminal.draw(|frame| render(frame, &mut app))?;
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        if key.code == KeyCode::Esc
            || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            return Ok(());
        }
        if key.code == KeyCode::Tab {
            app.focus = match app.focus {
                Focus::Input => Focus::Results,
                Focus::Results => Focus::Input,
            };
            continue;
        }

        match app.focus {
            Focus::Input => match key.code {
                KeyCode::Enter => match app.input.trim().parse::<Aui>() {
                    Ok(aui) => {
                        load_page(&mut app, aui, NonZeroU64::MIN, config, &client, terminal)
                            .await?;
                    }
                    Err(error) => app.status = format!("Invalid AUI: {error}"),
                },
                KeyCode::Backspace => {
                    app.input.pop();
                }
                // AUIs consist of ASCII letters and digits only (e.g. A10134087).
                KeyCode::Char(c) if c.is_ascii_alphanumeric() => app.input.push(c),
                _ => {}
            },
            Focus::Results => match key.code {
                KeyCode::Char('q') => return Ok(()),
                KeyCode::Char('/') => app.focus = Focus::Input,
                KeyCode::Down | KeyCode::Char('j') => app.move_selection(true),
                KeyCode::Up | KeyCode::Char('k') => app.move_selection(false),
                KeyCode::Home => app.select_first(),
                KeyCode::End => app.select_last(),
                KeyCode::Char('n') | KeyCode::Right => {
                    change_page(&mut app, true, config, &client, terminal).await?;
                }
                KeyCode::Char('p') | KeyCode::Left => {
                    change_page(&mut app, false, config, &client, terminal).await?;
                }
                KeyCode::Char('r') => {
                    if let Some((aui, number)) = app.retry_target.clone().or_else(|| {
                        app.active_aui
                            .clone()
                            .zip(app.page.as_ref().map(Page::number))
                    }) {
                        load_page(&mut app, aui, number, config, &client, terminal).await?;
                    } else {
                        app.status = "Enter an AUI first.".into();
                    }
                }
                _ => {}
            },
        }
    }
}

async fn load_page(
    app: &mut App,
    aui: Aui,
    number: NonZeroU64,
    config: &Config,
    client: &reqwest::Client,
    terminal: &mut DefaultTerminal,
) -> Result<(), Box<dyn Error>> {
    app.status = format!("Loading atom children for {aui}, page {number}…");
    terminal.draw(|frame| render(frame, app))?;

    let batch = Batch::new(app.page_size, number, aui.clone());
    match Children::<_, types::Atom, _>::new(batch)
        .with_client(client.clone())
        .fetch(config)
        .await
    {
        Ok(response) => {
            let page = response.into_page();
            set_loaded_page(app, aui, page);
        }
        Err(error) => {
            app.active_aui = Some(aui.clone());
            app.retry_target = Some((aui, number));
            app.status = format!("Request failed for page {number}: {error}. Press r to retry.");
        }
    }

    Ok(())
}

async fn change_page(
    app: &mut App,
    next: bool,
    config: &Config,
    client: &reqwest::Client,
    terminal: &mut DefaultTerminal,
) -> Result<(), Box<dyn Error>> {
    let Some(current_page) = app.page.as_ref() else {
        if let Some((aui, number)) = app.retry_target.clone() {
            return load_page(app, aui, number, config, client, terminal).await;
        }
        app.status = "Enter an AUI first.".into();
        return Ok(());
    };

    if next && !current_page.has_next() {
        app.status = "Already at the last page; there is no next page.".into();
        return Ok(());
    }
    if !next && !current_page.has_previous() {
        app.status = "Already at the first page; there is no previous page.".into();
        return Ok(());
    }

    let current_number = current_page.number();
    let target_number = if next {
        current_number.saturating_add(1)
    } else {
        NonZeroU64::new(current_number.get().saturating_sub(1)).unwrap_or(NonZeroU64::MIN)
    };
    let aui = app
        .active_aui
        .clone()
        .unwrap_or_else(|| current_page.client().value().value().clone());

    app.status = format!(
        "Loading {} page ({target_number}) for {aui}…",
        if next { "next" } else { "previous" }
    );
    terminal.draw(|frame| render(frame, app))?;

    let page = app.page.take().expect("page presence checked above");
    let request = if next { page.next() } else { page.previous() };

    match request {
        Ok(children_request) => match children_request.fetch(config).await {
            Ok(response) => {
                let page = response.into_page();
                set_loaded_page(app, aui, page);
            }
            Err(error) => {
                app.retry_target = Some((aui, target_number));
                app.status = format!(
                    "Could not load page {target_number}: {error}. Press r to retry or Enter in AUI."
                );
            }
        },
        Err(error) => {
            app.retry_target = Some((aui, current_number));
            app.status = format!("Could not change page: {error}. Press r to reload.");
        }
    }

    Ok(())
}

fn set_loaded_page(app: &mut App, aui: Aui, page: AtomChildrenPage) {
    let count = page.content().list().len();
    let number = page.number();
    let total = page.count();
    app.status = if count == 0 {
        format!("No atom children found for {aui}.")
    } else {
        format!("Loaded {count} atom children for {aui} (page {number} of {total}).")
    };
    app.active_aui = Some(aui);
    app.retry_target = None;
    app.page = Some(page);
    app.select_first();
    app.focus = Focus::Results;
}

fn render(frame: &mut Frame<'_>, app: &mut App) {
    let [input_area, table_area, detail_area, status_area, help_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(5),
        Constraint::Length(3),
        Constraint::Length(2),
    ])
    .areas(frame.area());

    render_input(frame, app, input_area);
    render_table(frame, app, table_area);
    render_detail(frame, app, detail_area);
    render_status(frame, app, status_area);

    frame.render_widget(
        Paragraph::new(match app.focus {
            Focus::Input => "Enter fetch • Backspace edit • Tab results • Esc/Ctrl-C quit",
            Focus::Results => {
                "↑/↓ or j/k select • Home/End jump • n/→ next page • p/← previous page\nr retry/reload • Tab or / edit AUI • q/Esc/Ctrl-C quit"
            }
        })
        .style(Style::default().fg(Color::DarkGray)),
        help_area,
    );
}

fn render_input(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let input_width = area.width.saturating_sub(2) as usize;
    let visible_chars = app.input.chars().count();
    let skip = visible_chars.saturating_sub(input_width.saturating_sub(1));
    let visible_input: String = app.input.chars().skip(skip).collect();

    frame.render_widget(
        Paragraph::new(visible_input.as_str())
            .block(Block::bordered().title(" AUI — Enter to fetch "))
            .style(if app.focus == Focus::Input {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            }),
        area,
    );

    if app.focus == Focus::Input && area.width > 2 && area.height > 2 {
        let cursor_offset = u16::try_from(visible_input.chars().count()).unwrap_or(u16::MAX);
        frame.set_cursor_position((area.x.saturating_add(1 + cursor_offset), area.y + 1));
    }
}

fn render_table(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let title = app.page.as_ref().map_or_else(
        || " Atom Children ".to_owned(),
        |page| {
            let aui = app
                .active_aui
                .as_ref()
                .map_or_else(|| page.client().value().value().as_str(), Aui::as_str);
            format!(
                " {aui} — page {} of {} ({} items) — prev: {} / next: {} ",
                page.number(),
                page.count().get(),
                page.content().list().len(),
                if page.has_previous() { "p" } else { "—" },
                if page.has_next() { "n" } else { "—" }
            )
        },
    );

    let header = Row::new([
        "#",
        "AUI",
        "Name",
        "Root source",
        "Term type",
        "Lang",
        "Obs",
        "Supp",
    ])
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );

    let start_index = app.page.as_ref().map_or(0, |page| {
        (page.number().get().saturating_sub(1)).saturating_mul(page.size().get())
    });

    let rows = app
        .page
        .as_ref()
        .into_iter()
        .flat_map(|page| page.content().list().iter().enumerate())
        .map(|(index, atom)| {
            let row_number = start_index.saturating_add(index as u64 + 1);
            let name = atom
                .name
                .as_str()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            Row::new([
                Cell::from(row_number.to_string()),
                Cell::from(atom.ui.as_str().to_owned()),
                Cell::from(name),
                Cell::from(atom.root_source.as_str().to_owned()),
                Cell::from(atom.term_type.as_str().to_owned()),
                Cell::from(atom.language.as_str().to_owned()),
                Cell::from(if atom.obsolete { "yes" } else { "no" }),
                Cell::from(if atom.suppressible { "yes" } else { "no" }),
            ])
        });

    let table = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Length(11),
            Constraint::Fill(1),
            Constraint::Length(16),
            Constraint::Length(10),
            Constraint::Length(6),
            Constraint::Length(5),
            Constraint::Length(5),
        ],
    )
    .header(header)
    .column_spacing(1)
    .block(
        Block::bordered()
            .title(title)
            .style(if app.focus == Focus::Results {
                Style::default().fg(Color::White)
            } else {
                Style::default().fg(Color::Gray)
            }),
    )
    .row_highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol("▶ ");

    frame.render_stateful_widget(table, area, &mut app.selection);
}

fn render_detail(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let selected = app.page.as_ref().and_then(|page| {
        app.selection
            .selected()
            .and_then(|index| page.content().list().get(index))
    });

    let text = selected.map_or_else(
        || Text::from("Select an atom child row to view its full details."),
        |atom| {
            Text::from(vec![
                Line::from(format!(
                    "AUI: {}   Source: {}   Term type: {}   Language: {}   Obsolete: {}   Suppressible: {}",
                    atom.ui,
                    atom.root_source,
                    atom.term_type,
                    atom.language,
                    atom.obsolete,
                    atom.suppressible
                )),
                Line::from(format!("Name: {}", atom.name)),
            ])
        },
    );

    frame.render_widget(
        Paragraph::new(text)
            .block(Block::bordered().title(" Selected Atom "))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_status(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let active_aui = app
        .active_aui
        .as_ref()
        .map_or_else(String::new, |aui| format!(" [{aui}]"));

    frame.render_widget(
        Paragraph::new(app.status.as_str())
            .block(Block::bordered().title(format!(" Status{active_aui} ")))
            .wrap(Wrap { trim: true }),
        area,
    );
}
