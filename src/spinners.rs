//! Gallery timing and arrangement. All glyphs and fallback decisions belong to bd-ui.
use bd_ui::{Canvas, Rect, Role, center, toolkit::Spinner};

// Count only visible time. Pausing or covering the page freezes the displayed frame.
#[derive(Default)]
pub(super) struct Clock {
    last: u64,
    elapsed: u64,
}

impl Clock {
    pub fn tick(&mut self, now: u64, active: bool) -> bool {
        let delta = now.saturating_sub(std::mem::replace(&mut self.last, now));
        if !active {
            return false;
        }
        let before = self.frame();
        self.elapsed = self.elapsed.saturating_add(delta);
        self.frame() != before
    }

    pub fn frame(&self) -> usize {
        (self.elapsed / 80) as usize
    }
}

pub(super) fn draw(c: &mut Canvas, area: Rect, tick: usize) {
    use Spinner::*;
    let pairs = [
        [(Dots, "Dots"), (Arc, "Arc")],
        [(Dots9, "Dots9"), (CircleQuarters, "CircleQuarters")],
        [(Dots10, "Dots10"), (GrowVertical, "GrowVertical")],
        [(Ascii, "ASCII"), (GrowHorizontal, "GrowHorizontal")],
    ];
    let stride = (area.height.saturating_sub(1) / 4).clamp(1, 3);
    let group = center(area, 40, stride * 4 + 1);
    let split = group.width.saturating_sub(16).min(19);
    for (row, pair) in pairs.into_iter().enumerate() {
        let y = group.y + row as u16 * stride;
        for ((style, label), (x, width)) in pair
            .into_iter()
            .zip([(0, split), (split, group.width - split)])
        {
            let frame = match style {
                CircleQuarters | GrowVertical | GrowHorizontal | Ascii => tick / 2,
                _ => tick,
            };
            c.spinner_with(Rect::new(group.x + x, y, width, 1), style, frame, label);
        }
    }

    let y = group.y + stride * 4;
    c.label(Rect::new(group.x, y, 8, 1), "Scanner", Role::Info);
    let width = group.width - split;
    c.scanner(Rect::new(group.x + split, y, width, 1), tick, Role::Error);
}
