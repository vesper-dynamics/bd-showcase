//! The same page and event logic should run without terminal ownership.
use super::*;
use bd_terminal::{Key, Terminal, Virtual};

#[test]
fn every_page_handles_resize_and_border_changes() {
    let mut app = App::new();
    for theme in 0..app::THEMES.len() {
        app.theme = theme;
        for page in 0..PAGES.len() {
            app.page = page;
            for (w, h) in [(1, 1), (41, 11), (42, 12), (80, 24), (120, 33)] {
                app.handle(Event::Input(Key::Char('b')), (w, h));
                let mut term = Virtual::new(80, 24);
                term.push(Event::Resize(w, h));
                let ev = term.read(Duration::ZERO).unwrap();
                app.handle(ev, term.size());
                term.present(&app.view(term.size()).styled_rows().unwrap())
                    .unwrap();
                assert_eq!(term.frame().len(), h);
            }
        }
    }
}

#[test]
fn literal_paste_does_not_activate_shortcuts_or_leak_to_events() {
    let mut app = App::new();
    let size = (85, 23);
    for k in [
        Key::Char('3'),
        Key::Enter,
        Key::Paste("q-secret-?6".into()),
        Key::Enter,
        Key::Char('6'),
    ] {
        assert!(matches!(
            app.handle(Event::Input(k), size),
            app::Effect::Draw
        ));
    }
    assert_eq!(app.text.display(false), "q-secret-?6");
    assert_eq!(app.page, 5);
    assert!(
        !app.view(size)
            .styled_rows()
            .unwrap()
            .join("")
            .contains("secret")
    );
}

#[test]
fn end_positions_last_row_and_dialog_captures_navigation() {
    let mut app = App::new();
    let size = (80, 24);
    app.page = 3;
    app.view(size);
    for key in [Key::End, Key::Char('?'), Key::Left, Key::Esc] {
        app.handle(Event::Input(key), size);
    }
    assert_eq!(app.page, 3);
    assert!(
        app.view(size)
            .styled_rows()
            .unwrap()
            .join("")
            .contains("1000000")
    );
}

#[test]
fn split_drag_selects_only_the_divider_and_reload_restores_file_style() {
    use bd_terminal::{Gesture, Mouse};
    let mut app = App::new();
    let size = (100, 24);
    app.page = 1;
    app.view(size);
    let handle = app.split.areas(app.work)[1];
    let mouse = |gesture, x| {
        Event::Input(Key::Mouse(Mouse {
            x,
            y: handle.y,
            gesture,
            modifiers: Default::default(),
        }))
    };
    app.handle(mouse(Gesture::Down(0), handle.x), size);
    app.handle(mouse(Gesture::Drag(0), app.work.x + 20), size);
    app.handle(mouse(Gesture::Up(0), app.work.x + 20), size);
    assert!((18..=24).contains(&app.split.percent));
    app.handle(Event::Input(Key::Char('b')), size);
    let design = Design::parse("border='double'\nreduced_motion=true").unwrap();
    app.apply_design(design);
    assert_eq!(app.design().border, bd_ui::Border::Double);
    app.page = 0;
    assert!(!app.advance());
}

#[test]
fn palette_rejects_stale_actions_and_modal_captures_quit() {
    let mut a = App::new();
    let size = (80, 24);
    for k in [
        Key::Char('9'),
        Key::Enter,
        Key::Paste("x\ny".into()),
        Key::Enter,
    ] {
        a.handle(Event::Input(k), size);
    }
    assert!(a.lab.open);
    for k in [Key::Esc, Key::Char('?'), Key::Char('q')] {
        assert!(matches!(a.handle(Event::Input(k), size), app::Effect::Draw));
    }
    assert!(a.modal.is_some());
}

