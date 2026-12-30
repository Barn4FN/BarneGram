mod chat;
mod login;

use crate::{
    app::{App, Event},
    telegram::Stage,
};
use iced::{
    Alignment::Center,
    Color, Element, Fill, Font, Length, Theme, border, color, font,
    widget::{button, container, image, responsive, row, space, svg, text, text_input, tooltip},
};

type View<'a> = Element<'a, Event>;

pub fn theme(app: &App) -> Theme {
    if app.prefs.dark {
        Theme::Dark
    } else {
        Theme::Light
    }
}

pub fn view(app: &App) -> View<'_> {
    let colors = Colors::new(app.prefs.dark);
    if app.stage == Stage::Chats {
        responsive(move |size| chat::screen(app, colors, size.width)).into()
    } else {
        login::screen(app, colors)
    }
}

#[derive(Clone, Copy)]
struct Colors {
    background: Color,
    panel: Color,
    field: Color,
    hover: Color,
    line: Color,
    primary: Color,
    accent: Color,
    active: Color,
    fg: Color,
    sub: Color,
    error: Color,
    sent: Color,
    received: Color,
}

impl Colors {
    fn new(dark: bool) -> Self {
        if dark {
            Self {
                background: color!(0x0d1826),
                panel: color!(0x162435),
                field: color!(0x203347),
                hover: color!(0x233b53),
                line: color!(0x2a394d),
                primary: color!(0x238bcb),
                accent: color!(0x65c1fa),
                active: color!(0x246ca0),
                fg: color!(0xf3f7fd),
                sub: color!(0x9caec2),
                error: color!(0xff978c),
                sent: color!(0x245781),
                received: color!(0x203348),
            }
        } else {
            Self {
                background: color!(0xe3eef6),
                panel: Color::WHITE,
                field: color!(0xeff4f9),
                hover: color!(0xe8f2f9),
                line: color!(0xdde7f1),
                primary: color!(0x147fba),
                accent: color!(0x0f79b3),
                active: color!(0x2285bf),
                fg: color!(0x14283a),
                sub: color!(0x536e85),
                error: color!(0xb72d3d),
                sent: color!(0xc7e9fd),
                received: Color::WHITE,
            }
        }
    }
}

fn semibold() -> Font {
    Font {
        weight: font::Weight::Semibold,
        ..Font::DEFAULT
    }
}

fn surface(bg: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(bg.into()),
        border: border::rounded(radius),
        ..Default::default()
    }
}

fn rule(color: Color, vertical: bool) -> View<'static> {
    let (width, height) = if vertical {
        (1.into(), Fill)
    } else {
        (Fill, 1.into())
    };
    container(space())
        .width(width)
        .height(height)
        .style(move |_| surface(color, 0.0))
        .into()
}

fn label_button<'a>(
    colors: Colors,
    label: &'a str,
    event: Option<Event>,
    primary: bool,
    width: Length,
) -> View<'a> {
    button(text(label).size(15).font(semibold()).width(width).center())
        .on_press_maybe(event)
        .padding([11, 16])
        .width(width)
        .style(move |_, status| {
            let (bg, fg) = match (primary, status) {
                (_, button::Status::Disabled) => (colors.field, colors.sub),
                (true, button::Status::Hovered) => (color!(0x289fdf), Color::WHITE),
                (true, _) => (colors.primary, Color::WHITE),
                (_, button::Status::Hovered) => (colors.hover, colors.accent),
                (_, _) => (colors.field, colors.accent),
            };
            button::Style {
                background: Some(bg.into()),
                text_color: fg,
                border: border::rounded(12),
                ..Default::default()
            }
        })
        .into()
}

fn field<'a>(colors: Colors, hint: &str, value: &str) -> text_input::TextInput<'a, Event> {
    text_input(hint, value)
        .size(15)
        .padding([12, 14])
        .style(move |_, state| {
            let focused = matches!(state, text_input::Status::Focused { .. });
            text_input::Style {
                background: colors.field.into(),
                border: border::rounded(12).width(1).color(if focused {
                    colors.accent
                } else {
                    Color::TRANSPARENT
                }),
                icon: colors.sub,
                placeholder: colors.sub,
                value: colors.fg,
                selection: colors.primary.scale_alpha(0.55),
            }
        })
}

const BACK: &str = "M20 12H4 M11 5l-7 7 7 7";
const SUN: &str = "M17 12a5 5 0 1 1-10 0a5 5 0 1 1 10 0 M12 2v2m0 16v2M2 12h2m16 0h2M4.93 4.93l1.42 1.42m11.3 11.3 1.42 1.42M4.93 19.07l1.42-1.42m11.3-11.3 1.42-1.42";
const MOON: &str = "M21 13A9 9 0 0 1 11 3a9 9 0 1 0 10 10Z";
const EXIT: &str = "M10 4H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h5 M10 12h11m-5-5 5 5-5 5";
const CLOSE: &str = "M6 6l12 12M6 18 18 6";
const REFRESH: &str = "M20 10a8 8 0 0 0-14-3L4 10m0-5v5h5M4 14a8 8 0 0 0 14 3l2-3m0 5v-5h-5";
const SEND: &str =
    "M21 3 3 10.1a.65.65 0 0 0 .04 1.23L11 14l2.7 7.05a.68.68 0 0 0 1.26-.04L21 3ZM11 14 21 3";
const SAVED: &str = "M6 5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v16l-6-4-6 4Z";
const CHECK: &str = "M3 13l5 5L21 5";
const PIN: &str = "M14 3l7 7m-6-6-5 5-5 1 9 9 1-5 5-5M9 15l-6 6";

fn symbol(path: &str, color: Color, size: f32) -> svg::Svg<'static> {
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="{path}" fill="none" stroke="white" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    );
    svg(svg::Handle::from_memory(source.into_bytes()))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
}

fn icon_button(colors: Colors, path: &str, hint: &'static str, event: Event) -> View<'static> {
    let control = button(symbol(path, colors.sub, 20.0))
        .padding(8)
        .on_press(event)
        .style(move |_, status| button::Style {
            background: (status != button::Status::Active).then(|| colors.hover.into()),
            border: border::rounded(10),
            ..Default::default()
        });
    tooltip(
        control,
        text(hint).size(13).color(colors.fg),
        tooltip::Position::FollowCursor,
    )
    .gap(9)
    .padding(7)
    .style(move |_| surface(colors.field, 7.0))
    .into()
}

fn switches(app: &App, colors: Colors) -> View<'static> {
    let lang = app.prefs.language;
    let label = lang.pick("EN", "RU");
    let dark = app.prefs.dark;
    row![
        button(text(label).size(14).font(semibold()).center())
            .padding([8, 10])
            .on_press(Event::ToggleLanguage)
            .style(move |_, status| button::Style {
                background: (status != button::Status::Active).then(|| colors.hover.into()),
                text_color: colors.accent,
                border: border::rounded(9),
                ..Default::default()
            }),
        icon_button(
            colors,
            if dark { SUN } else { MOON },
            lang.pick("Сменить тему", "Change theme"),
            Event::ToggleTheme
        ),
    ]
    .align_y(Center)
    .spacing(3)
    .into()
}

#[cfg(test)]
mod tests;
