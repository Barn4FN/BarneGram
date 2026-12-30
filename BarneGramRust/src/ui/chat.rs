use super::*;
use crate::{
    config::Language,
    model::{self, Chat, Kind, MAX_TEXT, Post, Timeline},
    telegram::Problem,
};
use iced::{
    ContentFit, Shrink,
    alignment::Horizontal,
    padding,
    widget::{column, scrollable, stack},
};
use jiff::{Timestamp, tz::TimeZone};

const AVATARS: [Color; 7] = [
    color!(0x298cba),
    color!(0x8c65c9),
    color!(0xbc626e),
    color!(0x218b80),
    color!(0x5577c5),
    color!(0xb6783b),
    color!(0xae5185),
];

pub(super) fn screen(app: &App, c: Colors, width: f32) -> View<'_> {
    let lang = app.prefs.language;
    let narrow = width < 765.0;
    let rail = (width * 0.305).clamp(318.0, 390.0);
    let chat = app.inbox.active();
    let mut layout = row![].height(Fill).width(Fill);
    if !narrow || chat.is_none() {
        let sidebar = if narrow { Fill } else { rail.into() };
        layout = layout.push(
            container(list(app, c))
                .width(sidebar)
                .height(Fill)
                .style(move |_| surface(c.panel, 0.0)),
        );
        if !narrow {
            layout = layout.push(rule(c.line, true));
        }
    }
    if let Some(chat) = chat {
        layout = layout.push(conversation(
            app,
            c,
            chat,
            if narrow { width } else { width - rail },
            narrow,
        ));
    } else if !narrow {
        layout = layout.push(
            container(
                column![
                    image(app.logo.clone()).width(72).height(72),
                    text(lang.pick("Выберите чат", "Choose a chat"))
                        .size(22)
                        .font(semibold())
                        .color(c.fg),
                    text(lang.pick("Здесь появятся сообщения", "Your messages will appear here"))
                        .size(15)
                        .color(c.sub),
                ]
                .width(Shrink)
                .align_x(Center)
                .spacing(10),
            )
            .center(Fill),
        );
    }
    let mut page = column![layout];
    if app.confirm_exit {
        let enabled = !app.busy && !app.inbox.timelines.values().any(|t| t.sending);
        let controls = row![
            text(lang.pick("Выйти из Telegram?", "Sign out of Telegram?"))
                .size(14)
                .color(c.fg)
                .width(Fill),
            label_button(
                c,
                lang.pick("Отмена", "Cancel"),
                Some(Event::Dismiss),
                false,
                Shrink
            ),
            label_button(
                c,
                lang.pick("Выйти", "Sign out"),
                enabled.then_some(Event::ConfirmExit),
                true,
                Shrink
            )
        ]
        .align_y(Center)
        .spacing(8);
        page = page.push(
            container(controls)
                .width(Fill)
                .padding(10)
                .style(move |_| surface(c.panel, 0.0)),
        );
    } else if let Some(problem) = app.notice.or_else(|| {
        app.network
            .as_ref()
            .is_some_and(|net| !net.saved())
            .then_some(Problem::SessionNotSaved)
    }) {
        let mut notice = row![
            text(problem.message(lang))
                .size(14)
                .width(Fill)
                .color(c.error)
        ]
        .align_y(Center)
        .spacing(10);
        if problem == Problem::SessionNotSaved {
            notice = notice.push(label_button(
                c,
                lang.pick("Сохранить", "Save"),
                (!app.busy).then_some(Event::Remember),
                false,
                Shrink,
            ));
        } else {
            notice = notice.push(icon_button(
                c,
                CLOSE,
                lang.pick("Закрыть", "Dismiss"),
                Event::Dismiss,
            ));
        }
        page = page.push(
            container(notice)
                .width(Fill)
                .padding([8, 15])
                .style(move |_| surface(c.field, 0.0)),
        );
    }
    container(page)
        .width(Fill)
        .height(Fill)
        .style(move |_| surface(c.background, 0.0))
        .into()
}

