use crate::{
    config::{self, Api, Language},
    model::{Body, Chat, HISTORY_SIZE, Kind, Post},
    vault,
};
use grammers_client::{
    Client, InvocationError, SenderPool, SignInError,
    client::{LoginToken, PasswordToken},
    message::Message,
    peer::Peer,
    sender::{ConnectionParams, UpdatesConfiguration},
    session::{storages::MemorySession, types::PeerRef, updates::UpdatesLike},
    tl,
    update::Update,
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use tokio::{
    sync::{Mutex, mpsc},
    time::timeout,
};
use zeroize::Zeroizing;

const NETWORK_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Welcome,
    Setup,
    Phone,
    Code,
    Password,
    Chats,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    MissingApi,
    InvalidPhone,
    InvalidCode,
    InvalidPassword,
    SignUp,
    Expired,
    Wait(u32),
    NoAccess,
    Network,
    Timeout,
    Storage,
    SessionNotSaved,
    SessionNotRemoved,
    Preferences,
    Unconfirmed,
}

impl Problem {
    pub fn message(self, lang: Language) -> String {
        match self {
            Self::MissingApi => lang.pick("Проверьте API ID и API Hash приложения.", "Check the application API ID and API Hash."),
            Self::InvalidPhone => lang.pick("Укажите номер с кодом страны, начиная с +.", "Include the country code, starting with +."),
            Self::InvalidCode => lang.pick("Код не подошёл. Проверьте его или запросите новый.", "Check the code or request a new one."),
            Self::InvalidPassword => lang.pick("Проверьте облачный пароль.", "Check your two-step verification password."),
            Self::SignUp => lang.pick("Сначала создайте аккаунт в официальном Telegram.", "Create your account in the official Telegram app first."),
            Self::Expired => lang.pick("Сеанс истёк. Войдите заново.", "Session expired. Please sign in again."),
            Self::Wait(seconds) => return match lang {
                Language::Ru => format!("Telegram ограничил запросы. Повторите через {seconds} с."),
                Language::En => format!("Telegram rate limit. Retry in {seconds} seconds."),
            },
            Self::NoAccess => lang.pick("Telegram не разрешил это действие в чате.", "Telegram denied this action in the chat."),
            Self::Network => lang.pick("Ошибка запроса к Telegram. Проверьте подключение.", "Telegram request failed. Check your connection."),
            Self::Timeout => lang.pick("Telegram не ответил вовремя. Повторите попытку.", "Telegram did not respond in time. Try again."),
            Self::Storage => lang.pick("Разблокируйте системное хранилище учётных данных.", "Unlock the system credential store and try again."),
            Self::SessionNotSaved => lang.pick("Сеанс не сохранён. Разблокируйте хранилище или выйдите из аккаунта перед закрытием.", "Session not saved. Unlock the credential store or sign out before closing."),
            Self::SessionNotRemoved => lang.pick("Сеанс отозван, но его запись осталась в системном хранилище.", "Signed out, but the revoked session could not be removed from system storage."),
            Self::Preferences => lang.pick("Не удалось сохранить настройки интерфейса.", "Could not save your appearance settings."),
            Self::Unconfirmed => lang.pick("Нет подтверждения отправки. Обновите чат, прежде чем отправлять снова.", "Send not confirmed. Refresh the chat before sending again."),
        }.to_owned()
    }
}

impl From<InvocationError> for Problem {
    fn from(error: InvocationError) -> Self {
        match error {
            InvocationError::Rpc(rpc) => match rpc.name.as_str() {
                "FLOOD_WAIT" | "FLOOD_PREMIUM_WAIT" | "SLOWMODE_WAIT" => {
                    Self::Wait(rpc.value.unwrap_or(60))
                }
                "PHONE_NUMBER_INVALID" => Self::InvalidPhone,
                "API_ID_INVALID" | "API_ID_PUBLISHED_FLOOD" => Self::MissingApi,
                "CHAT_WRITE_FORBIDDEN" | "USER_BANNED_IN_CHANNEL" | "CHANNEL_PRIVATE" => {
                    Self::NoAccess
                }
                _ if rpc.code == 401 => Self::Expired,
                _ if rpc.code == 403 => Self::NoAccess,
                _ => Self::Network,
            },
            _ => Self::Network,
        }
    }
}

enum Pending {
    Phone,
    Code(LoginToken),
    Password(PasswordToken),
    Done,
}

struct Connection {
    api: Api,
    client: Client,
    session: Arc<MemorySession>,
    pending: Mutex<Pending>,
    updates: Mutex<Option<mpsc::Receiver<UpdatesLike>>>,
    changed: Arc<AtomicBool>,
    saved: AtomicBool,
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.client.disconnect();
    }
}

