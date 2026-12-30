use crate::config::Language;
use grammers_client::session::types::PeerRef;
use jiff::Timestamp;
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

pub type ChatId = i64;
pub const HISTORY_SIZE: usize = 50;
pub const MAX_TEXT: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Saved,
    User,
    Group,
    Channel,
}

impl Kind {
    pub fn label(self, language: Language) -> &'static str {
        match self {
            Self::Saved => language.pick("Избранное", "Saved Messages"),
            Self::User => language.pick("Личный чат", "Private chat"),
            Self::Group => language.pick("Группа", "Group"),
            Self::Channel => language.pick("Канал", "Channel"),
        }
    }
}

#[derive(Clone)]
pub enum Body {
    Text(String),
    Attachment,
    Service,
}

impl Body {
    pub fn text(&self, language: Language) -> &str {
        match self {
            Self::Text(value) => value,
            Self::Attachment => language.pick("Вложение", "Attachment"),
            Self::Service => language.pick("Служебное сообщение", "Service message"),
        }
    }
}

#[derive(Clone)]
pub struct Post {
    pub id: i32,
    pub date: Timestamp,
    pub sender: Option<String>,
    pub outgoing: bool,
    pub body: Body,
}

#[derive(Clone)]
pub struct Chat {
    pub id: ChatId,
    pub peer: Option<PeerRef>,
    pub name: String,
    pub kind: Kind,
    pub unread: u32,
    pub pinned: bool,
    pub last: Option<Post>,
}

impl Chat {
    pub fn title(&self, language: Language) -> &str {
        if self.kind == Kind::Saved {
            return self.kind.label(language);
        }
        if self.name.trim().is_empty() {
            return language.pick("Удалённый аккаунт", "Deleted account");
        }
        &self.name
    }

    pub fn allows_text(&self) -> bool {
        self.kind != Kind::Channel
    }
}

#[derive(Default)]
pub struct Timeline {
    pub posts: Vec<Post>,
    pub earlier: bool,
    pub loading: bool,
    pub draft: String,
    pub sending: bool,
    pub revision: u64,
}

impl Timeline {
    pub fn can_send(&self) -> bool {
        !self.sending && !self.draft.trim().is_empty() && self.draft.chars().count() <= MAX_TEXT
    }

    pub fn merge(&mut self, mut page: Vec<Post>, older: bool, revision: u64) {
        self.loading = false;
        if revision != self.revision {
            return;
        }
        let full = page.len() == HISTORY_SIZE;
        if older {
            self.earlier = full;
            page.append(&mut self.posts);
            self.posts = page;
        } else {
            if full {
                let first = page[0].id;
                self.posts.retain(|post| post.id < first);
                if self.posts.is_empty() {
                    self.earlier = true;
                }
            } else {
                self.posts.clear();
                self.earlier = false;
            }
            self.posts.extend(page);
        }
        self.posts.sort_by_key(|post| post.id);
        self.posts.dedup_by_key(|post| post.id);
    }

    fn sent(&mut self, post: Post) {
        self.sending = false;
        self.draft.clear();
        self.revision += 1;
        match self.posts.binary_search_by_key(&post.id, |item| item.id) {
            Ok(pos) => self.posts[pos] = post,
            Err(pos) => self.posts.insert(pos, post),
        }
    }
}

#[derive(Default)]
pub struct Inbox {
    pub chats: Vec<Chat>,
    pub selected: Option<ChatId>,
    pub timelines: HashMap<ChatId, Timeline>,
    pub query: String,
    pub unread_only: bool,
    pub refreshing: bool,
}

impl Inbox {
    pub fn replace_chats(&mut self, mut chats: Vec<Chat>) {
        self.refreshing = false;
        for old in &self.chats {
            if (self.selected == Some(old.id)
                || self
                    .timelines
                    .get(&old.id)
                    .is_some_and(|t| !t.draft.is_empty()))
                && !chats.iter().any(|chat| chat.id == old.id)
            {
                chats.push(old.clone());
            }
        }
        self.chats = chats;
        self.timelines
            .retain(|id, _| self.chats.iter().any(|chat| chat.id == *id));
    }

