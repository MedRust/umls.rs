//! Browse multiple pages of UMLS source-asserted children in a terminal UI using
//! [`umls_client::children::Children`].
//!
//! The example requires a UMLS server base URL, API key, and optional release version.
//! These can be provided via environment variables or command-line arguments.
//!
//! | ENV | Argument | Description |
//! | :--- | :--- | :--- |
//! | `UMLS_BASE_URL` | `--base-url` | UMLS REST API base URL (ending in `/`) |
//! | `UMLS_API_KEY` | `--api-key` | UMLS REST API key |
//! | `UMLS_VERSION` | `--version` | UMLS release version (default: `current`) |
//! | — | `--source` | Optional root source vocabulary to load on startup (for example `SNOMEDCT_US`) |
//! | — | `--code` | Optional source concept code to load on startup (for example `9468002`) |
//! | — | `--page-size` | Number of source-asserted children requested per page (default: `25`) |
//!
//! # Example
//!
//! ```sh
//! cargo run -p umls-client --features reqwest --example multiple_page_source_asserted_children -- \
//!     --base-url https://uts-ws.nlm.nih.gov/rest/ \
//!     --api-key YOUR_API_KEY \
//!     --source SNOMEDCT_US \
//!     --code 9468002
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
    dto::{
        batch::Batch,
        display_name::DisplayName,
        source::{SourceAtomCluster, SourceConcept},
    },
    search::Page,
    types,
};
use umls_http::reqwest;
use umls_util::Content;

type SourceChildrenPage = Page<
    Content<SourceAtomCluster>,
    Children<reqwest::Client, types::Source, Batch<SourceConcept>>,
>;

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    common: common::Args,

    /// Optional root source vocabulary abbreviation (for example SNOMEDCT_US).
    #[arg(long)]
    source: Option<DisplayName>,

    /// Optional source concept code (for example 9468002).
    #[arg(long)]
    code: Option<DisplayName>,

    /// Maximum number of source-asserted children requested per page.
    #[arg(long, default_value = "25")]
    page_size: NonZeroU64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Source,
    Code,
    Results,
}

struct App {
    source_input: String,
    code_input: String,
    active_concept: Option<SourceConcept>,
    page_size: NonZeroU64,
    retry_target: Option<(SourceConcept, NonZeroU64)>,
    page: Option<SourceChildrenPage>,
    focus: Focus,
    selection: TableState,
    status: String,
}

impl App {
    fn new(
        initial_source: Option<&DisplayName>,
        initial_code: Option<&DisplayName>,
        page_size: NonZeroU64,
    ) -> Self {
        let focus = if initial_source.is_some() && initial_code.is_none() {
            Focus::Code
        } else {
            Focus::Source
        };
        let status = match (initial_source, initial_code) {
            (Some(_), None) => "Enter a source concept code (for example 9468002), then press Enter.".into(),
            _ => "Enter a source (for example SNOMEDCT_US) and code (for example 9468002), then press Enter.".into(),
        };

        Self {
            source_input: initial_source.map(ToString::to_string).unwrap_or_default(),
            code_input: initial_code.map(ToString::to_string).unwrap_or_default(),
            active_concept: None,
            page_size,
            retry_target: None,
            page: None,
            focus,
            selection: TableState::default(),
            status,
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

    fn parse_concept(&self) -> Result<SourceConcept, String> {
        let source = self
            .source_input
            .trim()
            .parse::<DisplayName>()
            .map_err(|error| format!("Invalid source: {error}"))?;
        let code = self
            .code_input
            .trim()
            .parse::<DisplayName>()
            .map_err(|error| format!("Invalid code: {error}"))?;
        Ok(SourceConcept::new(source, code))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Cli::parse();
    let initial_source = args.source;
    let initial_code = args.code;
    let page_size = args.page_size;
    let config = common::config_from_args(args.common)?;

    let mut terminal = ratatui::init();
    let result = run(
        &mut terminal,
        &config,
        initial_source,
        initial_code,
        page_size,
    )
    .await;
    ratatui::restore();
    result
}

async fn run(
    terminal: &mut DefaultTerminal,
    config: &Config,
    initial_source: Option<DisplayName>,
    initial_code: Option<DisplayName>,
    page_size: NonZeroU64,
) -> Result<(), Box<dyn Error>> {
    let mut app = App::new(initial_source.as_ref(), initial_code.as_ref(), page_size);
    let client = reqwest::Client::default();

    if let (Some(source), Some(code)) = (initial_source, initial_code) {
        let concept = SourceConcept::new(source, code);
        load_page(
            &mut app,
            concept,
            NonZeroU64::MIN,
            config,
            &client,
            terminal,
        )
        .await?;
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
                Focus::Source => Focus::Code,
                Focus::Code => Focus::Results,
                Focus::Results => Focus::Source,
            };
            continue;
        }
        if key.code == KeyCode::BackTab {
            app.focus = match app.focus {
                Focus::Source => Focus::Results,
                Focus::Code => Focus::Source,
                Focus::Results => Focus::Code,
            };
            continue;
        }

        match app.focus {
            Focus::Source => match key.code {
                KeyCode::Enter => {
                    if app.code_input.trim().is_empty() {
                        app.focus = Focus::Code;
                        app.status =
                            "Now enter a concept code (for example 9468002), then press Enter."
                                .into();
                    } else {
                        submit_concept(&mut app, config, &client, terminal).await?;
                    }
                }
                KeyCode::Backspace => {
                    app.source_input.pop();
                }
                KeyCode::Char(c) if !c.is_control() => app.source_input.push(c),
                _ => {}
            },
            Focus::Code => match key.code {
                KeyCode::Enter => submit_concept(&mut app, config, &client, terminal).await?,
                KeyCode::Backspace => {
                    app.code_input.pop();
                }
                KeyCode::Char(c) if !c.is_control() => app.code_input.push(c),
                _ => {}
            },
            Focus::Results => match key.code {
                KeyCode::Char('q') => return Ok(()),
                KeyCode::Char('/') => app.focus = Focus::Source,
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
                    if let Some((concept, number)) = app.retry_target.clone().or_else(|| {
                        app.active_concept
                            .clone()
                            .zip(app.page.as_ref().map(Page::number))
                    }) {
                        load_page(&mut app, concept, number, config, &client, terminal).await?;
                    } else {
                        app.status = "Enter a source and code first.".into();
                    }
                }
                _ => {}
            },
        }
    }
}

