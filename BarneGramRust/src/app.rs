use crate::{
    config::{Api, Preferences},
    demo,
    model::{Body, Chat, ChatId, Inbox, Post},
    telegram::{Problem, Stage, Telegram},
};
use iced::{Subscription, Task, keyboard, widget::operation};
use jiff::Timestamp;
use std::{
    fmt,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

pub struct App {
    pub prefs: Preferences,
    pub stage: Stage,
    pub network: Option<Telegram>,
    pub inbox: Inbox,
    pub busy: bool,
    pub confirm_exit: bool,
    pub notice: Option<Problem>,
    pub login: Zeroizing<String>,
    pub api_id: String,
    pub api_hash: Zeroizing<String>,
    pub logo: iced::widget::image::Handle,
    epoch: u64,
    next_refresh: Instant,
    retry_after: Option<Instant>,
}

#[derive(Clone)]
pub enum Event {
    Connect,
    ApiId(String),
    ApiHash(String),
    Login(String),
    SubmitLogin,
    Demo,
    ToggleLanguage,
    ToggleTheme,
    Dismiss,
    Search(String),
    Filter(bool),
    Select(ChatId),
    Back,
    Draft(ChatId, String),
    Send(ChatId),
    Earlier,
    Refresh,
    Read,
    Remember,
    Exit,
    ConfirmExit,
    Tick(Instant),
    Response(u64, Response),
}

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Event")
            .field(&std::mem::discriminant(self))
            .finish()
    }
}

#[derive(Clone)]
pub enum Response {
    Opened(Result<(Telegram, Stage), Problem>),
    Login(Result<Stage, Problem>),
    Chats(Result<Vec<Chat>, Problem>),
    History(ChatId, bool, u64, Result<Vec<Post>, Problem>),
    Sent(ChatId, Result<Post, Problem>),
    Read(ChatId, Result<(), Problem>),
    Remembered(Result<(), Problem>),
    Logout(Result<(), Problem>),
}

fn bottom() -> Task<Event> {
    operation::snap_to("history", operation::RelativeOffset::START)
}

impl App {
    pub fn new(prefs: Preferences, offline: bool) -> Self {
        Self {
            prefs,
            stage: if offline {
                Stage::Chats
            } else {
                Stage::Welcome
            },
            network: None,
            inbox: if offline {
                demo::inbox(prefs.language)
            } else {
                Inbox::default()
            },
            busy: false,
            confirm_exit: false,
            notice: None,
            login: Zeroizing::default(),
            api_id: String::new(),
            api_hash: Zeroizing::default(),
            logo: iced::widget::image::Handle::from_bytes(crate::LOGO),
            epoch: 0,
            next_refresh: Instant::now(),
            retry_after: None,
        }
    }

