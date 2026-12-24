//! Public CLI, explicit theme loading and terminal lifecycle for the gallery.
mod app;
mod bench;
mod dashboard;
mod editor;
mod laboratory;
mod spinners;
mod view;
use app::{App, Effect, PAGES};
use bd_cli::{Action, Operation, OptionSpec, Policy, Program, Range, Request};
use bd_terminal::{
    Capabilities, Event, Key, Screen, Terminal,
    signals::{Signal, Signals},
};
use bd_theme::{Depth, Design};
use std::{
    io::{self, Read},
    process::ExitCode,
    time::Instant,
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

fn run(app: App, path: Option<&str>) -> io::Result<u8> {
    let signals = Signals::install()?;
    let opts = bd_terminal::Options {
        mouse: true,
        focus: true,
        kitty: false,
    };
    let mut screen = Screen::with_options(opts)?;
    let mut session = bd_ui::application::Session::new(app, bd_ui::surface::Surface::default());
    let start = Instant::now();
    let mut tick = start;
    loop {
        let (w, h) = screen.size();
        let size = if w.saturating_mul(h) > bd_ui::surface::CELLS {
            (w.min(360), h.min(120))
        } else {
            (w, h)
        };
        if let Some(frame) = session.frame(size).map_err(io::Error::other)? {
            screen.present_rows(frame.rows)?;
        }
        let app = session.state();
        let event = match signals.poll()? {
            Some(Signal::SIGTSTP) => Event::Input(Key::Ctrl(26)),
            Some(sig) => return Ok(128 + sig as u8),
            None => screen.next(
                if app.page == 7 && app.editor.as_ref().is_some_and(|e| e.searching()) {
                    0
                } else {
                    40
                },
            )?,
        };
        let animate = tick.elapsed().as_millis() >= 400;
        if animate {
            tick = Instant::now();
        }
        let Some(effect) = session.send((
            event,
            screen.size(),
            start.elapsed().as_millis() as u64,
            animate,
        )) else {
            continue;
        };
        match effect {
            Effect::Quit => return Ok(0),
            Effect::Suspend => {
                session.change().cancel_drag();
                drop(screen);
                signals.suspend()?;
                screen = Screen::with_options(opts)?;
            }
            Effect::Reload => {
                let app = session.change();
                match path.map(load) {
                    Some(Ok(d)) => app.apply_design(d),
                    Some(Err(_)) => app.message = "Reload failed · previous design retained",
                    None => app.message = "Specify --design FILE to reload",
                }
            }
            Effect::Draw => {
                session.change();
            }
            Effect::Idle => {}
        }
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
        app.depth = match caps.colors {
            0 => Depth::Mono,
            16 => Depth::Ansi16,
            256 => Depth::Indexed,
            _ => Depth::TrueColor,
        };
        return Ok((run(app, path)?, String::new()));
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
