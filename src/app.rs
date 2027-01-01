//! Gallery state. Retain no raw event log, clipboard contents or machine samples.
use bd_terminal::{Event, Gesture, Key};
use bd_ui::{
    Border, Depth, Design, Direction, Field, Kind, Position, Rect, Split, Theme, Viewport,
};

pub(super) const PAGES: &[&str] = &[
    "Overview", "Layout", "Forms", "Table", "Themes", "Events", "Monitor", "Editor", "Controls",
    "Spinners",
];
pub(super) const THEMES: &[&str] = &{
    let mut names = ["paper"; Theme::ALL.len() + 1];
    let mut i = 0;
    while i < Theme::ALL.len() {
        names[i] = Theme::NAMES[i];
        i += 1;
    }
    names
};
const BORDERS: [Border; 6] = [
    Border::Rounded,
    Border::Square,
    Border::Heavy,
    Border::Double,
    Border::Ascii,
    Border::None,
];

pub(super) enum Effect {
    Draw,
    Idle,
    Quit,
    Suspend,
    Reload,
}

pub(super) struct App {
    pub page: usize,
    pub theme: usize,
    pub custom: Option<Design>,
    border: Option<usize>,
    pub depth: Depth,
    pub colors: u32,
    pub multiplexed: bool,
    pub split: Split,
    pub viewport: Viewport,
    pub text: Field,
    pub editing: bool,
    pub enabled: bool,
    pub paused: bool,
    pub sample: usize,
    pub modal: Option<bool>,
    pub message: &'static str,
    pub event: &'static str,
    pub tabs: Vec<Rect>,
    pub work: Rect,
    dragging: bool,
    pub monitor: crate::dashboard::Monitor,
    pub editor: Option<crate::editor::Workspace>,
    pub spinners: crate::spinners::Clock,
    pub spinners_paused: bool,
    unfocused: bool,
    pub lab: crate::laboratory::Lab,
}

impl App {
    pub fn new() -> Self {
        let initial = bd_ui::resolve_user_theme(None, bd_ui::no_color());
        let theme = Theme::ALL
            .iter()
            .position(|&candidate| candidate == initial)
            .unwrap_or(0);
        Self {
            page: 0,
            theme,
            custom: None,
            border: None,
            depth: Depth::TrueColor,
            colors: 1 << 24,
            multiplexed: false,
            split: Split {
                direction: Direction::Horizontal,
                percent: 55,
                minimum: 12,
            },
            viewport: Viewport::default(),
            text: Field::new(Kind::Text, 128),
            editing: false,
            enabled: true,
            paused: false,
            sample: 0,
            modal: None,
            message: "",
            event: "Awaiting input",
            tabs: vec![],
            work: Rect::default(),
            dragging: false,
            monitor: crate::dashboard::Monitor::new(),
            editor: None,
            spinners: Default::default(),
            spinners_paused: false,
            unfocused: false,
            lab: Default::default(),
        }
    }

    /// A successful reload replaces all file settings, including border choice.
    pub fn apply_design(&mut self, design: Design) {
        self.custom = Some(design);
        self.border = None;
        self.message = "Design reloaded";
    }

    pub fn design(&self) -> Design {
        let mut d = self
            .custom
            .clone()
            .unwrap_or_else(|| match THEMES[self.theme] {
                "paper" => Design::paper(),
                s => Design::from(s.parse::<Theme>().unwrap_or_default()),
            });
        if let Some(i) = self.border {
            d.border = BORDERS[i];
        }
        d.resolve(self.depth)
    }

    pub fn timed(&mut self, now: u64) -> bool {
        let motion = !self.custom.as_ref().is_some_and(|d| d.reduced_motion);
        let visible = motion && !self.unfocused && self.modal.is_none() && !self.work.is_empty();
        let gallery = self
            .spinners
            .tick(now, visible && self.page == 9 && !self.spinners_paused);
        let controls = self
            .lab
            .tick(now, visible && self.page == 8 && self.work.height > 7);
        if self.modal.is_some() {
            return false;
        }
        match self.page {
            6 if motion => self.monitor.tick(now),
            7 => self.editor.as_mut().is_some_and(|e| e.advance()),
            _ => gallery || controls,
        }
    }
    pub fn cancel_drag(&mut self) {
        self.dragging = false;
        self.monitor.cancel();
        if let Some(e) = &mut self.editor {
            e.cancel_drag()
        }
    }
    pub fn advance(&mut self) -> bool {
        if self.page != 0
            || self.paused
            || self.modal.is_some()
            || self.custom.as_ref().is_some_and(|d| d.reduced_motion)
        {
            return false;
        }
        self.sample = (self.sample + 1) % 120;
        true
    }

