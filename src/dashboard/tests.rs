//! Exercise the public-facing interactions using only synthetic samples.

use super::*;
#[test]
fn identity_survives_sampling_focus_resize_and_search() {
    let mut m = Monitor::new();
    let draw = |m: &mut Monitor, w, h| {
        let mut c = Canvas::new(w, h, Theme::Mono);
        let area = c.area();
        m.draw(&mut c, area, &Theme::Mono.into());
    };
    draw(&mut m, 120, 30);
    m.handle(&Key::Tab);
    m.handle(&Key::Down);
    let id = m.table.selected().unwrap().id;
    assert!(!m.tick(249));
    assert!(m.tick(250));
    assert_eq!(m.ticks, [193, 192, 192, 192, 192]);
    m.handle(&Key::Char('s'));
    m.tick(2000);
    draw(&mut m, 55, 19);
    assert_eq!(m.table.selected().unwrap().id, id);
    assert_eq!(m.router.focus(), Some(1));
    m.handle(&Key::Char('/'));
    m.handle(&Key::Paste("'synth".into()));
    assert_eq!(m.table.count(), 64);
    m.handle(&Key::Rejected);
    m.tick(4000);
    assert!(m.table.selected().is_none());
    m.handle(&Key::Esc);
    assert_eq!(m.table.count(), 512);
    draw(&mut m, 22, 3);
}