fn bars() -> scrollable::Direction {
    scrollable::Direction::Vertical(
        scrollable::Scrollbar::new()
            .width(5)
            .scroller_width(5)
            .margin(1),
    )
}

fn list(app: &App, c: Colors) -> View<'_> {
    let lang = app.prefs.language;
    let inbox = &app.inbox;
    let title = row![
        image(app.logo.clone()).width(35).height(35),
        text("BarneGram").size(21).font(semibold()).color(c.fg),
        space().width(Fill),
        switches(app, c),
    ]
    .spacing(9)
    .align_y(Center);

    let mut query = row![
        field(c, lang.pick("Поиск по чатам", "Search chats"), &inbox.query)
            .on_input(Event::Search)
            .on_submit_maybe(
                inbox
                    .visible(lang)
                    .next()
                    .map(|chat| Event::Select(chat.id))
            )
    ]
    .align_y(Center);
    if !inbox.query.is_empty() {
        query = query.push(icon_button(
            c,
            CLOSE,
            lang.pick("Очистить", "Clear"),
            Event::Search(String::new()),
        ));
    }
    let unread_count = inbox.chats.iter().filter(|chat| chat.unread > 0).count();
    let tab = |label: String, unread: bool| {
        let selected = unread == inbox.unread_only;
        button(text(label).size(14).font(semibold()))
            .padding([7, 13])
            .on_press(Event::Filter(unread))
            .style(move |_, status| {
                let bg = if selected {
                    Some(c.accent.scale_alpha(0.16).into())
                } else if status == button::Status::Hovered {
                    Some(c.hover.into())
                } else {
                    None
                };
                button::Style {
                    background: bg,
                    text_color: if selected { c.accent } else { c.sub },
                    border: border::rounded(20),
                    ..Default::default()
                }
            })
    };
    let tabs = row![
        tab(lang.pick("Все чаты", "All chats").into(), false),
        tab(
            format!("{}  {unread_count}", lang.pick("Непрочитанные", "Unread")),
            true
        )
    ]
    .spacing(5)
    .align_y(Center);
    let head = container(column![title, query, tabs].spacing(13))
        .width(Fill)
        .padding(padding::top(17).left(16).right(16).bottom(12));

    let mut items = column![].spacing(3).padding([1, 8]).width(Fill);
    let mut visible = inbox.visible(lang).peekable();
    if visible.peek().is_none() {
        let hint = if inbox.refreshing {
            lang.pick("Загрузка…", "Loading…")
        } else if !inbox.query.is_empty() {
            lang.pick("Чатов не найдено", "No matches")
        } else if inbox.unread_only {
            lang.pick("Всё прочитано", "No unread chats")
        } else {
            lang.pick("Пока нет чатов", "No conversations yet")
        };
        items = items.push(
            container(text(hint).size(14).color(c.sub))
                .center_x(Fill)
                .padding(25),
        );
    }
    for chat in visible {
        items = items.push(dialog(app, c, chat));
    }
    let status = if app.network.is_none() {
        lang.pick("Демо без сети", "Offline demo")
    } else if inbox.refreshing {
        lang.pick("Обновление…", "Refreshing…")
    } else {
        lang.pick("Подключено", "Connected")
    };
    let dot = if app.network.is_none() {
        c.accent
    } else {
        color!(0x4ab79a)
    };
    let mut footer = row![
        container(space())
            .width(8)
            .height(8)
            .style(move |_| surface(dot, 4.0)),
        text(status).size(14).color(c.sub),
        space().width(Fill),
    ]
    .align_y(Center)
    .spacing(8);
    if app.network.is_some() {
        footer = footer.push(icon_button(
            c,
            REFRESH,
            lang.pick("Обновить", "Refresh"),
            Event::Refresh,
        ));
    }
    let exit = if app.network.is_some() {
        lang.pick("Выйти", "Sign out")
    } else {
        lang.pick("Выйти из демо", "Leave demo")
    };
    footer = footer.push(icon_button(c, EXIT, exit, Event::Exit));
    column![
        head,
        scrollable(items)
            .direction(bars())
            .id("chats")
            .width(Fill)
            .height(Fill),
        rule(c.line, false),
        container(footer).padding(padding::left(20).right(13).top(7).bottom(7))
    ]
    .into()
}

