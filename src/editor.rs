//! Two views over one shared document. Only explicit review accepts synthetic proposals.
use bd_editor::{
    buffer::{Actor, Bias},
    document::{Delta, Document, Proposal, Selection, Snapshot},
};
use bd_terminal::{Gesture, Key};
use bd_ui::{
    Find, Progress,
    document::{Lines, Marks, Span, TextView},
    prelude::*,
};
mod view;

struct Source(Snapshot);
impl Lines for Source {
    fn lines(&self) -> usize {
        self.0.lines()
    }
    fn line(&self, i: usize) -> Option<(usize, &str)> {
        Some((self.0.offset(i)?, self.0.line(i)?))
    }
}
#[derive(Default)]
struct Pane {
    selection: Selection,
    view: TextView,
    area: Rect,
    reveal: bool,
    goal: Option<usize>,
}
impl Pane {
    fn go(&mut self, n: usize, extend: bool) {
        self.selection.move_to(n, extend);
        self.reveal = true;
        self.goal = None;
    }
    fn movement(&mut self, s: &Snapshot, key: &Key, extend: bool) {
        let head = self.selection.head;
        let Some((row, _)) = s.position(head) else {
            return;
        };
        let offset = s.offset(row).unwrap_or(0);
        let page = usize::from(self.area.height).max(1);
        let target = match key {
            Key::Home => offset,
            Key::End => offset + s.line(row).unwrap_or_default().len(),
            Key::Left => s.step(head, true),
            Key::Right => s.step(head, false),
            Key::Up | Key::Down | Key::PageUp | Key::PageDown => {
                let n = if matches!(key, Key::PageUp | Key::PageDown) {
                    page
                } else {
                    1
                };
                let dest = if matches!(key, Key::Up | Key::PageUp) {
                    row.saturating_sub(n)
                } else {
                    (row + n).min(s.lines() - 1)
                };
                let goal = *self
                    .goal
                    .get_or_insert_with(|| s.column(head, self.view.tab).unwrap_or(0));
                let byte = s.at_column(dest, goal, self.view.tab).unwrap_or(head);
                self.selection.move_to(byte, extend);
                self.reveal = true;
                return;
            }
            _ => return,
        };
        self.go(target, extend)
    }
}
pub(super) struct Workspace {
    doc: Document,
    panes: [Pane; 2],
    active: usize,
    split: Split,
    router: Router<usize>,
    work: Rect,
    pub editing: bool,
    pub finding: bool,
    query: Field,
    invalid_query: bool,
    search: Option<Find>,
    offer: Option<Proposal>,
    pub review: bool,
    pub status: &'static str,
}
impl Workspace {
    pub fn new() -> Self {
        let text = "fn render() { draw(\"vesper\"); }\n// human + assistant · café 猫 👩‍💻\nlet count = 42;\n// An intentionally long line demonstrates soft wrapping across neighbouring panes.\n";
        let doc = Document::from_lines(text.lines().cycle().take(1_000_000), 256)
            .unwrap_or_else(|_| unreachable!("valid fixture"));
        let mut panes = [Pane::default(), Pane::default()];
        panes[1].view.first = 999_980;
        panes[1].selection = Selection::at(doc.snapshot().offset(999_980).unwrap_or(0));
        Self {
            doc,
            panes,
            active: 0,
            split: Split {
                direction: Direction::Horizontal,
                percent: 50,
                minimum: 12,
            },
            router: Router::default(),
            work: Rect::default(),
            editing: false,
            finding: false,
            invalid_query: false,
            query: Field::new(Kind::Text, 256),
            search: None,
            offer: None,
            review: false,
            status: "",
        }
    }
    pub fn cancel_drag(&mut self) {
        self.router.cancel();
        self.work = Rect::default();
    }
    fn publish(&mut self, before: &Snapshot, d: Delta) {
        self.search = None;
        for p in &mut self.panes {
            let top = before.offset(p.view.first).unwrap_or(before.bytes());
            let next = d.map(top, Bias::Right);
            p.view.first = d.snapshot().position(next).map_or(0, |p| p.0);
            p.selection.rebase(&d);
            p.goal = None;
        }
        self.panes[self.active].reveal = true;
    }
    fn insert(&mut self, text: &str, delete: Option<bool>) {
        let s = self.doc.snapshot();
        let mut range = self.panes[self.active].selection.range();
        if range.is_empty()
            && let Some(back) = delete
        {
            let pos = s.step(range.start, back);
            range = pos.min(range.start)..pos.max(range.end);
        }
        if range.is_empty() && text.is_empty() {
            return;
        }
        let end = range.start + text.len();
        match self.doc.edit(Actor::Human, range, text) {
            Ok(d) => {
                let n = d.snapshot().snap(end, Bias::Right);
                self.publish(&s, d);
                self.panes[self.active].go(n, false);
            }
            Err(_) => self.status = "Rejected edit",
        }
    }
    fn history(&mut self, redo: bool) {
        let s = self.doc.snapshot();
        let change = if redo {
            self.doc.redo()
        } else {
            self.doc.undo()
        };
        if let Some(d) = change {
            self.publish(&s, d);
            self.status = if redo { "Redone" } else { "Undone" }
        } else {
            self.status = "No history"
        }
    }
    fn propose(&mut self) {
        if self.offer.is_some() {
            self.review = true;
            return;
        }
        let s = self.doc.snapshot();
        let pos = self.panes[self.active].selection.head;
        let start = s.position(pos).and_then(|(i, _)| s.offset(i)).unwrap_or(0);
        self.offer = s
            .propose(
                Actor::Assistant,
                vec![(start..start, "// reviewed example\n".into())],
            )
            .ok();
        self.status = "Proposal staged · Ctrl+P review";
    }
    fn decide(&mut self, k: &Key) {
        match k {
            Key::Char('y') => {
                if let Some(p) = self.offer.take() {
                    let s = self.doc.snapshot();
                    match self.doc.apply(p) {
                        Ok(d) => {
                            self.publish(&s, d);
                            self.status = "Assistant edit accepted"
                        }
                        Err(_) => self.status = "Conflict or expired · unchanged",
                    }
                }
            }
            Key::Char('n') => {
                self.offer = None;
                self.status = "Discarded";
            }
            Key::Esc => self.status = "Review postponed",
            _ => return,
        }
        self.review = false;
    }
    pub fn advance(&mut self) -> bool {
        let Some(f) = self.search.as_mut() else {
            return false;
        };
        let s = self.doc.snapshot();
        match f.advance(s.revision(), 1024, |i| s.line(i)) {
            Progress::Found(i, r) => {
                let n = s.offset(i).unwrap_or(0);
                let p = &mut self.panes[self.active];
                p.go(s.snap(n + r.start, Bias::Left), false);
                p.go(s.snap(n + r.end, Bias::Right), true);
                self.status = "Match · Ctrl+N next";
                self.search = None;
            }
            Progress::Pending => return false,
            _ => {
                self.status = "No further match";
                self.search = None;
            }
        }
        true
    }
    pub fn searching(&self) -> bool {
        self.search.is_some()
    }
    fn start_find(&mut self) {
        let s = self.doc.snapshot();
        let start = s
            .position(self.panes[self.active].selection.head)
            .unwrap_or_default();
        if self.invalid_query {
            self.status = "Rejected query";
            return;
        }
        self.search = Find::literal(s.revision(), s.lines(), start, self.query.value()).ok();
        self.status = if self.search.is_some() {
            "Searching · Esc cancel"
        } else {
            "Enter search text"
        };
        self.advance();
    }
    fn filter(&mut self, k: &Key) {
        match k {
            Key::Enter => {
                self.finding = false;
                self.start_find()
            }
            Key::Esc => self.finding = false,
            Key::Char(ch) => {
                self.invalid_query = !self.query.insert(&ch.to_string());
            }
            Key::Paste(s) => {
                self.invalid_query = !self.query.insert(s);
            }
            Key::Rejected => self.invalid_query = true,
            Key::Backspace => {
                self.invalid_query = false;
                self.query.delete(true)
            }
            _ => {}
        }
    }
}
mod input;
#[cfg(test)]
mod tests;
