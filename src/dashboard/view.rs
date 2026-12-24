//! Responsive monitor layout and panel caches. No sampling runs during paint.
use super::*;
impl Monitor {
    pub(crate) fn draw(&mut self, c: &mut Canvas, a: Rect, design: &Design) {
        let wide = a.width >= 88;
        let tall = a.height >= 17;
        let panel_h = if tall {
            (a.height / 2).clamp(10, 22)
        } else {
            a.height.saturating_sub(4).min(6)
        };
        if panel_h == 0 {
            self.top = Rect::default();
            self.router.layout([Target::new(4, a)]);
            self.processes(c, a, true);
            return;
        }
        self.top = Rect::new(a.x, a.y, a.width, panel_h);
        let mut panels = if wide || !tall {
            grid(self.top, 4, 1, 0)
        } else {
            grid(self.top, 2, 2, 0)
        };
        panels.push(Rect::new(a.x, a.y + panel_h, a.width, a.height - panel_h));
        self.router
            .layout(panels.iter().enumerate().map(|(i, &r)| Target::new(i, r)));
        for (i, &r) in panels.iter().enumerate() {
            let active = self.router.focus() == Some(i);
            if i == 4 {
                self.processes(c, r, active);
                continue;
            }
            let Some(cache) = self.cache.get_mut(i) else {
                continue;
            };
            if cache.as_ref().is_none_or(|e| {
                e.active != active
                    || e.design != *design
                    || e.panel.buffer.area.width != r.width
                    || e.panel.buffer.area.height != r.height
            }) {
                let Ok(mut layer) = Canvas::try_sized(
                    r.width.into(),
                    r.height.into(),
                    design.clone(),
                    bd_ui::surface::CELLS,
                ) else {
                    continue;
                };
                let value = self.histories[i].latest().unwrap_or(0);
                let title = format!("{} {value}{}", TITLES[i], ["%", "%", " MB/s", " MB/s"][i]);
                let mut inner = if r.height >= 3 {
                    layer.frame(
                        layer.area(),
                        Frame {
                            active,
                            ..Frame::new(&title)
                        },
                    )
                } else {
                    layer.label(layer.area(), &title, Role::Accent);
                    Rect::new(0, 1, r.width, r.height.saturating_sub(1))
                };
                if i == 1 {
                    layer.gauge(
                        inner,
                        &[(value, Role::Series2), ((100 - value) / 2, Role::Series4)],
                        100,
                    );
                    if inner.height > 5 {
                        let mut lower = inner;
                        lower.y += 4;
                        lower.height -= 4;
                        let cache = (100 - value) / 2;
                        layer.property(lower, "Cache", &format!("{:.1} GiB", cache as f32 * 0.32));
                        lower.y += 1;
                        lower.height -= 1;
                        layer.property(
                            lower,
                            "Available",
                            &format!("{:.1} GiB", (100 - value - cache) as f32 * 0.32),
                        );
                        if lower.height >= 3 {
                            lower.y += 2;
                            lower.height -= 2;
                            layer.plot(
                                lower,
                                &[Series {
                                    values: &self.histories[i],
                                    role: Role::Series2,
                                    plot: Plot::Line,
                                }],
                                Some(100),
                            );
                        }
                    }
                    if inner.height > 2 {
                        inner.y += 2;
                        inner.height -= 2;
                        layer.property(
                            inner,
                            "Used",
                            &format!("{:.1} / 32 GiB", value as f32 * 0.32),
                        );
                    }
                } else {
                    let mut traces = vec![Series {
                        values: &self.histories[i],
                        role: [Role::Series1, Role::Series2, Role::Series3, Role::Series2][i],
                        plot: if i == 2 { Plot::Bars } else { Plot::Line },
                    }];
                    if i == 3 {
                        traces.push(Series {
                            values: &self.histories[4],
                            role: Role::Series4,
                            plot: Plot::Line,
                        });
                    }
                    if inner.height >= 5 {
                        inner.height -= 1;
                        let legend = Rect::new(inner.x, inner.bottom(), inner.width, 1);
                        layer.property(
                            legend,
                            ["250 ms", "", "2 s", "RX / TX"][i],
                            ["100%", "", "100 MB/s", "500 ms"][i],
                        );
                    }
                    layer.plot(inner, &traces, Some(100));
                }
                *cache = Some(Cache {
                    panel: layer.finish(),
                    design: design.clone(),
                    active,
                });
            }
            if let Some(e) = cache {
                c.blit(r, &e.panel)
            }
        }
    }
    fn processes(&mut self, c: &mut Canvas, r: Rect, active: bool) {
        let status = if self.paused { "paused" } else { "live" };
        let title = format!(
            "Processes  {} / {}  {status}  /{}",
            self.table.position(),
            self.table.count(),
            self.table.query()
        );
        let a = if r.height >= 5 {
            c.frame(
                r,
                Frame {
                    active,
                    ..Frame::new(&title)
                },
            )
        } else {
            c.label(r, &title, Role::Accent);
            Rect::new(r.x, r.y + 1, r.width, r.height.saturating_sub(1))
        };
        self.body = a;
        self.height = usize::from(a.height.saturating_sub(1));
        let visible: Vec<_> = self.table.visible(self.height).collect();
        self.grid.paint(c, a, &COLUMNS, visible.len(), |n, col| {
            let (p, selected) = visible[n];
            let label = match col {
                0 => format!("{}{}", if selected { ">" } else { " " }, p.id),
                1 => p.name.clone(),
                2 => p.cpu.to_string(),
                _ => p.mem.to_string(),
            };
            (
                label,
                if selected {
                    Role::Focus
                } else if col == 2 {
                    Role::Series2
                } else {
                    Role::Body
                },
            )
        });
        if a.height > 1 && visible.is_empty() {
            c.label(
                Rect::new(a.x, a.y + 1, a.width, 1),
                self.table.filter().err().unwrap_or("No matches"),
                Role::Alert,
            )
        }
    }
}