    pub fn handle(&mut self, event: Event, size: (usize, usize)) -> Effect {
        use Effect::*;
        let key = match event {
            Event::Tick => return Idle,
            Event::Resize(..) => {
                self.event = "Resize";
                self.cancel_drag();
                self.tabs.clear();
                return Draw;
            }
            Event::Input(k) => k,
        };
        if let Key::Focus(focused) = &key {
            self.unfocused = !focused;
        }
        self.event = match &key {
            Key::Ctrl(3 | 4) => return Quit,
            Key::Ctrl(26) => return Suspend,
            Key::Paste(_) => "Paste · content hidden",
            Key::Mouse(_) => "Pointer",
            Key::Focus(true) => "Focus gained",
            Key::Focus(false) => "Focus lost",
            Key::Rejected => "Rejected input",
            _ => "Keyboard · content hidden",
        };
        // No hidden edits or confirmations while the actual content is unavailable.
        if size.0 < 42 || size.1 < 12 {
            return if key == Key::Char('q') { Quit } else { Idle };
        }
        self.message = "";
        if self.editing {
            match key {
                Key::Esc | Key::Enter => self.editing = false,
                Key::Backspace => self.text.delete(true),
                Key::Delete => self.text.delete(false),
                Key::Left => self.text.move_by(-1, false),
                Key::Right => self.text.move_by(1, false),
                Key::Ctrl(21) => {
                    self.text.select_all();
                    self.text.delete(false);
                }
                Key::Char(c) => {
                    if !self.text.insert(&c.to_string()) {
                        self.message = "Input rejected";
                    }
                }
                Key::Paste(s) if !self.text.insert(&s) => {
                    self.message = "Input rejected";
                }
                _ => {}
            }
            return Draw;
        }

        if self.modal.is_some() {
            if matches!(
                key,
                Key::Esc | Key::Enter | Key::Function(1) | Key::Char('?' | 'c')
            ) {
                self.modal = None;
            }
            return Draw;
        }
        if key == Key::Focus(false) {
            self.cancel_drag();
            return Draw;
        }
        let handled = match self.page {
            6 => self.monitor.handle(&key),
            7 => self
                .editor
                .get_or_insert_with(crate::editor::Workspace::new)
                .handle(&key),
            8 => self.lab.handle(&key),
            _ => false,
        };
        if handled {
            return Draw;
        }
        if key == Key::Char('q') {
            return Quit;
        }
        let page_size = usize::from(self.work.height.saturating_sub(1)).max(1);
        let scroll = |v: &mut Viewport, n| v.scroll(n, 1_000_000, page_size);
        match key {
            Key::Tab | Key::Right => self.page = (self.page + 1) % PAGES.len(),
            Key::Left => self.page = (self.page + PAGES.len() - 1) % PAGES.len(),
            Key::Char(c @ '1'..='9') => self.page = c as usize - '1' as usize,
            Key::Char('0') => self.page = 9,
            Key::Char('t') => {
                self.custom = None;
                self.theme = (self.theme + 1) % THEMES.len();
            }
            Key::Char('r') => return Reload,
            Key::Char('b') => self.border = Some((self.border.unwrap_or(0) + 1) % BORDERS.len()),
            Key::Char('c') => {
                self.cancel_drag();
                self.modal = Some(true)
            }
            Key::Function(1) | Key::Char('?') => {
                self.cancel_drag();
                self.modal = Some(false)
            }
            Key::Char(' ') if self.page == 2 => self.enabled = !self.enabled,
            Key::Char(' ') if self.page == 9 => self.spinners_paused = !self.spinners_paused,
            Key::Char(' ') => self.paused = !self.paused,
            Key::Enter if self.page == 2 => self.editing = true,
            Key::Char('+' | '=') => {
                self.split.percent = self.split.percent.saturating_add(5).min(100)
            }
            Key::Char('-') => self.split.percent = self.split.percent.saturating_sub(5),
            Key::Down => scroll(&mut self.viewport, 1),
            Key::Up => scroll(&mut self.viewport, -1),
            Key::PageDown => scroll(&mut self.viewport, page_size as isize),
            Key::PageUp => scroll(&mut self.viewport, -(page_size as isize)),
            Key::Home => self.viewport.offset = 0,
            Key::End => scroll(&mut self.viewport, isize::MAX),
            Key::Mouse(mouse) => {
                let pos = Position::new(mouse.x, mouse.y);
                match mouse.gesture {
                    Gesture::Down(0) => {
                        self.dragging =
                            self.page == 1 && self.split.areas(self.work)[1].contains(pos);
                        if let Some(index) = self.tabs.iter().position(|r| r.contains(pos)) {
                            self.page = index;
                        }
                    }
                    Gesture::Drag(0) if self.dragging && self.page == 1 => {
                        self.split
                            .drag(mouse.x.saturating_sub(self.work.x), self.work.width);
                    }
                    Gesture::Up(_) => self.dragging = false,
                    Gesture::Scroll(n) if self.page == 3 => {
                        scroll(&mut self.viewport, isize::from(n) * 3)
                    }
                    _ => {}
                }
            }
            Key::Esc => self.message = "q to quit",
            _ => {}
        }
        if size.0 < 40 {
            self.dragging = false;
        }
        Draw
    }
}

/// Combine input and sampled time in one application turn. Effects stay with the host.
impl bd_ui::application::Application for App {
    type Message = (Event, (usize, usize), u64, bool);
    type Effect = Effect;
    fn design(&self) -> Design {
        self.design()
    }
    fn paint(&mut self, c: &mut bd_ui::Canvas) {
        self.paint(c)
    }
    fn update(&mut self, (event, size, now, animate): Self::Message) -> (bool, Option<Effect>) {
        let mut dirty = self.timed(now);
        if animate {
            dirty |= self.advance();
        }
        match self.handle(event, size) {
            Effect::Draw => (true, None),
            Effect::Idle => (dirty, None),
            other => (dirty, Some(other)),
        }
    }
}