fn avatar(chat: &Chat, lang: Language, size: f32, c: Colors) -> View<'static> {
    let saved = chat.kind == Kind::Saved;
    let bg = if saved {
        c.primary
    } else {
        AVATARS[chat.id.unsigned_abs() as usize % AVATARS.len()]
    };
    let value: View<'static> = if saved {
        symbol(SAVED, Color::WHITE, size * 0.51).into()
    } else {
        text(model::initials(chat.title(lang)))
            .size(size * 0.36)
            .font(semibold())
            .color(Color::WHITE)
            .into()
    };
    container(value)
        .center(size)
        .style(move |_| surface(bg, size / 2.0))
        .into()
}

fn time(post: &Post) -> String {
    post.date
        .to_zoned(TimeZone::system())
        .strftime("%H:%M")
        .to_string()
}

fn dialog<'a>(app: &'a App, c: Colors, chat: &'a Chat) -> View<'a> {
    let lang = app.prefs.language;
    let selected = app.inbox.selected == Some(chat.id);
    let primary = if selected { Color::WHITE } else { c.fg };
    let muted = if selected { color!(0xd5ecfc) } else { c.sub };
    let last = chat.last.as_ref();
    let draft = app
        .inbox
        .timelines
        .get(&chat.id)
        .map(|t| t.draft.as_str())
        .unwrap_or_default();
    let preview = if !draft.trim().is_empty() && !selected {
        format!(
            "{} · {}",
            lang.pick("Черновик", "Draft"),
            model::compact(draft, 22)
        )
    } else if let Some(post) = last {
        let who = if post.outgoing && chat.kind != Kind::Saved {
            lang.pick("Вы: ", "You: ")
        } else {
            ""
        };
        format!("{who}{}", model::compact(post.body.text(lang), 28))
    } else {
        lang.pick("Нет сообщений", "No messages").into()
    };
    let top = row![
        container(
            text(model::compact(chat.title(lang), 20))
                .wrapping(text::Wrapping::None)
                .size(15.5)
                .font(semibold())
                .color(primary)
        )
        .clip(true)
        .width(Fill),
        text(last.map(time).unwrap_or_default())
            .size(12)
            .color(muted),
    ]
    .spacing(5)
    .align_y(Center);
    let mut bottom = row![
        container(
            text(preview)
                .wrapping(text::Wrapping::None)
                .size(14)
                .color(muted)
        )
        .width(Fill)
        .clip(true)
    ]
    .spacing(6)
    .align_y(Center);
    if chat.unread > 0 {
        let badge = if chat.unread > 999 {
            "999+".into()
        } else {
            chat.unread.to_string()
        };
        let bg = if selected { Color::WHITE } else { c.primary };
        let fg = if selected { c.primary } else { Color::WHITE };
        bottom = bottom.push(
            container(text(badge).font(semibold()).size(12).color(fg))
                .padding([2, 7])
                .style(move |_| surface(bg, 13.0)),
        );
    } else if chat.pinned {
        bottom = bottom.push(symbol(PIN, muted, 15.0));
    }
    let content = row![
        avatar(chat, lang, 48.0, c),
        column![top, bottom].width(Fill).spacing(5)
    ]
    .spacing(12)
    .align_y(Center);
    button(content)
        .padding([10, 11])
        .width(Fill)
        .on_press(Event::Select(chat.id))
        .style(move |_, status| {
            let bg = if selected {
                c.active
            } else if status == button::Status::Hovered {
                c.hover
            } else {
                c.panel
            };
            button::Style {
                background: Some(bg.into()),
                border: border::rounded(13),
                ..Default::default()
            }
        })
        .into()
}

