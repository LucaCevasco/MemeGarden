use std::cell::{Cell, RefCell};
use std::error::Error;
use std::rc::Rc;

use meme_garden_core::SimConfig;
use meme_garden_ui::{draw, App, Controls, Key};
use ratzilla::event::{KeyEvent as TermKeyEvent, MouseEvent as TermMouseEvent};
use ratzilla::ratatui::backend::{Backend, ClearType, WindowSize};
use ratzilla::ratatui::buffer::Cell as TermCell;
use ratzilla::ratatui::layout::{Position, Rect, Size};
use ratzilla::ratatui::Terminal;
use ratzilla::web_sys::wasm_bindgen::{closure::Closure, JsCast};
use ratzilla::web_sys::{self, KeyboardEvent, MouseEvent};
use ratzilla::{DomBackend, WebEventHandler, WebRenderer};

const PRESETS: [(&str, &str); 4] = [
    (
        "cooperation-vs-selfish-low",
        include_str!("../../../configs/presets/cooperation-vs-selfish-low.toml"),
    ),
    (
        "cooperation-vs-selfish-mid",
        include_str!("../../../configs/presets/cooperation-vs-selfish-mid.toml"),
    ),
    (
        "cooperation-vs-selfish-high",
        include_str!("../../../configs/presets/cooperation-vs-selfish-high.toml"),
    ),
    (
        "parasitic-memes",
        include_str!("../../../configs/presets/parasitic-memes.toml"),
    ),
];

pub fn run() -> Result<(), Box<dyn Error>> {
    let presets = PRESETS
        .iter()
        .map(|(name, toml)| {
            let cfg = SimConfig::from_toml_str(toml).expect("shipped presets parse");
            (name.to_string(), cfg)
        })
        .collect();
    let app = Rc::new(RefCell::new(App::with_presets(presets, 3, 10.0)));
    app.borrow_mut().controls = Controls {
        quit: false,
        restart: true,
        mouse: true,
    };
    // Clicks arrive in screen cells; mapping them to the grid needs the size of
    // the frame they were drawn on.
    let screen = Rc::new(Cell::new(Rect::default()));

    let terminal = Terminal::new(FitDom(DomBackend::new()?))?;
    let window = web_sys::window().ok_or("no window")?;

    // Listen on the window, not on ratzilla's grid element: the grid is rebuilt
    // on every resize (dropping its listeners), and it only hears keys while
    // focused, which Tab itself takes away.
    let on_key = Closure::<dyn FnMut(KeyboardEvent)>::new({
        let app = app.clone();
        move |e: KeyboardEvent| {
            if e.ctrl_key() || e.meta_key() || e.alt_key() {
                return;
            }
            let key = match e.key().as_str() {
                "Tab" if e.shift_key() => Key::BackTab,
                "Tab" => Key::Tab,
                "Escape" => Key::Esc,
                "ArrowUp" => Key::Up,
                "ArrowDown" => Key::Down,
                "ArrowLeft" => Key::Left,
                "ArrowRight" => Key::Right,
                k if k.chars().count() == 1 => Key::Char(k.chars().next().unwrap_or(' ')),
                _ => return,
            };
            e.prevent_default();
            app.borrow_mut().handle_key(key);
        }
    });
    window
        .add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref())
        .map_err(|_| "could not listen for keys")?;
    on_key.forget();

    let on_click = Closure::<dyn FnMut(MouseEvent)>::new({
        let app = app.clone();
        let screen = screen.clone();
        move |e: MouseEvent| {
            if let Some((col, row)) = cell_under(e.client_x() as f64, e.client_y() as f64) {
                app.borrow_mut().handle_click(screen.get(), col, row);
            }
        }
    });
    window
        .add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())
        .map_err(|_| "could not listen for clicks")?;
    on_click.forget();

    let mut last = now_ms();
    terminal.draw_web(move |f| {
        let now = now_ms();
        app.borrow_mut().advance(((now - last) / 1000.0) as f32);
        last = now;
        screen.set(f.area());
        draw(f, &app.borrow());
    });
    Ok(())
}

