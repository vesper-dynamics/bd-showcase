//! Draw only visible text, keeping geometry in absolute terminal coordinates.
use super::*;
impl Workspace {
    pub fn draw(&mut self, c: &mut Canvas, area: Rect) {
        let s = Source(self.doc.snapshot());
        let mut a = area;
        if a.height < 2 {
            return;
        }
        a.height -= 1;
        self.work = a;
        let [l, handle, r] = self.split.areas(a);
        self.router
            .layout([Target::new(0, l), Target::new(1, r), Target::new(2, handle)]);
        c.label(bd_ui::center(handle, 1, 1), "↔", Role::Active);
        for (i, p) in self.panes.iter_mut().enumerate() {
            let active = i == self.active;
            let title = format!(
                "{} · {}",
                if i == 0 { "A" } else { "B" },
                if p.view.wrap { "wrap" } else { "line" }
            );
            let inside = c.frame(
                [l, r][i],
                Frame {
                    active,
                    ..Frame::new(&title)
                },
            );
            if p.area.width != inside.width {
                p.view.skip = 0;
            }
            if p.reveal || p.area != inside && active {
                p.view.reveal(
                    inside,
                    &s,
                    s.0.position(p.selection.head).map_or(0, |q| q.0),
                    s.0.position(p.selection.head).map_or(0, |q| q.1),
                );
                p.reveal = false;
            }
            p.area = inside;
            let mut spans = vec![];
            for line in p.view.first..(p.view.first + usize::from(inside.height)).min(s.lines()) {
                if let Some((n, t)) = s.line(line) {
                    let (len, role) = if t.starts_with("//") {
                        (t.len(), Role::Comment)
                    } else if t.starts_with("fn ") {
                        (2, Role::Keyword)
                    } else if t.starts_with("let ") {
                        (3, Role::Keyword)
                    } else {
                        (0, Role::Body)
                    };
                    if len > 0 {
                        spans.push(Span {
                            range: n..n + len,
                            role,
                        })
                    }
                    if let Some(start) = t.find('"')
                        && let Some(end) = t.rfind('"')
                        && start < end
                    {
                        spans.push(Span {
                            range: n + start..n + end + 1,
                            role: Role::Literal,
                        })
                    }
                    if !self.invalid_query
                        && !self.query.value().is_empty()
                        && let Some(start) = t.find(self.query.value())
                    {
                        spans.push(Span {
                            range: n + start..n + start + self.query.value().len(),
                            role: Role::Match,
                        });
                    }
                }
            }
            p.view.paint(
                c,
                inside,
                &s,
                Marks {
                    caret: active.then_some(p.selection.head),
                    selection: p.selection.range(),
                    spans: &spans,
                },
            );
        }
        let (i, x) =
            s.0.position(self.panes[self.active].selection.head)
                .unwrap_or_default();
        let status = if self.finding && self.invalid_query {
            "Rejected query · Backspace to repair".into()
        } else if self.finding {
            format!("Find › {}", self.query.display(true))
        } else {
            format!(
                "{}  {} / {} · byte {} · rev {}  {}",
                if self.editing { "EDIT" } else { "VIEW" },
                i + 1,
                s.lines(),
                x,
                s.0.revision(),
                self.status
            )
        };
        c.label(Rect::new(a.x, a.bottom(), a.width, 1), &status, Role::Info);
        if self.review
            && let Some(p) = &self.offer
        {
            let body = match self.doc.review(p) {
                Ok(ranges) => format!(
                    "Insert at line {}\n// reviewed example\n\nNo commands will run.",
                    s.0.position(ranges[0].start).map_or(1, |q| q.0 + 1)
                ),
                Err(_) => "Conflict or expired proposal. Discard and retry.".into(),
            };
            c.dialog(
                "Assistant · synthetic proposal",
                &body,
                "y accept · n discard · Esc later",
            );
        }
    }
}