#[test]
fn independent_million_line_peers() {
    use bd_editor::{
        Bias,
        buffer::Actor,
        document::{Document, replica::Replica},
    };
    let seed = Document::from_lines((0..1_000_000).map(|_| "row"), 0).unwrap();
    let mut left = Replica::new(seed.snapshot(), 1);
    let mut right = left.fork(2).unwrap();
    let end = left.snapshot().offset(999_999).unwrap();
    let viewport = left.anchor(end, Bias::Right).unwrap();
    for (r, n, s) in [(&mut left, 0, "first\n"), (&mut right, end, "last ")] {
        r.apply(
            r.snapshot()
                .propose(Actor::Human, vec![(n..n, s.into())])
                .unwrap(),
        )
        .unwrap();
    }
    left.merge(&right.history()).unwrap();
    right.merge(&left.history()).unwrap();
    assert_eq!(right.resolve(&viewport), Ok(end + 11));
    left.undo().unwrap();
    right.merge(&left.since(&right.version()).unwrap()).unwrap();
    for r in [left, right] {
        assert_eq!(r.snapshot().line(999_999), Some("last row"));
        assert_eq!(r.resolve(&viewport), Ok(end + 5));
    }
}

#[test]
fn gallery_animates_all_styles_and_stops_while_inactive() {
    use bd_ui::toolkit::Spinner::*;
    let mut app = App::new();
    let size = (42, 12);
    app.handle(Event::Input(Key::Char('0')), size);
    for dimensions in [size, (96, 26), (120, 32)] {
        app.view(dimensions);
        assert_eq!(app.tabs.len(), PAGES.len());
    }
    let initial = app.view(size).plain_rows().join("\n");
    assert!(!app.timed(79));
    assert!(app.timed(160));
    let next = app.view(size).plain_rows().join("\n");
    for (style, label, frame) in [
        (Dots, "Dots", 2),
        (Dots9, "Dots9", 2),
        (Dots10, "Dots10", 2),
        (Arc, "Arc", 2),
        (CircleQuarters, "CircleQuarters", 1),
        (GrowVertical, "GrowVertical", 1),
        (GrowHorizontal, "GrowHorizontal", 1),
        (Ascii, "ASCII", 1),
    ] {
        assert!(initial.contains(&format!("{} {label}", style.frame(0))));
        assert!(next.contains(&format!("{} {label}", style.frame(frame))));
    }
    assert!(initial.contains("Scanner") && initial.contains("█▓▒░"));
    assert!(next.contains("▒▓█"));

    let mut now = 160;
    for (stop, resume) in [
        (Key::Char(' '), Key::Char(' ')),
        (Key::Focus(false), Key::Focus(true)),
        (Key::Char('c'), Key::Esc),
        (Key::Char('1'), Key::Char('0')),
    ] {
        app.handle(Event::Input(stop), size);
        app.view(size);
        now += 2_000;
        assert!(!app.timed(now));
        app.handle(Event::Input(resume), size);
        assert_eq!(app.view(size).plain_rows().join("\n"), next);
    }
    app.view((41, 11));
    assert!(!app.timed(now + 500));
    app.view(size);
    assert!(app.timed(now + 580));

    app.apply_design(Design::parse("reduced_motion=true").unwrap());
    let still = app.view(size).plain_rows();
    assert!(still.join("\n").contains("* GrowHorizontal"));
    assert!(!app.timed(now + 2_000));
    assert_eq!(still, app.view(size).plain_rows());
}

#[test]
fn controls_activity_uses_time_and_preserves_reset() {
    let mut app = App::new();
    let size = (80, 24);
    app.handle(Event::Input(Key::Char('9')), size);
    let first = app.view(size).plain_rows();
    assert!(app.timed(80));
    assert_ne!(app.view(size).plain_rows(), first);
    app.handle(Event::Input(Key::Char('0')), size);
    assert_eq!(PAGES[app.page], "Controls");
    app.handle(Event::Input(Key::Char(' ')), size);
    assert!(!app.timed(160));
    app.handle(Event::Input(Key::Char(' ')), size);
    app.handle(Event::Input(Key::Enter), size);
    assert!(!app.timed(240));
    app.handle(Event::Input(Key::Esc), size);
    app.view((42, 12));
    assert!(!app.timed(320));
    app.handle(Event::Input(Key::Tab), size);
    assert_eq!(PAGES[app.page], "Spinners");
}
