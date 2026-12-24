//! Compose each page from public widgets. Layout keeps physical hit regions for the next event.
use crate::app::{App, PAGES, THEMES};
use bd_ui::{Canvas, Frame, Panel, Rect, Role::*};

const HINTS: [&str; 10] = [
    "Space pause or resume  ·  synthetic samples",
    "Drag divider or press - / +",
    "Enter edit or finish  ·  Space toggle",
    "↑ ↓  PgUp PgDn  Home End  ·  1,000,000 rows",
    "t cycle themes  ·  r reload design",
    "Try focus, mouse, paste or resize",
    "p commands · / filter · s sort · d reverse · Tab focus · Space pause",
    "Enter edit · Tab pane · Ctrl+F find · Ctrl+W wrap · Ctrl+P proposal",
    "Enter palette · +/- adjust · Space toggle · 0 reset · Tab spinners",
    "Space pause  ·  c show code",
];
const CODE: [&str; 10] = [
    "canvas.sparkline(area, &samples, Role::Series1);\ncanvas.bar(0, 4, width, used, total);",
    "let [a, handle, b] = split.areas(area);\nlet inner = canvas.frame(a, Frame::new(\"Library\"));",
    "let mut name = Field::new(Kind::Text, 128);\nname.insert(\"Example\");\nlet label = name.display(true);",
    "canvas.rows(area, view, 1_000_000, |c, i, rect| {\n    c.label(rect, &i.to_string(), Role::Body);\n});",
    "let design = Design::paper().resolve(depth);\nlet canvas = Canvas::styled(w, h, design);",
    "let mut term = Virtual::new(80, 24);\nterm.push(Event::Input(Key::Tab));\nlet event = term.next(80)?;",
    "history.push(Some(sample));\ncanvas.plot(area, &series, Some(100));",
    "let base = doc.snapshot();\nlet offer = base.propose(actor, edits)?;\ndoc.apply(offer)?;",
    "let menu = Palette::new(&commands, query)?;\nmenu.paint(canvas, area);",
    "use bd_ui::toolkit::Spinner;\ncanvas.spinner_with(row, Spinner::Arc, tick, \"Loading\");\ncanvas.scanner(track, tick, Role::Error);",
];

impl App {
    pub fn view(&mut self, size: (usize, usize)) -> Panel {
        let mut c = Canvas::try_sized(size.0, size.1, self.design(), bd_ui::surface::CELLS)
            .unwrap_or_else(|_| Canvas::styled(size.0, size.1, self.design()));
        self.paint(&mut c);
        c.finish()
    }
    pub fn paint(&mut self, c: &mut Canvas) {
        let (w, h) = c.size();
        self.tabs.clear();
        self.work = Rect::default();
        if w < 42 || h < 12 {
            c.text(0, 0, w, "bdshowcase · resize to 42×12 · q quit", Accent);
            self.cancel_drag();
            return;
        }

        let (width, height) = (w as u16, h as u16);
        let name = if self.custom.is_some() {
            "custom"
        } else {
            THEMES[self.theme]
        };
        c.property(
            Rect::new(1, 0, width - 2, 1),
            "Baby Dragon  /  bdshowcase",
            name,
        );
        let labels = if w + 1 < PAGES.iter().map(|name| name.len() + 3).sum::<usize>() {
            &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"][..]
        } else {
            PAGES
        };
        self.tabs = c.tabs(Rect::new(0, 2, width, 1), labels, self.page);
        self.work = c.frame(
            Rect::new(0, 3, width, height - 5),
            Frame {
                active: true,
                ..Frame::new(PAGES[self.page])
            },
        );
        if self.page == 6 {
            self.monitor.draw(c, self.work, &self.design());
        } else if self.page == 7 {
            self.editor
                .get_or_insert_with(crate::editor::Workspace::new)
                .draw(c, self.work);
        } else if self.page == 8 {
            self.lab.draw(c, self.work);
        } else if self.page == 9 {
            crate::spinners::draw(c, self.work, self.spinners.frame());
        } else if self.page == 1 {
            self.layout(c);
        } else {
            c.region(self.work, |inner| match self.page {
                0 => self.overview(inner),
                2 => self.form(inner),
                3 => self.table(inner),
                4 => self.palette(inner),
                _ => self.events(inner),
            });
        }
        let hint = if !self.message.is_empty() {
            self.message
        } else if self.editing {
            "Editing · Enter or Esc finish · Ctrl+U clear"
        } else if self.page == 9 && self.custom.as_ref().is_some_and(|d| d.reduced_motion) {
            "Reduced motion · static indicators"
        } else if self.page == 9 && self.spinners_paused {
            "Paused · Space resume"
        } else if self.page == 9 && self.custom.as_ref().is_some_and(|d| d.ascii) {
            "ASCII fallback · Space pause"
        } else {
            HINTS[self.page]
        };
        c.text(1, h - 2, w - 2, hint, Info);
        let shortcuts = if self.page == 7
            && self
                .editor
                .as_ref()
                .is_some_and(|e| e.editing || e.finding || e.review)
        {
            "Esc leave · Ctrl+U undo · Ctrl+Y redo · Shift+arrows select · Ctrl+N next"
        } else if self.page == 6 && (self.monitor.filter || self.monitor.commands_open())
            || self.page == 8 && self.lab.open
        {
            "Enter confirm · Esc cancel"
        } else if self.editing {
            "Paste is literal while editing"
        } else if w < 64 {
            "← → page   t   b   c   ? help   q quit"
        } else {
            "← → pages   t theme   b borders   c code   ? help   q quit"
        };
        c.text(1, h - 1, w - 2, shortcuts, Muted);
        if self.page == 6
            && let Err(message) = self.monitor.compose(c, self.design())
        {
            c.text(0, 0, w, message, Muted);
        }
        if let Some(code) = self.modal {
            let (title, body) = if code {
                ("Rust · example", CODE[self.page])
            } else {
                (
                    "Gallery controls",
                    concat!(
                        "1–9, 0, arrows or click a tab to switch pages.\n",
                        "t changes the theme. b changes borders.\n",
                        "c opens example code. r reloads --design.\n",
                        "Ctrl+Z suspends. q exits."
                    ),
                )
            };
            c.dialog(title, body, "Esc close");
        }
    }

