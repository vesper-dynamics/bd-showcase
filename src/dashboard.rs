//! Synthetic monitor. Independent sample clocks, stable process keys and cached panels.
use bd_terminal::{Gesture, Key};
use bd_ui::{
    chart::{History, Plot, Series},
    data::{Column, Grid},
    prelude::*,
};
use std::cmp::Ordering;

struct Process {
    id: u32,
    name: String,
    cpu: u64,
    mem: u64,
}
impl Row for Process {
    type Key = u32;
    fn key(&self) -> u32 {
        self.id
    }
    fn text(&self) -> &str {
        &self.name
    }
}
fn sample(n: u64, seed: u64) -> u64 {
    let t = n.wrapping_add(seed * 7919) % 5040;
    ((t % 64).abs_diff(32) * 2 + (t % 38).abs_diff(19) + (t % 45).abs_diff(22)).min(100)
}
fn rows(t: u64) -> Vec<Process> {
    (0..512u32)
        .map(|i| {
            let id = i + 1000;
            let name = [
                "compiler", "indexer", "renderer", "terminal", "synth", "backup", "audio", "worker",
            ][i as usize % 8];
            Process {
                id,
                name: format!("{name}-{i:03}"),
                cpu: sample(t, u64::from(i)),
                mem: (u64::from(i) * 31 + t % 17) % 4096,
            }
        })
        .collect()
}
const TITLES: [&str; 5] = ["CPU", "Memory", "Disk", "Network", "Processes"];
const COLUMNS: [Column<'_>; 4] = [
    Column {
        title: "PID",
        width: 6,
        right: true,
    },
    Column {
        title: "Name",
        width: 0,
        right: false,
    },
    Column {
        title: "CPU %",
        width: 7,
        right: true,
    },
    Column {
        title: "MiB",
        width: 7,
        right: true,
    },
];
struct Cache {
    panel: Panel,
    design: Design,
    active: bool,
}
pub(super) struct Monitor {
    palette: Option<palette::Commands>,
    pub filter: bool,
    pub paused: bool,
    table: Table<Process>,
    original: String,
    prior: Option<u32>,
    grid: Grid<u32>,
    router: Router<usize>,
    clocks: Schedule<usize>,
    ticks: [u64; 5],
    histories: [History; 5],
    cache: [Option<Cache>; 4],
    top: Rect,
    body: Rect,
    height: usize,
}
impl Monitor {
    pub fn new() -> Self {
        let mut clocks = Schedule::default();
        for (id, ms) in [250, 1000, 2000, 500, 1000].into_iter().enumerate() {
            clocks.every(id, 0, ms);
        }
        let histories = std::array::from_fn(|i| {
            let mut h = History::new(192);
            for t in 0..192 {
                h.push(Some(sample(t, i as u64)))
            }
            h
        });
        let mut grid = Grid::default();
        grid.sort.push((2, true));
        let mut m = Self {
            clocks,
            ticks: [192; 5],
            histories,
            cache: std::array::from_fn(|_| None),
            grid,
            table: Table::new(rows(192)),
            filter: false,
            palette: None,
            paused: false,
            original: String::new(),
            prior: None,
            router: Router::default(),
            height: 1,
            body: Rect::default(),
            top: Rect::default(),
        };
        m.sort();
        m.table.move_by(isize::MIN);
        m
    }
    fn sort(&mut self) {
        self.table.sort_by(|a, b| {
            for &(i, desc) in &self.grid.sort {
                let cmp = match i {
                    0 => a.id.cmp(&b.id),
                    1 => a.name.cmp(&b.name),
                    2 => a.cpu.cmp(&b.cpu),
                    _ => a.mem.cmp(&b.mem),
                };
                if cmp != Ordering::Equal {
                    return if desc { cmp.reverse() } else { cmp };
                }
            }
            a.id.cmp(&b.id)
        })
    }
    pub fn tick(&mut self, now: u64) -> bool {
        if self.paused {
            return false;
        }
        let due = self.clocks.due(now);
        for &i in &due {
            let t = self.ticks[i];
            self.ticks[i] += 1;
            if i == 4 {
                self.table.replace(rows(t));
                self.sort();
            } else {
                self.histories[i].push(Some(sample(t, i as u64)));
                if i == 3 {
                    self.histories[4].push(Some(sample(t, 4)))
                }
                self.cache[i] = None;
            }
        }
        !due.is_empty()
    }
    pub fn cancel(&mut self) {
        self.router.cancel();
        self.body = Rect::default();
        self.top = Rect::default();
    }
    pub fn handle(&mut self, k: &Key) -> bool {
        if self.route_palette(k) {
            return true;
        }
        if self.filter {
            match k {
                Key::Char(c) => self.table.insert(&c.to_string()),
                Key::Paste(s) => self.table.insert(s),
                Key::Rejected => self.table.set_query("\n"),
                Key::Backspace => self.table.backspace(),
                Key::Ctrl(21) => self.table.set_query(""),
                Key::Esc => {
                    self.table.set_query(&self.original);
                    if let Some(key) = self.prior {
                        self.table.focus(&key);
                    }
                    self.filter = false;
                }
                Key::Enter if self.table.filter().is_ok() => self.filter = false,
                _ => {}
            }
            return true;
        }
        match k {
            Key::Char('/') => {
                self.original = self.table.query().into();
                self.prior = self.table.selected().map(Row::key);
                self.filter = true;
                self.router.select(4);
            }
            Key::Char(' ') => self.paused = !self.paused,
            Key::Char('s') => {
                let next = self.grid.sort.first().map_or(0, |s| (s.0 + 1) % 4);
                self.grid.order(next, false);
                self.sort()
            }
            Key::Char('d') => {
                self.grid.order(self.grid.sort[0].0, false);
                self.sort()
            }
            Key::Tab => self.router.cycle(false),
            Key::Modified(k, m) if **k == Key::Tab && m.shift => self.router.cycle(true),
            Key::Up => self.table.move_by(-1),
            Key::Down => self.table.move_by(1),
            Key::PageUp => self.table.move_by(-(self.height as isize)),
            Key::PageDown => self.table.move_by(self.height as isize),
            Key::Home => self.table.move_by(isize::MIN),
            Key::End => self.table.move_by(isize::MAX),
            Key::Mouse(m) => {
                let pos = Position::new(m.x, m.y);
                if !self.top.contains(pos) && !self.body.contains(pos) {
                    return false;
                }
                match m.gesture {
                    Gesture::Down(0) => {
                        self.router.pointer(PointEvent::Down, pos);
                        if let Some(&(col, _)) =
                            self.grid.headers().iter().find(|(_, r)| r.contains(pos))
                        {
                            self.grid.order(col, m.modifiers.shift);
                            self.sort()
                        } else if self.body.contains(pos) && pos.y > self.body.y {
                            let first = self
                                .table
                                .position()
                                .saturating_sub(1 + self.height / 2)
                                .min(self.table.count().saturating_sub(self.height));
                            let n = first + usize::from(pos.y - self.body.y - 1);
                            if n < self.table.count() {
                                self.table
                                    .move_by(n as isize + 1 - self.table.position() as isize)
                            }
                        }
                    }
                    Gesture::Scroll(n) => self.table.move_by(isize::from(n) * 3),
                    Gesture::Up(0) => {
                        self.router.pointer(PointEvent::Up, pos);
                    }
                    _ => {}
                }
            }
            _ => return false,
        }
        true
    }
}
mod palette;
#[cfg(test)]
mod tests;
mod view;