#[derive(Clone)]
pub struct Telegram(Arc<Connection>);

async fn request<T>(
    future: impl Future<Output = Result<T, InvocationError>>,
) -> Result<T, Problem> {
    timeout(NETWORK_TIMEOUT, future)
        .await
        .map_err(|_| Problem::Timeout)?
        .map_err(Into::into)
}

fn phone(input: &str) -> Result<String, Problem> {
    let normalized = input
        .chars()
        .filter(|ch| !matches!(ch, ' ' | '(' | ')' | '-'))
        .collect::<String>();
    if let Some(number) = normalized.strip_prefix('+')
        && (5..=15).contains(&number.len())
        && number.bytes().all(|c| c.is_ascii_digit())
    {
        return Ok(normalized);
    }
    Err(Problem::InvalidPhone)
}

impl Telegram {
    pub async fn open(api: Api, language: Language) -> Result<(Self, Stage), Problem> {
        let stored = vault::read(api.id).await.map_err(|_| Problem::Storage)?;
        let resume = stored.is_some();
        let session = Arc::new(MemorySession::from(stored.unwrap_or_default()));
        let config = ConnectionParams {
            device_model: config::device_model(),
            app_version: format!("BarneGram Rust v{}", env!("CARGO_PKG_VERSION")),
            system_lang_code: config::system_language(),
            lang_code: language.code().to_owned(),
            ..Default::default()
        };
        let SenderPool {
            runner,
            handle,
            updates,
        } = SenderPool::with_configuration(Arc::clone(&session), api.id, config);
        tokio::spawn(runner.run());
        let client = Client::new(handle);
        let authorized = resume && request(client.is_authorized()).await?;
        if resume && !authorized {
            vault::forget(api.id).await.map_err(|_| Problem::Storage)?;
        }
        let this = Self(Arc::new(Connection {
            api,
            client,
            session,
            pending: Mutex::new(if authorized {
                Pending::Done
            } else {
                Pending::Phone
            }),
            updates: Mutex::new(Some(updates)),
            changed: Arc::new(AtomicBool::new(false)),
            saved: AtomicBool::new(authorized),
        }));
        if authorized {
            this.listen().await;
            Ok((this, Stage::Chats))
        } else {
            Ok((this, Stage::Phone))
        }
    }

    async fn listen(&self) {
        let Some(receiver) = self.0.updates.lock().await.take() else {
            return;
        };
        let changes = self.0.changed.clone();
        let client = self.0.client.clone();
        tokio::spawn(async move {
            let Ok(mut stream) = client
                .stream_updates(receiver, UpdatesConfiguration { catch_up: false })
                .await
            else {
                return;
            };
            while let Ok(update) = stream.next().await {
                if matches!(
                    update,
                    Update::NewMessage(_) | Update::MessageEdited(_) | Update::MessageDeleted(_)
                ) {
                    changes.store(true, Ordering::Release);
                }
            }
        });
    }

    pub fn has_changes(&self) -> bool {
        self.0.changed.swap(false, Ordering::AcqRel)
    }

    pub fn saved(&self) -> bool {
        self.0.saved.load(Ordering::Acquire)
    }

    pub async fn remember(&self) -> Result<(), Problem> {
        vault::save(self.0.api.id, &self.0.session)
            .await
            .map_err(|_| Problem::SessionNotSaved)?;
        self.0.saved.store(true, Ordering::Release);
        Ok(())
    }

    pub async fn authenticate(&self, input: Zeroizing<String>) -> Result<Stage, Problem> {
        let mut pending = self.0.pending.lock().await;
        let client = &self.0.client;
        let result = match &*pending {
            Pending::Phone => {
                let phone = phone(&input)?;
                let token = request(client.request_login_code(&phone, &self.0.api.hash)).await?;
                *pending = Pending::Code(token);
                return Ok(Stage::Code);
            }
            Pending::Code(token) => {
                timeout(NETWORK_TIMEOUT, client.sign_in(token, input.trim())).await
            }
            Pending::Password(_) => {
                let Pending::Password(token) = std::mem::replace(&mut *pending, Pending::Phone)
                else {
                    unreachable!()
                };
                timeout(
                    NETWORK_TIMEOUT,
                    client.check_password(token, input.as_bytes()),
                )
                .await
            }
            Pending::Done => return Ok(Stage::Chats),
        };
        match result.map_err(|_| Problem::Timeout)? {
            Ok(_) => {
                *pending = Pending::Done;
                let _ = self.remember().await;
                self.listen().await;
                Ok(Stage::Chats)
            }
            Err(SignInError::PasswordRequired(token)) => {
                *pending = Pending::Password(token);
                Ok(Stage::Password)
            }
            Err(SignInError::InvalidPassword(token)) => {
                *pending = Pending::Password(token);
                Err(Problem::InvalidPassword)
            }
            Err(SignInError::InvalidCode) => Err(Problem::InvalidCode),
            Err(SignInError::SignUpRequired) => Err(Problem::SignUp),
            Err(SignInError::Other(err)) => Err(err.into()),
        }
    }

