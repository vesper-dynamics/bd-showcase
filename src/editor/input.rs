//! Route pane gestures and editing commands without interpreting pasted shortcuts.
use super::*;
impl Workspace {
    fn pointer(&mut self, m: &bd_terminal::Mouse) -> bool {
        let pos = Position::new(m.x, m.y);
        let event = match m.gesture {
            Gesture::Down(0) => PointEvent::Down,
            Gesture::Drag(0) => PointEvent::Drag,
            Gesture::Up(0) => PointEvent::Up,
            Gesture::Scroll(_) => PointEvent::Hover,
            _ => return false,
        };
        if self.work.is_empty()
            || !self.work.contains(pos) && matches!(event, PointEvent::Down | PointEvent::Hover)
        {
            return false;
        }
        if let Some(id) = self.router.pointer(event, pos) {
            if id == 2 {
                if matches!(event, PointEvent::Drag) {
                    self.split
                        .drag(m.x.saturating_sub(self.work.x), self.work.width);
                    for p in &mut self.panes {
                        p.view.skip = 0;
                    }
                }
            } else if let Gesture::Scroll(n) = m.gesture {
                let p = &mut self.panes[id];
                p.view
                    .scroll(isize::from(n) * 3, self.doc.snapshot().lines());
                p.reveal = false;
            } else if matches!(event, PointEvent::Down | PointEvent::Drag) {
                self.active = id;
                let p = &mut self.panes[id];
                if let Some(n) = p.view.hit(pos) {
                    p.go(n, m.modifiers.shift || matches!(event, PointEvent::Drag));
                }
            }
        }
        true
    }
    pub(crate) fn handle(&mut self, k: &Key) -> bool {
        if self.review {
            self.decide(k);
            return true;
        }
        if self.finding {
            self.filter(k);
            return true;
        }
        self.status = "";
        let s = self.doc.snapshot();
        if !matches!(k, Key::Focus(_)) {
            self.search = None;
        }
        match k {
            Key::Esc => self.editing = false,
            Key::Enter if !self.editing => self.editing = true,
            Key::Ctrl(6) => {
                self.finding = true;
                self.query.select_all();
            }
            Key::Ctrl(14) => self.start_find(),
            Key::Ctrl(16) => self.propose(),
            Key::Ctrl(21) => self.history(false),
            Key::Ctrl(25) => self.history(true),
            Key::Ctrl(23) => {
                let p = &mut self.panes[self.active];
                p.view.wrap = !p.view.wrap;
                p.view.skip = 0;
                p.reveal = true;
            }
            Key::Ctrl(1) => {
                let p = &mut self.panes[self.active];
                p.go(0, false);
                p.go(s.bytes(), true);
            }
            Key::Tab => {
                self.active = 1 - self.active;
            }
            Key::Ctrl(20) if self.editing => self.insert("\t", None),
            Key::Char(ch) if self.editing => self.insert(&ch.to_string(), None),
            Key::Enter => self.insert("\n", None),
            Key::Paste(text) if self.editing => self.insert(&text.replace("\r\n", "\n"), None),
            Key::Backspace | Key::Delete if self.editing => {
                self.insert("", Some(matches!(k, Key::Backspace)))
            }
            Key::Mouse(m) => return self.pointer(m),
            Key::Modified(key, mods) if mods.ctrl && matches!(**key, Key::Home | Key::End) => self
                .panes[self.active]
                .go(if **key == Key::Home { 0 } else { s.bytes() }, mods.shift),
            Key::Modified(key, mods) if mods.shift => {
                self.panes[self.active].movement(&s, key, true)
            }
            Key::Left | Key::Right if !self.editing => return false,
            Key::Left
            | Key::Right
            | Key::Up
            | Key::Down
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown => self.panes[self.active].movement(&s, k, false),
            _ => return self.editing,
        }
        true
    }
}
