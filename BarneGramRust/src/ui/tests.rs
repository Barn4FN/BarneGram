use super::*;
use crate::{
    config::{Language, Preferences},
    telegram::Problem,
};
use iced_core::{Pixels, Size, mouse, renderer};
use iced_runtime::{UserInterface, user_interface::Cache};
use iced_tiny_skia::window::compositor::screenshot;
use iced_tiny_skia::{Renderer, graphics::Viewport};
use std::path::PathBuf;

fn render(app: &App, width: u32, height: u32, name: &str) {
    let mut renderer = Renderer::new(Font::DEFAULT, Pixels(16.0));
    let viewport = Viewport::with_physical_size(Size::new(width, height), 1.0);
    let bounds = viewport.logical_size();
    let mut ui = UserInterface::build(view(app), bounds, Cache::new(), &mut renderer);
    let cursor = mouse::Cursor::Unavailable;
    let redraw = iced_core::Event::Window(iced_core::window::Event::RedrawRequested(
        iced::time::Instant::now(),
    ));
    let _ = ui.update(
        &[redraw],
        cursor,
        &mut renderer,
        &mut iced_core::clipboard::Null,
        &mut vec![],
    );
    ui.draw(
        &mut renderer,
        &theme(app),
        &renderer::Style::default(),
        cursor,
    );
    let bytes = screenshot(&mut renderer, &viewport, Color::BLACK);
    let pixels = ::image::RgbaImage::from_raw(width, height, bytes).unwrap();
    let first = pixels.get_pixel(0, 0);
    assert!(
        pixels.pixels().filter(|pixel| *pixel != first).count() > (width * height / 22) as usize
    );
    if let Some(dir) = std::env::var_os("BARNEGRAM_PREVIEW_DIR") {
        let path = PathBuf::from(dir);
        std::fs::create_dir_all(&path).unwrap();
        pixels.save(path.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn desktop_and_compact_views_render_without_a_display_or_account() {
    let prefs = Preferences {
        language: Language::Ru,
        dark: true,
    };
    let mut app = App::new(prefs, false);
    render(&app, 1000, 710, "welcome");
    app.stage = Stage::Setup;
    app.notice = Some(Problem::Storage);
    render(&app, 380, 600, "api");
    app.stage = Stage::Password;
    render(&app, 380, 600, "password");
    let mut app = App::new(prefs, true);
    render(&app, 1110, 740, "chats");
    render(&app, 390, 660, "compact");
    app.prefs.dark = false;
    render(&app, 1000, 710, "light");
    app.inbox.selected = None;
    render(&app, 390, 660, "list");
    let app = App::new(
        Preferences {
            language: Language::En,
            dark: false,
        },
        true,
    );
    render(&app, 880, 640, "english");
}

fn interactions(app: &App, size: (u32, u32), point: (f32, f32), enter: bool) -> Vec<Event> {
    use iced_core::{Event as Input, Point, keyboard, window};
    let mut renderer = Renderer::new(Font::DEFAULT, Pixels(16.0));
    let bounds = Size::new(size.0 as f32, size.1 as f32);
    let mut ui = UserInterface::build(view(app), bounds, Cache::new(), &mut renderer);
    let position = Point::new(point.0, point.1);
    let cursor = mouse::Cursor::Available(position);
    let mut events = vec![
        Input::Window(window::Event::RedrawRequested(iced::time::Instant::now())),
        Input::Mouse(mouse::Event::CursorMoved { position }),
        Input::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Input::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ];
    if enter {
        events.push(Input::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Enter),
            modified_key: keyboard::Key::Named(keyboard::key::Named::Enter),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        }));
    }
    let mut events_out = vec![];
    let _ = ui.update(
        &events,
        cursor,
        &mut renderer,
        &mut iced_core::clipboard::Null,
        &mut events_out,
    );
    events_out
}

#[test]
fn desktop_buttons_and_keyboard_dispatch_the_expected_chat() {
    let prefs = Preferences {
        language: Language::Ru,
        dark: true,
    };
    let mut app = App::new(prefs, false);
    let demo = interactions(&app, (1000, 710), (486.0, 492.0), false);
    assert!(matches!(&*demo, [Event::Demo]));
    for event in demo {
        let _ = app.update(event);
    }
    let select = interactions(&app, (1110, 740), (148.0, 337.0), false);
    assert!(matches!(&*select, [Event::Select(3)]));
    for event in select {
        let _ = app.update(event);
    }
    let _ = app.update(Event::Draft(3, "Тестовая строка".into()));
    let sent = interactions(&app, (1110, 740), (760.0, 700.0), true);
    assert!(matches!(&*sent, [Event::Send(3)]));
    let button = interactions(&app, (1110, 740), (1068.0, 708.0), false);
    assert!(matches!(&*button, [Event::Send(3)]));
    let _ = app.update(Event::Send(3));
    let disabled = interactions(&app, (1110, 740), (1068.0, 708.0), false);
    assert!(disabled.is_empty());
    assert_eq!(
        app.inbox
            .active()
            .unwrap()
            .last
            .as_ref()
            .unwrap()
            .body
            .text(Language::Ru),
        "Тестовая строка"
    );
}

#[test]
fn compact_layout_can_navigate_back_and_switch_chats() {
    let prefs = Preferences {
        language: Language::Ru,
        dark: false,
    };
    let mut app = App::new(prefs, true);
    let back = interactions(&app, (390, 660), (32.0, 34.0), false);
    assert!(matches!(&*back, [Event::Back]));
    let _ = app.update(Event::Back);
    let select = interactions(&app, (390, 660), (138.0, 273.0), false);
    assert!(matches!(&*select, [Event::Select(2)]));
}