/// The terminal cell under a point in CSS pixels, measured from the grid itself.
fn cell_under(x: f64, y: f64) -> Option<(u16, u16)> {
    let grid = web_sys::window()?.document()?.get_element_by_id("grid")?;
    let first = grid
        .first_element_child()?
        .first_element_child()?
        .get_bounding_client_rect();
    let origin = grid.get_bounding_client_rect();
    let (w, h) = (first.width(), first.height());
    if w <= 0.0 || h <= 0.0 || x < origin.left() || y < origin.top() {
        return None;
    }
    Some((
        ((x - origin.left()) / w) as u16,
        ((y - origin.top()) / h) as u16,
    ))
}

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

/// `DomBackend` in ratzilla 0.3.1 builds its grid from the measured cell size
/// but reports `size()` from a fixed 10x20 px cell, so ratatui would draw into
/// a corner of the page. This reports the grid that is actually on the page.
struct FitDom(DomBackend);

impl FitDom {
    fn grid_size() -> Option<Size> {
        let grid = ratzilla::web_sys::window()?
            .document()?
            .get_element_by_id("grid")?;
        let rows = grid.child_element_count() as u16;
        let cols = grid.first_element_child()?.child_element_count() as u16;
        (rows > 0 && cols > 0).then_some(Size::new(cols, rows))
    }

    /// ratatui clears after a resize and then sends only non-blank cells, but
    /// `DomBackend` doesn't clear, so stale characters would stay on screen.
    fn blank_grid(&mut self) -> std::io::Result<()> {
        let Some(size) = Self::grid_size() else {
            return Ok(());
        };
        let blank = TermCell::default();
        let cells: Vec<(u16, u16, &TermCell)> = (0..size.height)
            .flat_map(|y| (0..size.width).map(move |x| (x, y)))
            .map(|(x, y)| (x, y, &blank))
            .collect();
        self.0.draw(cells.into_iter())
    }
}

impl Backend for FitDom {
    type Error = std::io::Error;

    fn draw<'a, I>(&mut self, content: I) -> Result<(), Self::Error>
    where
        I: Iterator<Item = (u16, u16, &'a TermCell)>,
    {
        self.0.draw(content)
    }
    fn hide_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.hide_cursor()
    }
    fn show_cursor(&mut self) -> Result<(), Self::Error> {
        self.0.show_cursor()
    }
    fn get_cursor_position(&mut self) -> Result<Position, Self::Error> {
        self.0.get_cursor_position()
    }
    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), Self::Error> {
        self.0.set_cursor_position(position)
    }
    fn clear(&mut self) -> Result<(), Self::Error> {
        self.blank_grid()
    }
    fn clear_region(&mut self, clear_type: ClearType) -> Result<(), Self::Error> {
        match clear_type {
            ClearType::All => self.blank_grid(),
            other => self.0.clear_region(other),
        }
    }
    fn size(&self) -> Result<Size, Self::Error> {
        Self::grid_size().map_or_else(|| self.0.size(), Ok)
    }
    fn window_size(&mut self) -> Result<WindowSize, Self::Error> {
        self.0.window_size()
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        self.0.flush()
    }
}

impl WebEventHandler for FitDom {
    fn on_mouse_event<F>(&mut self, callback: F) -> Result<(), ratzilla::error::Error>
    where
        F: FnMut(TermMouseEvent) + 'static,
    {
        self.0.on_mouse_event(callback)
    }
    fn clear_mouse_events(&mut self) {
        self.0.clear_mouse_events()
    }
    fn on_key_event<F>(&mut self, callback: F) -> Result<(), ratzilla::error::Error>
    where
        F: FnMut(TermKeyEvent) + 'static,
    {
        self.0.on_key_event(callback)
    }
    fn clear_key_events(&mut self) {
        self.0.clear_key_events()
    }
}