    fn overview(&self, c: &mut Canvas) {
        let (w, h) = c.size();
        let paused = self.paused || self.custom.as_ref().is_some_and(|d| d.reduced_motion);
        c.property(
            Rect::new(0, 0, w as u16, 1),
            "Render queue",
            if paused { "PAUSED" } else { "LIVE DEMO" },
        );
        let wave = |n: usize| ((n % 24).abs_diff(12) * 5 + (n % 5) * 6 + 9) as u64;
        let points: Vec<_> = (0..w).map(|i| wave(i + self.sample)).collect();
        let chart = h.saturating_sub(9).clamp(1, 6);
        c.sparkline(Rect::new(0, 1, w as u16, chart as u16), &points, Series1);
        for (index, title) in ["Layout", "Paint", "Encode"].iter().enumerate() {
            let y = chart + 2 + index * 2;
            let value = wave(self.sample + index * 4);
            c.text(0, y, 8, title, Body);
            c.bar(9, y, w.saturating_sub(16), value, 100);
            c.text(w.saturating_sub(5), y, 5, &format!("{value:>3}%"), Series2);
        }
        c.text(
            0,
            chart + 9,
            w,
            "Explore ten pages. Press c for the Rust behind each one.",
            Muted,
        );
    }

    fn layout(&self, c: &mut Canvas) {
        let [left, handle, right] = self.split.areas(self.work);
        let a = c.frame(left, Frame::new("Library"));
        let b = c.frame(
            right,
            Frame {
                active: true,
                ..Frame::new("Preview")
            },
        );
        c.label(bd_ui::center(handle, 1, 1), "↔", Accent);
        c.region(a, |pane| {
            for (i, s) in ["Design", "Controls", "Documents", "Tables"]
                .iter()
                .enumerate()
            {
                pane.text(0, i, pane.size().0, s, if i == 2 { Focus } else { Body });
            }
        });
        let document = concat!(
            "# Documents\nTwo panels share this view.\n\n",
            "- Drag to resize\n- Press b for borders\n- Press c for code",
        );
        c.document(b, document, 0);
    }

    fn form(&self, c: &mut Canvas) {
        let (w, _) = c.size();
        c.text(0, 0, w, "Project name", Accent);
        c.field(
            Rect::new(0, 1, w as u16, 1),
            &self.text,
            self.editing,
            "Press Enter to type",
        );
        c.toggle(
            Rect::new(0, 3, w as u16, 1),
            "Show preview",
            self.enabled,
            !self.editing,
        );
        if self.enabled {
            c.text(0, 5, w, "Preview · held in memory only", Muted);
            c.text(0, 6, w, &self.text.display(false), Success);
        }
    }

    fn table(&mut self, c: &mut Canvas) {
        let area = c.area();
        let h = area.height.saturating_sub(1);
        self.viewport.scroll(0, 1_000_000, h.into());
        c.label(area, "     ID   STAGE          LOAD", Accent);
        let width = area.width.saturating_sub(2);
        c.rows(
            Rect::new(0, 1, width, h),
            self.viewport,
            1_000_000,
            |line, i, r| {
                let step = ["Prepare", "Draw", "Encode"][i % 3];
                let load = (i * 37 % 101) as u64;
                line.label(
                    r,
                    &format!("{:7}   {step:12} {load:>3}% ", i + 1),
                    if i % 2 == 0 { Body } else { Info },
                );
                line.bar(28, r.y.into(), width.saturating_sub(28).into(), load, 100);
            },
        );
        c.scroll_track(
            Rect::new(area.width.saturating_sub(1), 1, 1, h),
            self.viewport,
            1_000_000,
        );
    }

    fn palette(&self, c: &mut Canvas) {
        let (w, _) = c.size();
        c.text(
            0,
            0,
            w,
            "Semantic roles · foreground and background",
            Accent,
        );
        let columns = (w / 18).clamp(1, 4);
        let cell = w / columns;
        for (i, role) in [
            Body, Muted, Accent, Focus, Hover, Pressed, Disabled, Match, Success, Alert, Error,
            Info, Series1, Series2, Series3, Grid, Panel, Raised, Border, Active, FocusMatch,
            Changed, Code,
        ]
        .into_iter()
        .enumerate()
        {
            c.text(
                i % columns * cell,
                2 + i / columns,
                cell,
                &format!(" {role:?} "),
                role,
            );
        }
    }

    fn events(&self, c: &mut Canvas) {
        let area = c.area();
        for (y, (label, value)) in [
            ("Last event", self.event.to_owned()),
            ("Color depth", format!("{:?}", self.depth)),
            ("Colors", self.colors.to_string()),
            ("Multiplexer", self.multiplexed.to_string()),
            ("Viewport", format!("{} × {}", area.width, area.height)),
        ]
        .into_iter()
        .enumerate()
        {
            c.property(Rect::new(0, y as u16, area.width, 1), label, &value);
        }
        c.text(
            0,
            6,
            area.width.into(),
            "No raw input history is kept.",
            Muted,
        );
    }
}