async fn submit_concept(
    app: &mut App,
    config: &Config,
    client: &reqwest::Client,
    terminal: &mut DefaultTerminal,
) -> Result<(), Box<dyn Error>> {
    match app.parse_concept() {
        Ok(concept) => {
            load_page(app, concept, NonZeroU64::MIN, config, client, terminal).await?;
        }
        Err(message) => {
            if app.source_input.trim().is_empty() {
                app.focus = Focus::Source;
            } else if app.code_input.trim().is_empty() {
                app.focus = Focus::Code;
            }
            app.status = message;
        }
    }
    Ok(())
}

async fn load_page(
    app: &mut App,
    concept: SourceConcept,
    number: NonZeroU64,
    config: &Config,
    client: &reqwest::Client,
    terminal: &mut DefaultTerminal,
) -> Result<(), Box<dyn Error>> {
    let label = format!("{}/{}", concept.source(), concept.code());
    app.status = format!("Loading source-asserted children for {label}, page {number}…");
    terminal.draw(|frame| render(frame, app))?;

    let batch = Batch::new(app.page_size, number, concept.clone());
    match Children::<_, types::Source, _>::new(batch)
        .with_client(client.clone())
        .fetch(config)
        .await
    {
        Ok(response) => {
            let page = response.into_page();
            set_loaded_page(app, concept, page);
        }
        Err(error) => {
            app.active_concept = Some(concept.clone());
            app.retry_target = Some((concept, number));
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
        if let Some((concept, number)) = app.retry_target.clone() {
            return load_page(app, concept, number, config, client, terminal).await;
        }
        app.status = "Enter a source and code first.".into();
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
    let concept = app
        .active_concept
        .clone()
        .unwrap_or_else(|| current_page.client().value().value().clone());

    app.status = format!(
        "Loading {} page ({target_number}) for {}/{}…",
        if next { "next" } else { "previous" },
        concept.source(),
        concept.code()
    );
    terminal.draw(|frame| render(frame, app))?;

    let page = app.page.take().expect("page presence checked above");
    let request = if next { page.next() } else { page.previous() };

    match request {
        Ok(children_request) => match children_request.fetch(config).await {
            Ok(response) => {
                let page = response.into_page();
                set_loaded_page(app, concept, page);
            }
            Err(error) => {
                app.retry_target = Some((concept, target_number));
                app.status = format!(
                    "Could not load page {target_number}: {error}. Press r to retry or Enter in Source/Code."
                );
            }
        },
        Err(error) => {
            app.retry_target = Some((concept, current_number));
            app.status = format!("Could not change page: {error}. Press r to reload.");
        }
    }

    Ok(())
}

fn set_loaded_page(app: &mut App, concept: SourceConcept, page: SourceChildrenPage) {
    let count = page.content().list().len();
    let number = page.number();
    let total = page.count();
    let label = format!("{}/{}", concept.source(), concept.code());
    app.status = if count == 0 {
        format!("No source-asserted children found for {label}.")
    } else {
        format!("Loaded {count} source-asserted children for {label} (page {number} of {total}).")
    };
    app.active_concept = Some(concept);
    app.retry_target = None;
    app.page = Some(page);
    app.select_first();
    app.focus = Focus::Results;
}

fn render(frame: &mut Frame<'_>, app: &mut App) {
    let [input_area, table_area, detail_area, status_area, help_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(6),
        Constraint::Length(3),
        Constraint::Length(2),
    ])
    .areas(frame.area());

    let [source_area, code_area] =
        Layout::horizontal([Constraint::Percentage(35), Constraint::Percentage(65)])
            .areas(input_area);

    render_input_field(
        frame,
        &app.source_input,
        " Source (e.g. SNOMEDCT_US) ",
        app.focus == Focus::Source,
        source_area,
    );
    render_input_field(
        frame,
        &app.code_input,
        " Code (e.g. 9468002) — Enter to fetch ",
        app.focus == Focus::Code,
        code_area,
    );
    render_table(frame, app, table_area);
    render_detail(frame, app, detail_area);
    render_status(frame, app, status_area);

    frame.render_widget(
        Paragraph::new(match app.focus {
            Focus::Source | Focus::Code => {
                "Enter fetch • Backspace edit • Tab/Shift-Tab switch field • Esc/Ctrl-C quit"
            }
            Focus::Results => {
                "↑/↓ or j/k select • Home/End jump • n/→ next page • p/← previous page\nr retry/reload • Tab or / edit Source/Code • q/Esc/Ctrl-C quit"
            }
        })
        .style(Style::default().fg(Color::DarkGray)),
        help_area,
    );
}

fn render_input_field(frame: &mut Frame<'_>, value: &str, title: &str, focused: bool, area: Rect) {
    let input_width = area.width.saturating_sub(2) as usize;
    let visible_chars = value.chars().count();
    let skip = visible_chars.saturating_sub(input_width.saturating_sub(1));
    let visible_input: String = value.chars().skip(skip).collect();

    frame.render_widget(
        Paragraph::new(visible_input.as_str())
            .block(Block::bordered().title(title))
            .style(if focused {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            }),
        area,
    );

    if focused && area.width > 2 && area.height > 2 {
        let cursor_offset = u16::try_from(visible_input.chars().count()).unwrap_or(u16::MAX);
        frame.set_cursor_position((area.x.saturating_add(1 + cursor_offset), area.y + 1));
    }
}

fn render_table(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let title = app.page.as_ref().map_or_else(
        || " Source-Asserted Children ".to_owned(),
        |page| {
            let label = app.active_concept.as_ref().map_or_else(
                || {
                    let concept = page.client().value().value();
                    format!("{}/{}", concept.source(), concept.code())
                },
                |concept| format!("{}/{}", concept.source(), concept.code()),
            );
            format!(
                " {label} — page {} of {} ({} items) — prev: {} / next: {} ",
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
        "UI",
        "Name",
        "Root source",
        "Atoms",
        "CV",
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
        .map(|(index, cluster)| {
            let row_number = start_index.saturating_add(index as u64 + 1);
            let name = cluster
                .name()
                .as_str()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            Row::new([
                Cell::from(row_number.to_string()),
                Cell::from(cluster.ui().as_str().to_owned()),
                Cell::from(name),
                Cell::from(cluster.root_source().as_str().to_owned()),
                Cell::from(cluster.atom_count().to_string()),
                Cell::from(cluster.cv_member_count().to_string()),
                Cell::from(if cluster.obsolete() { "yes" } else { "no" }),
                Cell::from(if cluster.suppressible() { "yes" } else { "no" }),
            ])
        });

    let table = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Length(18),
            Constraint::Fill(1),
            Constraint::Length(14),
            Constraint::Length(6),
            Constraint::Length(5),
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
        || Text::from("Select a source-asserted child row to view its full details."),
        |cluster| {
            let relations = cluster
                .relations()
                .map_or("none", |relation| relation.value().as_str());
            Text::from(vec![
                Line::from(format!(
                    "UI: {}   Source: {}   Atoms: {}   CV members: {}   Obsolete: {}   Suppressible: {}",
                    cluster.ui(),
                    cluster.root_source(),
                    cluster.atom_count(),
                    cluster.cv_member_count(),
                    cluster.obsolete(),
                    cluster.suppressible()
                )),
                Line::from(format!("Name: {}", cluster.name())),
                Line::from(format!("Relations: {relations}")),
            ])
        },
    );

    frame.render_widget(
        Paragraph::new(text)
            .block(Block::bordered().title(" Selected Source Concept "))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn render_status(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let active_label = app
        .active_concept
        .as_ref()
        .map_or_else(String::new, |concept| {
            format!(" [{}/{}]", concept.source(), concept.code())
        });

    frame.render_widget(
        Paragraph::new(app.status.as_str())
            .block(Block::bordered().title(format!(" Status{active_label} ")))
            .wrap(Wrap { trim: true }),
        area,
    );
}
