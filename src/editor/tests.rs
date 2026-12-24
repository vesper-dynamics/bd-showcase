//! Exercise the public-facing interactions using only synthetic samples.

use super::*;
#[test]
fn million_lines_two_views_and_explicit_review() {
    let mut w = Workspace::new();
    let draw = |w: &mut Workspace| {
        let mut c = Canvas::new(116, 26, Theme::Vesper);
        let area = c.area();
        w.draw(&mut c, area);
        c.finish().plain_rows().join("\n")
    };
    let original = draw(&mut w);
    assert!(original.contains("999981") && original.contains("1000000"));
    w.handle(&Key::Enter);
    w.handle(&Key::Paste("q猫\n".into()));
    assert!(draw(&mut w).contains("999982"));
    assert_eq!(w.doc.snapshot().line(0), Some("q猫"));
    w.handle(&Key::Tab);
    w.handle(&Key::Char('λ'));
    assert_eq!(
        w.doc.snapshot().line(999981).unwrap().chars().next(),
        Some('λ')
    );
    w.handle(&Key::Ctrl(21));
    assert!(!draw(&mut w).contains('λ'));
    w.handle(&Key::Ctrl(25));
    assert!(draw(&mut w).contains('λ'));
    w.handle(&Key::Ctrl(16));
    w.handle(&Key::Tab);
    w.handle(&Key::Char('X'));
    w.handle(&Key::Ctrl(16));
    let before = w.doc.snapshot().revision();
    w.handle(&Key::Paste("y".into()));
    assert!(w.review);
    assert_eq!(w.doc.snapshot().revision(), before);
    w.handle(&Key::Char('y'));
    assert_eq!(w.doc.snapshot().line(999981), Some("// reviewed example"));
    w.handle(&Key::Ctrl(6));
    w.handle(&Key::Paste("café".into()));
    w.handle(&Key::Enter);
    assert_eq!(
        w.doc.snapshot().read(w.panes[0].selection.range()).unwrap(),
        "café"
    );
    w.handle(&Key::Ctrl(23));
    assert!(!w.panes[0].view.wrap);
}