    pub fn subscription(&self) -> Subscription<Event> {
        let keys = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            } => Some(Event::Back),
            _ => None,
        });
        if self.network.is_some() && self.stage == Stage::Chats {
            Subscription::batch([
                keys,
                iced::time::every(Duration::from_secs(4)).map(Event::Tick),
            ])
        } else {
            keys
        }
    }

    fn task(&self, work: impl Future<Output = Response> + Send + 'static) -> Task<Event> {
        let epoch = self.epoch;
        Task::perform(work, move |result| Event::Response(epoch, result))
    }

    fn reset(&mut self, offline: bool) {
        let epoch = self.epoch + 1;
        *self = Self::new(self.prefs, offline);
        self.epoch = epoch;
    }

    fn problem(&mut self, problem: Problem) {
        match problem {
            Problem::Expired | Problem::SessionNotRemoved => self.reset(false),
            Problem::Wait(seconds) => {
                self.retry_after = Instant::now().checked_add(Duration::from_secs(seconds.into()));
            }
            _ => {}
        }
        self.notice = Some(problem);
    }

    fn can_request(&mut self) -> bool {
        if let Some(deadline) = self.retry_after {
            if let Some(wait) = deadline.checked_duration_since(Instant::now()) {
                self.notice = Some(Problem::Wait(wait.as_secs() as u32 + 1));
                return false;
            }
            self.retry_after = None;
        }
        true
    }

    fn connect(&mut self) -> Task<Event> {
        let api = match self.stage {
            Stage::Setup => Api::parse(self.api_id.trim(), self.api_hash.trim().to_owned()),
            Stage::Welcome => Api::load(),
            _ => return Task::none(),
        };
        let Some(api) = api else {
            if self.stage == Stage::Setup {
                self.problem(Problem::MissingApi);
            }
            self.stage = Stage::Setup;
            return operation::focus("api-id");
        };
        self.api_hash = Zeroizing::default();
        self.api_id.clear();
        self.busy = true;
        self.notice = None;
        let lang = self.prefs.language;
        self.task(async move { Response::Opened(Telegram::open(api, lang).await) })
    }

    fn logged_in(&mut self, stage: Stage) -> Task<Event> {
        self.stage = stage;
        self.busy = false;
        self.login = Zeroizing::default();
        self.notice = None;
        if stage == Stage::Chats {
            self.refresh()
        } else {
            operation::focus("login")
        }
    }

    fn refresh(&mut self) -> Task<Event> {
        let Some(net) = self.network.clone() else {
            return Task::none();
        };
        if self.inbox.refreshing || self.busy || !self.can_request() {
            return Task::none();
        }
        self.next_refresh = Instant::now() + Duration::from_secs(60);
        self.inbox.refreshing = true;
        Task::batch([
            self.task(async move { Response::Chats(net.chats().await) }),
            self.history(false),
        ])
    }

    fn history(&mut self, older: bool) -> Task<Event> {
        let Some(net) = self.network.clone() else {
            return Task::none();
        };
        if !self.can_request() {
            return Task::none();
        }
        let Some((id, peer)) = self
            .inbox
            .active()
            .and_then(|chat| Some((chat.id, chat.peer?)))
        else {
            return Task::none();
        };
        let timeline = self.inbox.timelines.entry(id).or_default();
        if timeline.loading || (older && !timeline.earlier) {
            return Task::none();
        }
        let before = if older {
            timeline.posts.first().map(|p| p.id)
        } else {
            None
        };
        let revision = timeline.revision;
        timeline.loading = true;
        self.task(
            async move { Response::History(id, older, revision, net.history(peer, before).await) },
        )
    }

    fn send(&mut self, id: ChatId) -> Task<Event> {
        let Some(chat) = self.inbox.active() else {
            return Task::none();
        };
        if chat.id != id || !chat.allows_text() {
            return Task::none();
        }
        let peer = chat.peer;
        let Some(t) = self.inbox.timelines.get_mut(&id) else {
            return Task::none();
        };
        if !t.can_send() {
            return Task::none();
        }
        self.notice = None;
        let draft = t.draft.clone();
        match (self.network.clone(), peer) {
            (Some(net), Some(peer)) => {
                t.sending = true;
                self.task(async move { Response::Sent(id, net.send(peer, draft).await) })
            }
            (None, None) => {
                let next_id = t.posts.last().map_or(1, |p| p.id + 1);
                self.inbox.sent(
                    id,
                    Post {
                        id: next_id,
                        body: Body::Text(draft),
                        date: Timestamp::now(),
                        sender: None,
                        outgoing: true,
                    },
                );
                Task::batch([bottom(), operation::focus("draft")])
            }
            _ => Task::none(),
        }
    }

    fn response(&mut self, response: Response) -> Task<Event> {
        match response {
            Response::Opened(result) => {
                self.busy = false;
                match result {
                    Ok((net, stage)) => {
                        self.network = Some(net);
                        return self.logged_in(stage);
                    }
                    Err(error) => self.problem(error),
                }
            }
            Response::Login(result) => {
                self.busy = false;
                match result {
                    Ok(stage) => return self.logged_in(stage),
                    Err(error) => {
                        if self.stage == Stage::Password && error != Problem::InvalidPassword {
                            self.stage = Stage::Phone;
                        }
                        self.problem(error);
                        return operation::focus("login");
                    }
                }
            }
            Response::Chats(result) => {
                self.inbox.refreshing = false;
                match result {
                    Ok(chats) => self.inbox.replace_chats(chats),
                    Err(error) => self.problem(error),
                }
            }
            Response::History(id, older, revision, result) => {
                if let Some(t) = self.inbox.timelines.get_mut(&id) {
                    t.loading = false;
                    match result {
                        Ok(posts) => t.merge(posts, older, revision),
                        Err(error) => self.problem(error),
                    }
                }
            }
            Response::Sent(id, result) => match result {
                Ok(post) => {
                    self.inbox.sent(id, post);
                    if self.inbox.selected == Some(id) {
                        return Task::batch([bottom(), operation::focus("draft")]);
                    }
                }
                Err(error) => {
                    if let Some(t) = self.inbox.timelines.get_mut(&id) {
                        t.sending = false;
                    }
                    self.problem(error);
                }
            },
            Response::Read(id, result) => match result {
                Ok(()) => {
                    if let Some(chat) = self.inbox.chats.iter_mut().find(|c| c.id == id) {
                        chat.unread = 0;
                    }
                }
                Err(error) => self.problem(error),
            },
            Response::Remembered(result) => {
                self.busy = false;
                self.notice = result.err();
            }
            Response::Logout(result) => {
                self.busy = false;
                self.confirm_exit = false;
                match result {
                    Ok(()) => self.reset(false),
                    Err(error) => self.problem(error),
                }
            }
        }
        Task::none()
    }

    pub fn update(&mut self, event: Event) -> Task<Event> {
        match event {
            Event::Response(epoch, reply) => {
                if epoch == self.epoch {
                    return self.response(reply);
                }
            }
            _ if self.busy => {}
            Event::Connect if self.can_request() => return self.connect(),
            Event::ApiId(value) => self.api_id = value,
            Event::ApiHash(value) => self.api_hash = Zeroizing::new(value),
            Event::Login(value) => self.login = Zeroizing::new(value),
            Event::SubmitLogin if !self.login.is_empty() && self.can_request() => {
                if let Some(net) = self.network.clone() {
                    let input = std::mem::take(&mut self.login);
                    self.busy = true;
                    self.notice = None;
                    return self
                        .task(async move { Response::Login(net.authenticate(input).await) });
                }
            }
            Event::Demo if self.stage == Stage::Welcome => self.reset(true),
            Event::ToggleLanguage | Event::ToggleTheme => {
                if matches!(event, Event::ToggleLanguage) {
                    self.prefs.language = self.prefs.language.switch();
                } else {
                    self.prefs.dark = !self.prefs.dark;
                }
                if self.prefs.save().is_err() {
                    self.problem(Problem::Preferences);
                }
            }
            Event::Dismiss => {
                self.notice = None;
                self.confirm_exit = false;
            }
            Event::Back => {
                if self.confirm_exit {
                    self.confirm_exit = false;
                } else if self.stage == Stage::Chats {
                    self.inbox.selected = None;
                } else {
                    self.reset(false);
                }
            }
            Event::Search(value) => {
                self.inbox.query = value;
                return operation::snap_to("chats", operation::RelativeOffset::START);
            }
            Event::Filter(unread_only) => {
                self.inbox.unread_only = unread_only;
                return operation::snap_to("chats", operation::RelativeOffset::START);
            }
            Event::Select(id) => {
                if self.inbox.select(id) {
                    return Task::batch([bottom(), operation::focus("draft"), self.history(false)]);
                }
            }
            Event::Draft(id, value) if self.inbox.selected == Some(id) => {
                if let Some(t) = self.inbox.timelines.get_mut(&id)
                    && !t.sending
                {
                    t.draft = value;
                }
            }
            Event::Send(id) if self.can_request() && !self.confirm_exit => return self.send(id),
            Event::Earlier if self.can_request() => return self.history(true),
            Event::Remember => {
                if let Some(net) = self.network.clone() {
                    self.busy = true;
                    return self.task(async move { Response::Remembered(net.remember().await) });
                }
            }
            Event::Tick(now) if !self.inbox.refreshing && !self.confirm_exit => {
                if now >= self.next_refresh
                    || self.network.as_ref().is_some_and(Telegram::has_changes)
                {
                    return self.refresh();
                }
            }
            Event::Refresh => {
                self.notice = None;
                return self.refresh();
            }
            Event::Read if self.can_request() => {
                if let (Some(net), Some(chat)) = (self.network.clone(), self.inbox.active())
                    && let Some(peer) = chat.peer
                {
                    let id = chat.id;
                    return self.task(async move { Response::Read(id, net.mark_read(peer).await) });
                }
            }
            Event::Exit => {
                if self.network.is_none() {
                    self.reset(false);
                } else {
                    self.confirm_exit = true;
                }
            }
            Event::ConfirmExit if self.confirm_exit => {
                if let Some(net) = self.network.clone() {
                    self.busy = true;
                    return self.task(async move { Response::Logout(net.logout().await) });
                }
            }
            _ => {}
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Language;

    fn demo_app() -> App {
        App::new(
            Preferences {
                language: Language::Ru,
                dark: true,
            },
            true,
        )
    }

    fn act(app: &mut App, event: Event) {
        let _ = app.update(event);
    }

    #[test]
    fn flood_wait_keeps_drafts_and_expires() {
        let mut app = demo_app();
        act(&mut app, Event::Draft(2, "пример".into()));
        app.problem(Problem::Wait(30));
        act(&mut app, Event::Send(2));
        assert_eq!(app.inbox.timelines[&2].draft, "пример");
        app.retry_after = Some(Instant::now() - Duration::from_secs(1));
        act(&mut app, Event::Send(2));
        assert!(app.inbox.timelines[&2].draft.is_empty());
        assert!(app.retry_after.is_none());
    }

    #[test]
    fn drafts_belong_to_their_chats_and_outdated_send_is_ignored() {
        let mut app = demo_app();
        act(&mut app, Event::Draft(2, "пример".into()));
        act(&mut app, Event::Select(3));
        act(&mut app, Event::Draft(3, "другой".into()));
        act(&mut app, Event::Send(2));
        assert_eq!(app.inbox.timelines[&2].draft, "пример");
        act(&mut app, Event::Select(2));
        act(&mut app, Event::Send(2));
        let sent = app.inbox.active().unwrap().last.as_ref().unwrap();
        assert_eq!(sent.body.text(Language::Ru), "пример");
        assert!(app.inbox.timelines[&2].draft.is_empty());
        assert_eq!(app.inbox.timelines[&3].draft, "другой");
        assert_eq!(app.inbox.chats[0].kind, crate::model::Kind::Saved);
    }

    #[test]
    fn failed_send_keeps_draft_when_another_chat_is_open() {
        let mut app = demo_app();
        act(&mut app, Event::Draft(2, "hello".into()));
        app.inbox.timelines.get_mut(&2).unwrap().sending = true;
        act(&mut app, Event::Select(4));
        act(
            &mut app,
            Event::Response(0, Response::Sent(2, Err(Problem::NoAccess))),
        );
        assert_eq!(app.inbox.selected, Some(4));
        assert_eq!(app.inbox.timelines[&2].draft, "hello");
        assert!(app.inbox.timelines[&2].can_send());
    }

    #[test]
    fn late_reply_after_exit_cannot_change_new_session() {
        let mut app = demo_app();
        act(&mut app, Event::Exit);
        act(&mut app, Event::Demo);
        act(
            &mut app,
            Event::Response(0, Response::Chats(Err(Problem::Expired))),
        );
        assert_eq!(app.stage, Stage::Chats);
        assert!(app.notice.is_none());
    }

    #[test]
    fn readonly_chats_and_duplicate_sends_are_blocked() {
        let mut app = demo_app();
        let initial = app.inbox.timelines[&2].posts.len();
        act(&mut app, Event::Draft(2, "hello".into()));
        act(&mut app, Event::Send(2));
        act(&mut app, Event::Send(2));
        assert_eq!(app.inbox.timelines[&2].posts.len(), initial + 1);
        act(&mut app, Event::Select(5));
        act(&mut app, Event::Draft(5, "cannot send".into()));
        act(&mut app, Event::Send(5));
        assert_eq!(app.inbox.timelines[&5].posts.len(), 1);
    }

    #[test]
    fn private_fields_are_missing_from_debug_output() {
        for event in [
            Event::ApiHash("private".into()),
            Event::Login("private".into()),
            Event::Draft(1, "private".into()),
        ] {
            assert!(!format!("{event:?}").contains("private"));
        }
    }
}