    pub fn visible(&self, language: Language) -> impl Iterator<Item = &Chat> {
        let q = self.query.trim().to_lowercase();
        self.chats.iter().filter(move |chat| {
            (!self.unread_only || chat.unread > 0)
                && (q.is_empty()
                    || chat.title(language).to_lowercase().contains(&q)
                    || chat
                        .last
                        .as_ref()
                        .is_some_and(|post| post.body.text(language).to_lowercase().contains(&q)))
        })
    }

    pub fn active(&self) -> Option<&Chat> {
        let id = self.selected?;
        self.chats.iter().find(|chat| chat.id == id)
    }

    pub fn select(&mut self, id: ChatId) -> bool {
        let Some(chat) = self.chats.iter_mut().find(|chat| chat.id == id) else {
            return false;
        };
        if chat.peer.is_none() {
            chat.unread = 0;
        }
        self.selected = Some(id);
        self.timelines.entry(id).or_default();
        true
    }

    pub fn sent(&mut self, id: ChatId, post: Post) {
        let Some(index) = self.chats.iter().position(|chat| chat.id == id) else {
            return;
        };
        let mut chat = self.chats.remove(index);
        chat.last = Some(post.clone());
        let rank = if chat.pinned {
            index
        } else {
            self.chats.iter().take_while(|c| c.pinned).count()
        };
        self.chats.insert(rank, chat);
        self.timelines.entry(id).or_default().sent(post);
    }
}

pub fn compact(value: &str, max_chars: usize) -> String {
    let line = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = line.graphemes(true);
    let mut head = chars.by_ref().take(max_chars).collect::<String>();
    if chars.next().is_some() {
        head.push('…');
    }
    head
}

pub fn initials(title: &str) -> String {
    title
        .split_whitespace()
        .take(2)
        .filter_map(|word| word.graphemes(true).next())
        .collect::<String>()
        .to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(id: i32) -> Post {
        Post {
            id,
            date: Timestamp::now(),
            sender: None,
            outgoing: true,
            body: Body::Text(id.to_string()),
        }
    }

    #[test]
    fn previews_keep_graphemes_and_collapse_newlines() {
        assert_eq!(compact("  Салют\n \tмир", 18), "Салют мир");
        assert_eq!(compact("🇧🇾привет", 1), "🇧🇾…");
        assert_eq!(initials("Анна Левина"), "АЛ");
    }

    #[test]
    fn pagination_deduplicates_and_respects_deletions() {
        let mut t = Timeline::default();
        t.merge((26..=75).map(post).collect(), false, 0);
        assert!(t.earlier);
        t.merge((1..=26).map(post).collect(), true, 0);
        assert_eq!(t.posts.len(), 75);
        assert!(!t.earlier);
        t.merge((28..=78).filter(|i| *i != 44).map(post).collect(), false, 0);
        assert!(!t.posts.iter().any(|p| p.id == 44));
        assert_eq!(t.posts.len(), 77);
        t.merge(vec![], false, 0);
        assert!(t.posts.is_empty());
    }

    #[test]
    fn sent_message_survives_stale_refresh() {
        let mut t = Timeline {
            draft: "test".into(),
            sending: true,
            ..Default::default()
        };
        t.sent(post(3));
        t.merge(vec![post(2)], false, 0);
        assert_eq!(t.posts[0].id, 3);
        assert!(!t.sending);
        assert!(t.draft.is_empty());
    }

    #[test]
    fn empty_pending_and_overlong_drafts_cannot_be_sent() {
        let mut t = Timeline {
            draft: " \n\t".into(),
            ..Default::default()
        };
        assert!(!t.can_send());
        t.draft = "я".repeat(MAX_TEXT);
        assert!(t.can_send());
        t.draft.push('ё');
        assert!(!t.can_send());
        t.draft = "тест".into();
        t.sending = true;
        assert!(!t.can_send());
    }
}