fn conversation<'a>(app: &'a App, c: Colors, chat: &'a Chat, width: f32, narrow: bool) -> View<'a> {
    let lang = app.prefs.language;
    let timeline = &app.inbox.timelines[&chat.id];
    let mut header = row![].align_y(Center).spacing(11);
    if narrow {
        header = header.push(icon_button(
            c,
            BACK,
            lang.pick("Назад", "Back"),
            Event::Back,
        ));
    }
    let kind = if app.network.is_none() {
        format!("{} · {}", chat.kind.label(lang), lang.pick("Демо", "Demo"))
    } else {
        chat.kind.label(lang).to_owned()
    };
    header = header.push(avatar(chat, lang, 42.0, c)).push(
        column![
            container(
                text(chat.title(lang))
                    .size(17)
                    .font(semibold())
                    .color(c.fg)
                    .wrapping(text::Wrapping::None)
            )
            .width(Fill)
            .clip(true),
            text(kind).size(13).color(c.sub),
        ]
        .spacing(3)
        .width(Fill),
    );
    if app.network.is_some() {
        if chat.unread > 0 {
            header = header.push(icon_button(
                c,
                CHECK,
                lang.pick("Отметить прочитанным", "Mark as read"),
                Event::Read,
            ));
        }
        header = header.push(icon_button(
            c,
            REFRESH,
            lang.pick("Обновить", "Refresh"),
            Event::Refresh,
        ));
    }
    let header = container(header)
        .width(Fill)
        .padding([13, 19])
        .style(move |_| surface(c.panel, 0.0));

    let mut messages = column![]
        .width(Fill)
        .spacing(8)
        .padding([18, if narrow { 14 } else { 28 }]);
    if timeline.earlier {
        messages = messages.push(
            container(label_button(
                c,
                lang.pick("Загрузить ещё", "Show earlier messages"),
                (!timeline.loading).then_some(Event::Earlier),
                false,
                Shrink,
            ))
            .center_x(Fill),
        );
    }
    if timeline.posts.is_empty() {
        let hint = if timeline.loading {
            lang.pick("Загрузка…", "Loading…")
        } else {
            lang.pick("Нет сообщений", "No messages yet")
        };
        messages = messages.push(
            container(text(hint).color(c.sub).size(14))
                .padding(18)
                .center_x(Fill),
        );
    }
    let zone = TimeZone::system();
    let today = Timestamp::now().to_zoned(zone.clone()).date();
    let mut day = None;
    for post in &timeline.posts {
        let date = post.date.to_zoned(zone.clone()).date();
        if day != Some(date) {
            day = Some(date);
            let name = if date == today {
                lang.pick("Сегодня", "Today").to_owned()
            } else if today.yesterday().ok() == Some(date) {
                lang.pick("Вчера", "Yesterday").to_owned()
            } else {
                date.strftime("%d.%m.%Y").to_string()
            };
            let date = container(text(name).size(13).color(c.sub).font(semibold()))
                .padding([5, 13])
                .style(move |_| surface(c.panel, 18.0));
            messages = messages.push(container(date).center_x(Fill).padding([4, 0]));
        }
        messages = messages.push(bubble(c, lang, post, chat.kind, width));
    }
    let history = scrollable(messages)
        .direction(bars())
        .id("history")
        .width(Fill)
        .height(Fill)
        .anchor_bottom();
    let paper = svg(svg::Handle::from_memory(
        &include_bytes!("../../assets/pattern.svg")[..],
    ))
    .width(Fill)
    .height(Fill)
    .content_fit(ContentFit::Cover)
    .style(move |_, _| svg::Style {
        color: Some(c.accent),
    })
    .opacity(if app.prefs.dark { 0.071_f32 } else { 0.115_f32 });
    let body = stack![paper, history].width(Fill).height(Fill).clip(true);
    let footer: View<'a> = if chat.allows_text() {
        composer(c, lang, chat, timeline)
    } else {
        container(
            text(lang.pick("Канал доступен для чтения", "Read-only channel"))
                .size(15)
                .color(c.sub),
        )
        .center_x(Fill)
        .padding(10)
        .into()
    };
    let footer = container(footer)
        .padding([13, 18])
        .width(Fill)
        .style(move |_| surface(c.panel, 0.0));
    column![
        header,
        rule(c.line, false),
        body,
        rule(c.line, false),
        footer
    ]
    .width(Fill)
    .height(Fill)
    .into()
}