    pub async fn chats(&self) -> Result<Vec<Chat>, Problem> {
        request(async {
            let mut list = self.0.client.iter_dialogs().limit(100);
            let mut chats = Vec::new();
            while let Some(dialog) = list.next().await? {
                let tl::enums::Dialog::Dialog(raw) = &dialog.raw else {
                    continue;
                };
                let Some(id) = dialog.peer_id().bot_api_dialog_id() else {
                    continue;
                };
                let Ok(Some(peer)) = dialog.peer().to_ref().await else {
                    continue;
                };
                let (kind, name) = match dialog.peer() {
                    Peer::User(user) if user.is_self() => (Kind::Saved, String::new()),
                    Peer::User(user) => (Kind::User, user.full_name()),
                    Peer::Group(_) => {
                        (Kind::Group, dialog.peer().name().unwrap_or_default().into())
                    }
                    Peer::Channel(_) => (
                        Kind::Channel,
                        dialog.peer().name().unwrap_or_default().into(),
                    ),
                    Peer::Community(_) => continue,
                };
                chats.push(Chat {
                    id,
                    peer: Some(peer),
                    name,
                    kind,
                    pinned: raw.pinned,
                    unread: raw.unread_count.max(i32::from(raw.unread_mark)) as u32,
                    last: dialog.last_message.as_ref().map(to_post),
                });
            }
            Ok(chats)
        })
        .await
    }

    pub async fn history(&self, peer: PeerRef, before: Option<i32>) -> Result<Vec<Post>, Problem> {
        request(async {
            let mut messages = self
                .0
                .client
                .iter_messages(peer)
                .offset_id(before.unwrap_or_default())
                .limit(HISTORY_SIZE);
            let mut page = Vec::new();
            while let Some(message) = messages.next().await? {
                page.push(to_post(&message));
            }
            page.reverse();
            Ok(page)
        })
        .await
    }

    pub async fn send(&self, peer: PeerRef, draft: String) -> Result<Post, Problem> {
        match request(self.0.client.send_message(peer, draft)).await {
            Ok(message) => Ok(to_post(&message)),
            Err(Problem::Timeout | Problem::Network) => Err(Problem::Unconfirmed),
            Err(other) => Err(other),
        }
    }

    pub async fn mark_read(&self, peer: PeerRef) -> Result<(), Problem> {
        request(self.0.client.mark_as_read(peer)).await
    }

    pub async fn logout(&self) -> Result<(), Problem> {
        match request(self.0.client.sign_out()).await {
            Ok(_) | Err(Problem::Expired) => {
                self.0.client.disconnect();
                vault::forget(self.0.api.id)
                    .await
                    .map_err(|_| Problem::SessionNotRemoved)
            }
            Err(problem) => Err(problem),
        }
    }
}

fn to_post(message: &Message) -> Post {
    let body = if !message.text().is_empty() {
        Body::Text(message.text().to_owned())
    } else if message.media().is_some() {
        Body::Attachment
    } else {
        Body::Service
    };
    Post {
        id: message.id(),
        date: message.date(),
        outgoing: message.outgoing(),
        sender: message.sender().and_then(Peer::name).map(str::to_owned),
        body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grammers_client::sender::RpcError;

    #[test]
    fn phone_format_is_checked_before_network_request() {
        assert_eq!(phone("+1 (202) 555-0115").unwrap(), "+12025550115");
        for bad in ["1234", "+", "+1234abc", "+1234567890123456", "+1+234567"] {
            assert_eq!(phone(bad), Err(Problem::InvalidPhone));
        }
    }

    #[test]
    fn telegram_errors_do_not_surface_raw_server_text() {
        let error = InvocationError::Rpc(RpcError {
            code: 420,
            name: "FLOOD_WAIT".into(),
            value: Some(31),
            caused_by: None,
        });
        let problem = Problem::from(error);
        assert_eq!(problem, Problem::Wait(31));
        assert!(problem.message(Language::Ru).contains("31"));
        assert!(!problem.message(Language::Ru).contains("FLOOD_WAIT"));
    }
}
