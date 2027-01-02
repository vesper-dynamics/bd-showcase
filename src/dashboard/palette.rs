//! Keep the monitor running while one typed command list owns input.
use super::Monitor;
use bd_terminal::Key;
use bd_ui::{
    Canvas, Design, Item, List, ListOptions, Position, Theme, render,
    scene::{Layer, Scene, SceneError},
};

pub(super) struct Commands {
    choices: List<char>,
    scene: Option<Scene<()>>,
}
impl Monitor {
    pub(crate) fn commands_open(&self) -> bool {
        self.palette.is_some()
    }
    pub(super) fn route_palette(&mut self, k: &Key) -> bool {
        let Some(menu) = &mut self.palette else {
            if *k != Key::Char('p') || self.filter {
                return false;
            }
            self.cancel();
            self.palette = Some(Commands {
                choices: List::new(
                    "Commands",
                    vec![
                        Item::new("Pause or resume", "Space", "Toggle synthetic sampling", ' '),
                        Item::new("Sort", "s", "Change sort column", 's'),
                        Item::new("Reverse", "d", "Reverse process order", 'd'),
                        Item::new("Filter", "/", "Search the process table", '/'),
                    ],
                ),
                scene: None,
            });
            return true;
        };
        match k {
            Key::Esc => self.palette = None,
            Key::Up => menu.choices.move_by(-1),
            Key::Down => menu.choices.move_by(1),
            Key::Char(c) => menu.choices.insert(&c.to_string()),
            Key::Paste(s) => menu.choices.insert(s),
            Key::Rejected => menu.choices.reject_filter(),
            Key::Backspace => menu.choices.backspace(),
            Key::Enter => {
                if let Some(&shortcut) = menu.choices.selected() {
                    self.palette = None;
                    self.handle(&Key::Char(shortcut));
                }
            }
            _ => {}
        }
        true
    }
    pub(crate) fn compose(&mut self, c: &mut Canvas, design: Design) -> Result<(), SceneError> {
        let Some(menu) = &mut self.palette else {
            return Ok(());
        };
        let (w, h) = c.size();
        let panel = render(
            &menu.choices,
            (w as u16, h as u16),
            Theme::Mono,
            ListOptions {
                application: "Monitor",
                ..Default::default()
            },
        );
        let at = Position::new(panel.left, panel.top);
        let layer = Layer::new((), panel, at);
        let grid = std::mem::replace(c, Canvas::new(w, h, design));
        let base = Layer::new((), grid.finish(), Position::new(0, 0));
        // Both images fit the already validated surface budget.
        if let Some(scene) = &mut menu.scene {
            scene.replace(0, base)?;
            scene.replace(1, layer)?;
        } else {
            let mut scene = Scene::new(base)?;
            scene.push(layer)?;
            menu.scene = Some(scene);
        }
        if let Some(scene) = &menu.scene {
            scene.paint(c)
        }
        Ok(())
    }
}
#[test]
fn ticking_behind_commands() {
    use crate::{App, Event, app::Effect};
    let mut app = App::new();
    app.page = 6;
    let size = (100, 28);
    app.view(size);
    app.handle(Event::Input(Key::Tab), size);
    let before = app.view(size).plain_rows();
    let focus = app.monitor.router.focus();
    for key in [Key::Char('p'), Key::Paste("q".into()), Key::Tab] {
        assert!(matches!(app.handle(Event::Input(key), size), Effect::Draw));
    }
    assert!(app.timed(3000));
    assert!(app.monitor.commands_open());
    app.handle(Event::Resize(95, 26), (95, 26));
    app.view((95, 26));
    assert_eq!(app.monitor.router.focus(), focus);
    app.handle(Event::Input(Key::Esc), size);
    assert!(!app.monitor.commands_open());
    assert_ne!(before, app.view(size).plain_rows());
    assert_eq!(app.monitor.router.focus(), focus);
}
