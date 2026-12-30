use super::*;
use iced::widget::{column, scrollable};
use iced::{alignment::Horizontal, padding};

pub(super) fn screen(app: &App, c: Colors) -> View<'_> {
    let lang = app.prefs.language;
    let (title, hint) = match app.stage {
        Stage::Welcome => ("BarneGram", lang.pick(
            "Общайтесь в Telegram с компьютера или попробуйте демо без подключения к сети.",
            "Chat on Telegram from your desktop or try an offline demo.")),
        Stage::Setup => (lang.pick("Подключение", "Connect to Telegram"), lang.pick(
            "Введите данные приложения с my.telegram.org. Они нужны для подключения к Telegram.",
            "Enter your application details from my.telegram.org to connect to Telegram.")),
        Stage::Phone => (lang.pick("Номер телефона", "Your phone number"), lang.pick(
            "Введите номер, привязанный к Telegram, вместе с кодом страны.",
            "Enter the phone number linked to Telegram, including the country code.")),
        Stage::Code => (lang.pick("Код входа", "Login code"), lang.pick(
            "Введите код входа, который отправил Telegram.",
            "Enter the login code sent by Telegram.")),
        Stage::Password => (lang.pick("Облачный пароль", "Two-step verification"), lang.pick(
            "У вашего аккаунта включена двухэтапная аутентификация.",
            "Your account is protected by a two-step verification password.")),
        Stage::Chats => unreachable!(),
    };
    let first = app.stage == Stage::Welcome;
    let logo_size = if first { 98 } else { 54 };
    let mut form = column![
        image(app.logo.clone()).width(logo_size).height(logo_size),
        text(title)
            .size(if first { 28 } else { 24 })
            .font(semibold())
            .color(c.fg),
        text(hint)
            .size(15)
            .line_height(1.42)
            .width(Fill)
            .align_x(Center)
            .color(c.sub),
        space().height(4),
    ]
    .spacing(if first { 13 } else { 9 })
    .width(Fill)
    .align_x(Center);
    match app.stage {
        Stage::Welcome => {
            let text = if app.busy {
                lang.pick("Подключение…", "Connecting…")
            } else {
                lang.pick("Войти в Telegram", "Sign in to Telegram")
            };
            form = form
                .push(label_button(
                    c,
                    text,
                    (!app.busy).then_some(Event::Connect),
                    true,
                    Fill,
                ))
                .push(label_button(
                    c,
                    lang.pick("Открыть демо", "Explore demo"),
                    (!app.busy).then_some(Event::Demo),
                    false,
                    Fill,
                ));
        }
        Stage::Setup => {
            form = form
                .push(
                    field(c, "API ID", &app.api_id)
                        .id("api-id")
                        .on_input_maybe((!app.busy).then_some(Event::ApiId)),
                )
                .push(
                    field(c, "API Hash", &app.api_hash)
                        .secure(true)
                        .id("api-hash")
                        .on_input_maybe((!app.busy).then_some(Event::ApiHash))
                        .on_submit_maybe((!app.busy).then_some(Event::Connect)),
                )
                .push(label_button(
                    c,
                    lang.pick("Продолжить", "Continue"),
                    (!app.busy && !app.api_id.is_empty() && !app.api_hash.is_empty())
                        .then_some(Event::Connect),
                    true,
                    Fill,
                ));
        }
        Stage::Phone | Stage::Code | Stage::Password => {
            let (placeholder, action) = match app.stage {
                Stage::Phone => ("+1 202 555 0115", lang.pick("Получить код", "Request code")),
                Stage::Code => (
                    lang.pick("Код из Telegram", "Telegram code"),
                    lang.pick("Далее", "Next"),
                ),
                _ => (
                    lang.pick("Пароль", "Password"),
                    lang.pick("Войти", "Sign in"),
                ),
            };
            let enabled = !app.busy && !app.login.is_empty();
            form = form
                .push(
                    field(c, placeholder, &app.login)
                        .id("login")
                        .secure(app.stage != Stage::Phone)
                        .on_input_maybe((!app.busy).then_some(Event::Login))
                        .on_submit_maybe(enabled.then_some(Event::SubmitLogin)),
                )
                .push(label_button(
                    c,
                    if app.busy {
                        lang.pick("Подождите…", "Please wait…")
                    } else {
                        action
                    },
                    enabled.then_some(Event::SubmitLogin),
                    true,
                    Fill,
                ));
        }
        Stage::Chats => unreachable!(),
    }
    if let Some(problem) = app.notice {
        form = form.push(
            text(problem.message(lang))
                .size(14)
                .color(c.error)
                .width(Fill)
                .align_x(Center),
        );
    }
    if app.stage != Stage::Welcome {
        form = form.push(label_button(
            c,
            lang.pick("Назад", "Back"),
            (!app.busy).then_some(Event::Back),
            false,
            Fill,
        ));
    }
    let card = container(form)
        .padding(if first { [32, 34] } else { [16, 24] })
        .max_width(406)
        .width(Fill)
        .style(move |_| container::Style {
            border: border::rounded(24).color(c.line).width(1),
            ..surface(c.panel, 24.0)
        });
    let content = column![
        container(switches(app, c))
            .width(Fill)
            .align_x(Horizontal::Right),
        container(scrollable(container(card).center_x(Fill))).center(Fill),
        container(
            text(concat!("BarneGram Rust  ·  ", env!("CARGO_PKG_VERSION")))
                .size(13)
                .color(c.sub)
        )
        .padding(padding::top(14).bottom(10))
        .center_x(Fill),
    ]
    .width(Fill)
    .height(Fill)
    .padding(18)
    .spacing(10);
    container(content)
        .width(Fill)
        .height(Fill)
        .style(move |_| surface(c.background, 0.0))
        .into()
}
