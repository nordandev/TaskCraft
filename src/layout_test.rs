// Made by Nordan
use super::*;
use iced::{
    Pixels, Renderer, Size,
    advanced::{
        Layout,
        graphics::text::font_system,
        layout,
        renderer::{Headless, Style},
        widget::Tree,
    },
};

#[test]
fn compact_layout_fits_both_themes() {
    let mut fonts = font_system().write().unwrap();
    fonts.load_font(
        include_bytes!("../assets/fonts/JetBrainsMonoNerdFont-Regular.ttf")
            .as_slice()
            .into(),
    );
    fonts.load_font(
        include_bytes!("../assets/fonts/JetBrainsMonoNerdFont-SemiBold.ttf")
            .as_slice()
            .into(),
    );
    drop(fonts);
    let size = Size::new(464., 296.);
    for (dark, settings, consent, name) in [
        (true, false, false, "graphite.rgba"),
        (false, false, false, "paper.rgba"),
        (true, true, false, "settings.rgba"),
        (false, true, false, "settings-light.rgba"),
        (true, true, true, "consent.rgba"),
    ] {
        let mut renderer = Renderer::new(ui::MONO, Pixels(16.0));
        let mut app = App::new();
        app.prefs.dark = dark;
        app.prefs.play_delay = settings && !dark;
        app.prefs.sounds = dark;
        app.prefs.check_updates = !consent && dark;
        if settings && dark {
            app.updates = updates::Status::Checking;
        }
        if settings {
            let mut editor = Editor::new(app.prefs);
            editor.consent = consent;
            app.editor = Some(editor);
        }
        if !dark && !settings {
            app.name = "Monthly reporting with a very long file name.taskcraft".into();
            let tape = Arc::make_mut(&mut app.tape);
            tape.duration_ms = 86312;
            tape.events.push((11111, tape::Action::Move(0, 0)));
            app.notice = "F9 plays in any window. Ctrl+S saves the macro.".into();
        }
        let mut root = app.view();
        let mut tree = Tree::new(root.as_widget());
        let node = root.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, size),
        );
        let body = &node.children()[0];
        let sections = body.children();
        if settings {
            if !consent {
                for section in &sections[1..4] {
                    for option in section.children() {
                        assert_eq!(option.bounds().width, 208.);
                        assert!(option.bounds().height >= 24.);
                    }
                }
            }
            assert_eq!(sections.last().unwrap().bounds().height, 30.);
            assert!(body.bounds().height <= size.height);
        } else {
            assert_eq!(sections.len(), if app.notice.is_empty() { 4 } else { 5 });
            for (row, min) in sections.iter().zip([32., 76., 40., 30., 15.]) {
                assert!(row.bounds().height >= min, "{:?}", row.bounds());
            }
        }
        if let Some(dir) = std::env::var_os("TASKCRAFT_RENDER_DIR") {
            let theme = if dark {
                iced::Theme::Dark
            } else {
                iced::Theme::Light
            };
            root.as_widget_mut().update(
                &mut tree,
                &iced::Event::Window(iced::window::Event::RedrawRequested(
                    iced::time::Instant::now(),
                )),
                Layout::new(&node),
                iced::mouse::Cursor::Unavailable,
                &renderer,
                &mut iced::advanced::clipboard::Null,
                &mut iced::advanced::Shell::new(&mut Vec::new()),
                &iced::Rectangle::with_size(size),
            );
            root.as_widget().draw(
                &tree,
                &mut renderer,
                &theme,
                &Style::default(),
                Layout::new(&node),
                iced::mouse::Cursor::Unavailable,
                &iced::Rectangle::with_size(size),
            );
            let pixels = renderer.screenshot(Size::new(464, 296), 1.0, iced::Color::BLACK);
            std::fs::write(Path::new(&dir).join(name), pixels).unwrap();
        }
    }
}

#[test]
fn toolbar_tooltips_work_with_an_update_and_disabled_buttons() {
    let mut app = App::new();
    app.updates = updates::Status::InstallFailed;
    assert!(!app.enabled(Control::Save));
    assert!(!app.enabled(Control::Clear));
    let renderer = Renderer::new(ui::MONO, Pixels(16.0));
    let viewport = iced::Rectangle::with_size(Size::new(464., 296.));
    let mut root = app.view();
    let mut tree = Tree::new(root.as_widget());
    let node = root.as_widget_mut().layout(
        &mut tree,
        &renderer,
        &layout::Limits::new(Size::ZERO, viewport.size()),
    );
    let layout = Layout::new(&node);
    let header = layout.children().next().unwrap().children().next().unwrap();
    let buttons: Vec<_> = header.children().skip(4).collect();
    assert_eq!(buttons.len(), 5);
    for button in buttons {
        assert_eq!(button.bounds().size(), Size::new(30., 30.));
        let cursor = iced::mouse::Cursor::Available(button.bounds().center());
        for after_delay in [false, true] {
            if after_delay {
                std::thread::sleep(Duration::from_millis(365));
            }
            root.as_widget_mut().update(
                &mut tree,
                &iced::Event::Window(window::Event::RedrawRequested(iced::time::Instant::now())),
                layout,
                cursor,
                &renderer,
                &mut iced::advanced::clipboard::Null,
                &mut iced::advanced::Shell::new(&mut Vec::new()),
                &viewport,
            );
            let overlay = root.as_widget_mut().overlay(
                &mut tree,
                layout,
                &renderer,
                &viewport,
                iced::Vector::ZERO,
            );
            assert_eq!(overlay.is_some(), after_delay);
        }
    }
}

#[test]
fn theme_slider_accepts_clicks_and_drags_in_settings() {
    use iced::mouse::{Button, Cursor, Event};

    let mut app = App::new();
    let _ = app.handle(Message::Press(Control::Settings));
    let renderer = Renderer::new(ui::MONO, Pixels(16.0));
    let viewport = iced::Rectangle::with_size(Size::new(464., 296.));
    let mut tree = Tree::new(app.view().as_widget());
    let mut pointer = |app: &mut App, x: f32, event: Event| {
        let mut messages = vec![];
        let mut root = app.view();
        tree.diff(root.as_widget());
        let node = root.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, viewport.size()),
        );
        let layout = Layout::new(&node);
        let switches = layout.children().next().unwrap().children().next().unwrap();
        let slider = switches.children().nth(1).unwrap().bounds();
        assert_eq!(slider.size(), Size::new(208., 30.));
        root.as_widget_mut().update(
            &mut tree,
            &iced::Event::Mouse(event),
            layout,
            Cursor::Available(iced::Point::new(slider.x + x, slider.center_y())),
            &renderer,
            &mut iced::advanced::clipboard::Null,
            &mut iced::advanced::Shell::new(&mut messages),
            &viewport,
        );
        drop(root);
        for message in messages {
            let _ = app.handle(message);
        }
    };
    pointer(&mut app, 160., Event::ButtonPressed(Button::Left));
    pointer(&mut app, 160., Event::ButtonReleased(Button::Left));
    assert!(!app.prefs.dark);
    let _ = app.handle(Message::Frame(
        time::Instant::now() + Duration::from_secs(1),
    ));
    assert_eq!(app.editor.as_ref().unwrap().theme.position, 104.);
    pointer(&mut app, 155., Event::ButtonPressed(Button::Left));
    pointer(
        &mut app,
        72.,
        Event::CursorMoved {
            position: iced::Point::ORIGIN,
        },
    );
    assert_eq!(app.editor.as_ref().unwrap().theme.position, 21.);
    pointer(&mut app, 72., Event::ButtonReleased(Button::Left));
    assert!(app.prefs.dark);
}
