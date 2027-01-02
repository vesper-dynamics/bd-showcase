//! Public CLI, explicit theme loading and terminal lifecycle for the gallery.
mod app;
mod bench;
mod dashboard;
mod editor;
mod laboratory;
mod spinners;
mod view;
use app::{App, PAGES};
use bd_cli::{Action, Operation, OptionSpec, Policy, Program, Range, Request};
use bd_terminal::{
    Capabilities, Event, Options,
    runner::{self, Flow, Interactive},
};
use bd_theme::{Depth, Design};
use bd_ui::surface::{self, Surface};
use std::{
    io::{self, Read},
    process::ExitCode,
    time::{Duration, Instant},
};

const COMMON: OptionSpec = OptionSpec {
    name: "page",
    help: "Initial gallery page",
    choices: PAGES,
    default: Some("Overview"),
};
const THEME: OptionSpec = OptionSpec {
    name: "theme",
    help: "Built-in appearance",
    choices: app::THEMES,
    default: Some("vesper"),
};
const FILE: OptionSpec = OptionSpec {
    name: "design",
    help: "Read a custom JSON or TOML palette (overrides --theme)",
    choices: &[],
    default: None,
};
const CLI: Program = Program {
    name: "bdshowcase",
    version: env!("CARGO_PKG_VERSION"),
    about: "Explore Baby Dragon components with synthetic data",
    operations: &[
        Operation {
            name: "run",
            about: "Open the interactive gallery",
            effect: "read",
            options: &[COMMON, THEME, FILE],
        },
        Operation {
            name: "preview",
            about: "Render a headless snapshot",
            effect: "read",
            options: &[
                COMMON,
                THEME,
                FILE,
                OptionSpec {
                    name: "width",
                    help: "Columns",
                    choices: &[],
                    default: Some("96"),
                },
                OptionSpec {
                    name: "height",
                    help: "Rows",
                    choices: &[],
                    default: Some("26"),
                },
            ],
        },
        Operation {
            name: "bench",
            about: "Measure headless layout and encoding across pages",
            effect: "compute",
            options: &[],
        },
    ],
};

const POLICIES: &[Policy] = &[
    Policy {
        operation: "run",
        interactive: true,
        switches: &[],
        ranges: &[],
    },
    Policy {
        operation: "preview",
        interactive: false,
        switches: &[],
        ranges: &[
            Range {
                name: "width",
                min: 1,
                max: 4096,
            },
            Range {
                name: "height",
                min: 1,
                max: 4096,
            },
        ],
    },
];

fn load(path: &str) -> io::Result<Design> {
    // Opening a named pipe on the event thread could stall restoration.
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::File::options()
        .read(true)
        .custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    let mut text = String::new();
    file.take(65537).read_to_string(&mut text)?;
    Design::parse(&text).map_err(io::Error::other)
}

/// Gallery state with its clock, cells and reloadable design file.
struct Gallery<'a> {
    app: App,
    path: Option<&'a str>,
    surface: Surface,
    start: Instant,
    sampled: Instant,
}

impl Interactive for Gallery<'_> {
    fn render(&mut self, size: (usize, usize)) -> io::Result<&[String]> {
        let app = &mut self.app;
        let frame = self
            .surface
            .draw(surface::fit(size), app.design(), |c| app.paint(c))?;
        Ok(frame.rows)
    }

    fn handle(&mut self, event: Event, size: (usize, usize)) -> io::Result<Flow> {
        Ok(match self.app.handle(event, size) {
            app::Effect::Draw => Flow::Redraw,
            app::Effect::Idle => Flow::Idle,
            app::Effect::Quit => Flow::Exit,
            app::Effect::Suspend => Flow::Suspend,
            app::Effect::Reload => {
                match self.path.map(load) {
                    Some(Ok(design)) => self.app.apply_design(design),
                    Some(Err(_)) => {
                        self.app.message = "Reload failed · previous design retained";
                    }
                    None => self.app.message = "Specify --design FILE to reload",
                }
                Flow::Redraw
            }
        })
    }

    fn update(&mut self) -> io::Result<Flow> {
        let mut changed = self.app.timed(self.start.elapsed().as_millis() as u64);
        if self.sampled.elapsed() >= Duration::from_millis(400) {
            self.sampled = Instant::now();
            changed |= self.app.advance();
        }
        Ok(if changed { Flow::Redraw } else { Flow::Idle })
    }

    fn wait(&self) -> Duration {
        let searching = self.app.editor.as_ref().is_some_and(|e| e.searching());
        Duration::from_millis(if self.app.page == 7 && searching {
            0
        } else {
            40
        })
    }
}

fn execute(req: Request) -> io::Result<(u8, String)> {
    let mut app = App::new();
    let json = req.format == bd_cli::Format::Json;
    if req.operation == "bench" {
        return Ok((0, bench::report(&mut app, json)?));
    }
    app.page = PAGES
        .iter()
        .position(|&p| p == req.values["page"])
        .unwrap_or(0);
    app.theme = app::THEMES
        .iter()
        .position(|&p| p == req.values["theme"])
        .unwrap_or(0);
    let path = req.values.get("design").map(String::as_str);
    app.custom = path.map(load).transpose()?;
    if req.operation == "run" {
        let caps = Capabilities::detect();
        app.colors = caps.colors;
        app.multiplexed = caps.multiplexed;
        app.depth = Depth::from_colors(caps.colors);
        let now = Instant::now();
        let mut gallery = Gallery {
            app,
            path,
            surface: Surface::default(),
            start: now,
            sampled: now,
        };
        let options = Options {
            mouse: true,
            focus: true,
            kitty: false,
        };
        let exit = runner::run(&mut gallery, options)?;
        return Ok((exit.code(), String::new()));
    }
    let size = req
        .dimensions("width", "height", bd_ui::surface::CELLS)
        .map_err(|e| io::Error::other(e.0))?;
    let panel = app.view(size);
    let lines = panel.plain_rows();
    let result = if json {
        serde_json::json!({"page":PAGES[app.page],"rows":lines}).to_string()
    } else {
        lines.join("\n")
    };
    Ok((0, format!("{result}\n")))
}

fn main() -> ExitCode {
    let mut args: Vec<_> = std::env::args_os().collect();
    if args.len() == 1 {
        args.push("run".into());
    }
    let result = match CLI.with_policies(POLICIES).parse(args) {
        Err(e) => {
            eprintln!("{}", e.0);
            return 2.into();
        }
        Ok(Action::Display(text)) => Ok((0, text)),
        Ok(Action::Run(req)) => execute(req),
    };
    match result.and_then(|(code, text)| bd_cli::output(io::stdout().lock(), &text).map(|()| code))
    {
        Ok(code) => code.into(),
        Err(e) => {
            eprintln!("bdshowcase: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