fn bubble(c: Colors, lang: Language, post: &Post, kind: Kind, width: f32) -> View<'_> {
    let outgoing = post.outgoing;
    let bg = if outgoing { c.sent } else { c.received };
    let side = if outgoing {
        Horizontal::Right
    } else {
        Horizontal::Left
    };
    let mut content = column![].spacing(3);
    if !outgoing
        && kind == Kind::Group
        && let Some(sender) = &post.sender
    {
        content = content.push(text(sender).size(13).font(semibold()).color(c.accent));
    }
    let muted = if outgoing && c.fg.r > 0.8 {
        color!(0xb5dcf4)
    } else {
        c.sub
    };
    let mut stamp = row![text(time(post)).size(11.5).color(muted)]
        .align_y(Center)
        .spacing(4);
    if outgoing {
        stamp = stamp.push(symbol(CHECK, muted, 14.0))
    }
    let body = text(post.body.text(lang))
        .wrapping(text::Wrapping::WordOrGlyph)
        .size(15.5)
        .color(c.fg)
        .line_height(1.33);
    content = content.push(body);
    let bubble = container(
        column![content, stamp]
            .align_x(Horizontal::Right)
            .spacing(2),
    )
    .padding(padding::left(14).right(14).top(9).bottom(6))
    .max_width((width * 0.73).min(580.0))
    .style(move |_| {
        let curve = if outgoing {
            border::radius(16).bottom_right(4)
        } else {
            border::radius(16).bottom_left(4)
        };
        surface(bg, 16.0).border(border::rounded(curve))
    });
    container(bubble).width(Fill).align_x(side).into()
}

fn composer<'a>(c: Colors, lang: Language, chat: &'a Chat, timeline: &'a Timeline) -> View<'a> {
    let id = chat.id;
    let send = timeline.can_send().then_some(Event::Send(id));
    let hint = if timeline.sending {
        lang.pick("Отправка…", "Sending…")
    } else {
        lang.pick("Написать сообщение…", "Write a message…")
    };
    let draft = field(c, hint, &timeline.draft)
        .id("draft")
        .on_input_maybe((!timeline.sending).then_some(move |value| Event::Draft(id, value)))
        .on_submit_maybe(send.clone());
    let send_button = button(symbol(
        SEND,
        if send.is_some() { Color::WHITE } else { c.sub },
        22.0,
    ))
    .padding(11)
    .on_press_maybe(send)
    .style(move |_, status| {
        let bg = match status {
            button::Status::Hovered => color!(0x32a4e4),
            button::Status::Disabled => c.field,
            _ => c.primary,
        };
        button::Style {
            background: Some(bg.into()),
            border: border::rounded(24),
            ..Default::default()
        }
    });
    let count = timeline.draft.chars().count();
    let mut row = row![draft].align_y(Center).spacing(12);
    if count > MAX_TEXT - 120 {
        row = row.push(
            text(format!("{count}/{MAX_TEXT}"))
                .size(12)
                .color(if count > MAX_TEXT { c.error } else { c.sub }),
        );
    }
    row.push(send_button).into()
}
