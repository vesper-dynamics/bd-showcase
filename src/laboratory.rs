//! Typed commands shared by keyboard activation and a filtered menu.
use bd_terminal::Key;
use bd_ui::{
    prelude::*,
    toolkit::{Command, Palette},
};

#[derive(Clone, Copy)]
enum Action {
    Increase,
    Decrease,
    Toggle,
    Reset,
}
const COMMANDS: [Command<'static, Action>; 4] = [
    Command {
        action: Action::Increase,
        name: "Increase",
        shortcut: "+",
        enabled: true,
    },
    Command {
        action: Action::Decrease,
        name: "Decrease",
        shortcut: "-",
        enabled: true,
    },
    Command {
        action: Action::Toggle,
        name: "Toggle detail",
        shortcut: "Space",
        enabled: true,
    },
    Command {
        action: Action::Reset,
        name: "Reset",
        shortcut: "0",
        enabled: true,
    },
];
pub struct Lab {
    amount: u64,
    clock: crate::spinners::Clock,
    detail: bool,
    find: Field,
    pub open: bool,
    index: usize,
    rejected: bool,
}
impl Default for Lab {
    fn default() -> Self {
        Self {
            amount: 60,
            clock: Default::default(),
            detail: true,
            find: Field::new(Kind::Text, 64),
            open: false,
            index: 0,
            rejected: false,
        }
    }
}
impl Lab {
    fn palette(&self) -> Option<Palette<'static, Action>> {
        if self.rejected {
            return None;
        }
        let mut menu = Palette::new(&COMMANDS, self.find.value()).ok()?;
        for _ in 0..self.index {
            menu.cycle(false);
        }
        Some(menu)
    }
    fn apply(&mut self, action: Action) {
        match action {
            Action::Increase => self.amount = (self.amount + 5).min(100),
            Action::Decrease => self.amount = self.amount.saturating_sub(5),
            Action::Toggle => self.detail = !self.detail,
            Action::Reset => *self = Self::default(),
        }
    }
    pub fn handle(&mut self, key: &Key) -> bool {
        if self.open {
            match key {
                Key::Esc => self.open = false,
                Key::Enter => {
                    if let Some(a) = self.palette().and_then(|p| p.selected().copied()) {
                        self.apply(a);
                        self.open = false
                    }
                }
                Key::Char(c) => {
                    self.rejected = !self.find.insert(&c.to_string());
                    self.index = 0;
                }
                Key::Paste(s) => {
                    self.rejected = !self.find.insert(s);
                    self.index = 0;
                }
                Key::Rejected => self.rejected = true,
                Key::Backspace => {
                    self.rejected = false;
                    self.find.delete(true);
                    self.index = 0;
                }
                Key::Down | Key::Tab | Key::Up => {
                    let n = COMMANDS
                        .iter()
                        .filter(|c| {
                            bd_ui::Query::parse(self.find.value())
                                .is_ok_and(|q| q.find(c.name).is_some())
                        })
                        .count()
                        .max(1);
                    self.index = (self.index + if *key == Key::Up { n - 1 } else { 1 }) % n;
                }
                _ => {}
            }
            return true;
        }
        if *key == Key::Enter {
            self.open = true;
            return true;
        }
        if let Key::Char(ch) = key {
            let s = ch.to_string();
            let name = if *ch == ' ' { "Space" } else { &s };
            if let Some(c) = COMMANDS.iter().find(|c| c.enabled && c.shortcut == name) {
                self.apply(c.action);
                return true;
            }
        }
        false
    }
    pub fn tick(&mut self, now: u64, visible: bool) -> bool {
        self.clock.tick(now, visible && self.detail && !self.open)
    }

    pub fn draw(&self, c: &mut Canvas, a: Rect) {
        let a = if a.width >= 70 && a.height >= 10 {
            let panes = grid(a, 2, 1, 2);
            self.documents(c, panes[1]);
            panes[0]
        } else {
            a
        };
        let row = |y: u16| Rect::new(a.x, a.y + y, a.width, u16::from(y < a.height));
        c.button(
            row(0),
            "Enter · Commands",
            State {
                focused: !self.open,
                ..Default::default()
            },
        );
        c.property(row(2), "Intensity", &format!("{}%", self.amount));
        c.slider(row(3), self.amount, 100, State::default());
        c.radio(row(5), "Show detail", self.detail, State::default());
        if self.detail {
            c.spinner(row(7), self.clock.frame(), "Synthetic activity")
        }
        if self.open {
            let inner = c.popup(row(0), 40, 8, "Commands");
            c.field(inner, &self.find, true, "Filter");
            let list = Rect::new(
                inner.x,
                inner.y + 1,
                inner.width,
                inner.height.saturating_sub(1),
            );
            match self.palette() {
                Some(p) if p.selected().is_some() => p.paint(c, list),
                Some(_) => c.label(list, "No matches", Role::Muted),
                None => c.label(list, "Invalid query", Role::Error),
            }
        }
    }
}

impl Lab {
    pub fn documents(&self, c: &mut Canvas, a: Rect) {
        use bd_ui::views::{Diff, Log};
        let row =
            |y: u16, h: u16| Rect::new(a.x, a.y + y, a.width, h.min(a.height.saturating_sub(y)));
        c.breadcrumbs(row(0, 1), &["Project", "src", "view.rs"]);
        c.dropdown(row(2, 1), "Unified diff", State::default());
        c.diff(row(4, 4), Viewport::default(), 4, |n| match n {
            0 => Diff::Header("line 24"),
            1 => Diff::Removed("let limit = 40;"),
            2 => Diff::Added("let limit = 60;"),
            _ => Diff::Context("draw(limit);"),
        });
        if a.height > 10 {
            let mut log = Log::new(3, 64);
            log.push("Synthetic check", Role::Muted);
            log.push("No files changed", Role::Success);
            log.paint(c, row(9, 2))
        }
    }
}
