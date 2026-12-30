use crate::{
    config::Language,
    model::{Body, Chat, Inbox, Kind, Post, Timeline},
};
use jiff::Timestamp;

pub fn inbox(language: Language) -> Inbox {
    let pick = |ru: &'static str, en: &'static str| language.pick(ru, en);
    let mut inbox = Inbox::default();
    let now = Timestamp::now().as_second();
    let mut add = |name: &str, kind: Kind, unread: u32, messages: &[(i64, bool, &str, &str)]| {
        let id = inbox.chats.len() as i64 + 1;
        let posts: Vec<Post> = messages
            .iter()
            .enumerate()
            .map(|(index, (minutes, outgoing, sender, content))| Post {
                id: index as i32 + 1,
                date: Timestamp::from_second(now - minutes * 60).unwrap_or(Timestamp::UNIX_EPOCH),
                outgoing: *outgoing,
                sender: (!sender.is_empty()).then(|| sender.to_string()),
                body: Body::Text(content.to_string()),
            })
            .collect();
        inbox.chats.push(Chat {
            id,
            peer: None,
            name: name.into(),
            kind,
            unread,
            pinned: kind == Kind::Saved,
            last: posts.last().cloned(),
        });
        inbox.timelines.insert(
            id,
            Timeline {
                posts,
                ..Default::default()
            },
        );
    };
    add(
        "",
        Kind::Saved,
        0,
        &[
            (
                181,
                true,
                "",
                pick("Купить билеты на поезд", "Book the train tickets"),
            ),
            (
                112,
                true,
                "",
                pick(
                    "Взять камеру и запасную батарею",
                    "Pack the camera and a spare battery",
                ),
            ),
        ],
    );
    add(
        pick("Лера Соколова", "Lera Sokolova"),
        Kind::User,
        0,
        &[
            (
                62,
                false,
                "",
                pick(
                    "Привет! В субботу всё в силе?",
                    "Hey! Are we still on for Saturday?",
                ),
            ),
            (
                58,
                true,
                "",
                pick("Да, я за. Куда поедем?", "Yes, I’m in. Where are we going?"),
            ),
            (
                49,
                false,
                "",
                pick(
                    "Я тут нашла тропу вдоль озера. Всего шесть километров, а на полпути есть маленький маяк.",
                    "I found a trail along the lake. It’s only six kilometres and there’s a little lighthouse halfway through.",
                ),
            ),
            (
                43,
                true,
                "",
                pick(
                    "Отлично! Давай заедем за кофе по дороге.",
                    "Great! Let’s stop for coffee on the way.",
                ),
            ),
            (
                35,
                false,
                "",
                pick(
                    "Тогда встречаемся у вокзала к девяти?",
                    "Shall we meet at the station at nine?",
                ),
            ),
            (
                18,
                true,
                "",
                pick(
                    "Договорились. Возьму фотоаппарат.",
                    "Deal. I’ll bring my camera.",
                ),
            ),
            (
                3,
                false,
                "",
                pick("Супер, до субботы!", "Perfect, see you Saturday!"),
            ),
        ],
    );
    let max = pick("Макс", "Max");
    let alex = pick("Саша", "Alex");
    add(
        pick("Планы на выходные", "Weekend plans"),
        Kind::Group,
        3,
        &[
            (
                40,
                false,
                alex,
                pick("Кто ещё с нами?", "Anyone else coming?"),
            ),
            (
                32,
                false,
                max,
                pick("Буду с велосипедом", "I’ll bring my bike"),
            ),
            (
                12,
                false,
                alex,
                pick("Маршрут уже в закрепе", "The route is pinned"),
            ),
        ],
    );
    add(
        pick("Никита Волков", "Nikita Volkov"),
        Kind::User,
        0,
        &[
            (
                28,
                false,
                "",
                pick("Успел посмотреть макет?", "Did you see the design?"),
            ),
            (
                21,
                true,
                "",
                pick(
                    "Да, вечером пришлю правки",
                    "Yes, I’ll send my notes tonight",
                ),
            ),
        ],
    );
    add(
        pick("Город в кадре", "Through the lens"),
        Kind::Channel,
        1,
        &[(
            65,
            false,
            "",
            pick(
                "Выставка «Свет на воде» открывается 14 мая. Вход свободный.",
                "The Light on Water exhibition opens on 14 May. Admission is free.",
            ),
        )],
    );
    add(
        pick("Книжный клуб", "Book club"),
        Kind::Group,
        0,
        &[
            (
                122,
                false,
                alex,
                pick(
                    "Что читаем в этом месяце?",
                    "What’s next on our reading list?",
                ),
            ),
            (
                87,
                false,
                max,
                pick("Я за рассказы Чехова", "I vote for Chekhov’s short stories"),
            ),
        ],
    );
    add(
        pick("Алиса Лебедева", "Alice Lebedeva"),
        Kind::User,
        0,
        &[(
            248,
            false,
            "",
            pick("Спасибо за фотографии!", "Thanks for the photos!"),
        )],
    );
    inbox.select(2);
    inbox
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_dialogs_have_no_real_peers() {
        let mut inbox = inbox(Language::Ru);
        assert!(inbox.chats.iter().all(|chat| chat.peer.is_none()));
        inbox.query = "лЕрА".into();
        assert_eq!(inbox.visible(Language::Ru).count(), 1);
        inbox.query = "маршрут".into();
        assert_eq!(inbox.visible(Language::Ru).next().unwrap().id, 3);
        inbox.query.clear();
        inbox.unread_only = true;
        assert_eq!(inbox.visible(Language::Ru).count(), 2);
        assert!(inbox.select(3));
        assert_eq!(inbox.visible(Language::Ru).count(), 1);
        assert!(!inbox.select(777));
        assert_eq!(inbox.selected, Some(3));
    }
}
