// This file is the source code of BarneGram for Desktop.
//
// BarneGram settings UI.
// BarneGram by Radolyn Labs.
//
// This file is part of BarneGram, a fork of Telegram Desktop.
// Licensed under GPLv3.
#include "ayu/ui/settings/settings_barnegram.h"

#include "ayu/ui/settings/ayu_builder.h"
#include "ayu/ui/settings/settings_main.h"
#include "boxes/connection_box.h"
#include "core/version.h"
#include "barnegram/currency_converter.h"
#include "barnegram/barnegram_chat_grid.h"
#include "barnegram/barnegram_lang.h"
#include "barnegram/barnegram_notifications.h"
#include "barnegram/barnegram_quote_creator.h"
#include "barnegram/barnegram_recent_posts.h"
#include "barnegram/barnegram_secret_folders.h"
#include "barnegram/barnegram_settings.h"
#include "settings/settings_builder.h"
#include "settings/settings_common.h"
#include "ui/boxes/confirm_box.h"
#include "ui/widgets/buttons.h"
#include "ui/widgets/labels.h"
#include "ui/wrap/vertical_layout.h"
#include "window/window_session_controller.h"

#include "styles/style_boxes.h"
#include "styles/style_menu_icons.h"
#include "styles/style_settings.h"

namespace Settings {

using namespace Builder;
using namespace AyuBuilder;

namespace {

using BarneGram::Tr::Get;
using BarneGram::Tr::Value;
using Flag = BarneGram::Settings::ContextMenuFlag;

[[nodiscard]] QString Ru(const char *utf8) {
	return QString::fromUtf8(utf8);
}

[[nodiscard]] QString FormatMegabytes(qint64 bytes) {
	const auto mb = double(bytes) / (1024.0 * 1024.0);
	return QString::number(mb, 'f', mb >= 10. ? 0 : 1);
}

struct ToggleSpec {
	QString id;
	QString ru;
	QString en;
	bool (*getter)();
	void (*setter)(bool);
	const style::icon *icon = nullptr;
};

void AddToggle(
		AyuSectionBuilder &ayu,
		ToggleSpec &&spec,
		Fn<void(bool)> after = nullptr) {
	const auto getter = spec.getter;
	const auto setter = spec.setter;
	ayu.addToggle({
		.id = std::move(spec.id),
		.title = Value(spec.ru, spec.en),
		.getter = getter,
		.setter = [=](bool value) {
			setter(value);
			if (after) {
				after(value);
			}
		},
		.icon = { .icon = spec.icon },
	});
}

#define BARNE_SETTING_TOGGLE(ID, RU, EN, GETTER, SETTER) \
	{ ID, RU, EN, \
		+[] { return BarneGram::Settings::instance().GETTER(); }, \
		+[](bool v) { BarneGram::Settings::instance().SETTER(v); } }

void AddFlag(
		AyuSectionBuilder &ayu,
		const QString &id,
		Flag flag,
		const QString &ru,
		const QString &en) {
	ayu.addToggle({
		.id = id,
		.title = Value(ru, en),
		.getter = [=] {
			return BarneGram::Settings::instance().contextMenuHidden(flag);
		},
		.setter = [=](bool value) {
			BarneGram::Settings::instance().setContextMenuHidden(flag, value);
		},
	});
}

void BuildChatsAndMessages(SectionBuilder &builder, AyuSectionBuilder &ayu) {
	builder.addSubsectionTitle(Value(
		Ru("Чаты и сообщения"),
		u"Chats & messages"_q));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/searchUserMessagesInChat"_q,
		Ru("Поиск сообщений пользователя в чате"),
		u"Search user messages in chat"_q,
		searchUserMessagesInChat,
		setSearchUserMessagesInChat));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showUnreadFilterButton"_q,
		Ru("Кнопка \"Только непрочитанные\" над чатами"),
		u"\"Unread only\" button above chats"_q,
		showUnreadFilterButton,
		setShowUnreadFilterButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showArchiveButtonInTopBar"_q,
		Ru("Вынести архив в кнопку над чатами"),
		u"Move Archive to button above chats"_q,
		showArchiveButtonInTopBar,
		setShowArchiveButtonInTopBar));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/forwardWithoutAuthor"_q,
		Ru("Переслать без автора"),
		u"Forward without author"_q,
		forwardWithoutAuthor,
		setForwardWithoutAuthor));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/replyPrivately"_q,
		Ru("Ответить лично"),
		u"Reply privately"_q,
		replyPrivatelyEnabled,
		setReplyPrivatelyEnabled));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/increaseMessageSelectLimit"_q,
		Ru("Увеличить лимит выделяемых сообщений с 100 до 1000"),
		u"Increase message selection limit from 100 to 1000"_q,
		increaseMessageSelectLimit,
		setIncreaseMessageSelectLimit));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showExactTime"_q,
		Ru("Точное время сообщений (с секундами)"),
		u"Exact message time (with seconds)"_q,
		showExactTime,
		setShowExactTime));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/quickMassDeleteMyMessages"_q,
		Ru("Массовое удаление моих сообщений"),
		u"Mass delete my messages"_q,
		quickMassDeleteMyMessages,
		setQuickMassDeleteMyMessages));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/compactChatList"_q,
		Ru("Компактный список чатов"),
		u"Compact chat list"_q,
		compactChatList,
		setCompactChatList));
	AddToggle(ayu, {
		u"barnegram/chatGrid"_q,
		Ru("Показывать чаты в виде плиточной сетки"),
		u"Show chats as a tile grid"_q,
		+[] { return BarneGram::ChatGrid::IsEnabled(); },
		+[](bool value) { BarneGram::ChatGrid::SetEnabled(value); },
	});
	builder.addButton({
		.id = u"barnegram/chatGridSettings"_q,
		.title = Value(
			Ru("Настройки плиточной сетки чатов"),
			u"Chat grid settings"_q),
		.icon = { &st::menuIconPalette },
		.onClick = [=] {
			if (const auto controller = builder.controller()) {
				BarneGram::ChatGrid::ShowChatGridConfigBox(controller);
			}
		},
	});
	AddToggle(ayu, {
		u"barnegram/chatGridTyping"_q,
		Ru("Вернуть статус \"Печатает...\" у чатов в миниатюре"),
		u"Restore \"Typing...\" status on chat miniatures"_q,
		+[] { return BarneGram::ChatGrid::ShowTypingInMiniatures(); },
		+[](bool value) {
			BarneGram::ChatGrid::SetShowTypingInMiniatures(value);
		},
	});
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/disableReactionNotifications"_q,
		Ru("Отключить уведомления о реакциях"),
		u"Disable reaction notifications"_q,
		disableReactionNotifications,
		setDisableReactionNotifications));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/disableStories"_q,
		Ru("Отключить сторис"),
		u"Disable Stories"_q,
		disableStories,
		setDisableStories));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/autoRefreshChannelSubscribers"_q,
		Ru("Автообновление счётчика подписчиков (10 сек)"),
		u"Auto-refresh channel subscribers (10 sec)"_q,
		autoRefreshChannelSubscribers,
		setAutoRefreshChannelSubscribers));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showChannelForwards"_q,
		Ru("Отображать количество пересылок на постах в каналах"),
		u"Show forward count on channel posts"_q,
		showChannelForwards,
		setShowChannelForwards));
}

void BuildMedia(SectionBuilder &builder, AyuSectionBuilder &ayu) {
	builder.addSubsectionTitle(Value(
		Ru("Медиа"),
		u"Media"_q));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/alwaysZoomMediaToScreen"_q,
		Ru("Всегда открывать медиа по размеру экрана"),
		u"Always open media fit to window"_q,
		alwaysZoomMediaToScreen,
		setAlwaysZoomMediaToScreen));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/videoVolumeWheel"_q,
		Ru("Регулировка громкости колесиком мыши"),
		u"Mouse wheel volume control"_q,
		videoVolumeWheel,
		setVideoVolumeWheel));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/sendMediaHighQuality"_q,
		Ru("Отправлять медиа в высоком качестве"),
		u"Send media in high quality"_q,
		sendMediaHighQuality,
		setSendMediaHighQuality));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showMediaResolution"_q,
		Ru("Показывать разрешение"),
		u"Show media resolution"_q,
		showMediaResolution,
		setShowMediaResolution));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/fullscreenMediaSelection"_q,
		Ru("Добавить выделение медиа в полноэкранном режиме"),
		u"Enable media selection in fullscreen"_q,
		fullscreenMediaSelection,
		setFullscreenMediaSelection));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/expandMediaSendDialog"_q,
		Ru("Расширить окно отправки медиа"),
		u"Expand media send dialog"_q,
		expandMediaSendDialog,
		setExpandMediaSendDialog));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/bypassRestrictedContent"_q,
		Ru("Разрешить копирование и сохранение контента"),
		u"Allow copying and saving protected content"_q,
		bypassRestrictedContent,
		setBypassRestrictedContent));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showProfileDetails"_q,
		Ru("Показывать ID аккаунта"),
		u"Show account ID"_q,
		showProfileDetails,
		setShowProfileDetails));
}

void BuildLiveWallpapers(SectionBuilder &builder, AyuSectionBuilder &ayu) {
	builder.addSubsectionTitle(Value(
		Ru("Live-обои"),
		u"Live wallpapers"_q));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/liveWallpapersEnabled"_q,
		Ru("Включить систему живых обоев"),
		u"Enable live wallpapers"_q,
		liveWallpapersEnabled,
		setLiveWallpapersEnabled));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/liveWallpapersKeepPlayingMinimized"_q,
		Ru("Не останавливать обои при сворачивании BarneGram"),
		u"Don't pause wallpapers when BarneGram is minimized"_q,
		liveWallpapersKeepPlayingMinimized,
		setLiveWallpapersKeepPlayingMinimized));
	builder.addButton({
		.id = u"barnegram/liveWallpapersClearCache"_q,
		.title = Value(
			Ru("Очистить кэш живых обоев"),
			u"Clear live wallpaper cache"_q),
		.onClick = [=] {
			const auto &settings = BarneGram::Settings::instance();
			const auto unused = settings.liveWallpapersUnusedCacheSizeBytes();
			const auto total = settings.liveWallpapersCacheSizeBytes();
			const auto controller = builder.controller();
			if (!controller) {
				return;
			}
			if (total <= 0) {
				controller->showToast(Get(
					Ru("Кэш живых обоев пуст"),
					u"Live wallpaper cache is empty"_q));
				return;
			}
			const auto text = Value(
				Ru("Удалить неиспользуемые обои (%1 MB)?").arg(
					FormatMegabytes(unused)),
				u"Delete unused wallpapers (%1 MB)?"_q.arg(
					FormatMegabytes(unused)));
			controller->show(Ui::MakeConfirmBox({
				.text = text,
				.confirmed = [=](Fn<void()> &&close) {
					BarneGram::Settings::instance()
						.clearUnusedLiveWallpapers();
					close();
					if (const auto c = controller) {
						c->showSettings(BarneGramExtras::Id());
					}
				},
				.cancelled = [=](Fn<void()> &&close) {
					close();
				},
				.confirmText = tr::lng_box_yes(),
				.cancelText = tr::lng_box_no(),
			}));
		},
	});
}

void BuildExtras(SectionBuilder &builder, AyuSectionBuilder &ayu) {
	builder.addSubsectionTitle(Value(
		Ru("Экстры"),
		u"Extras"_q));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/currencyConverter"_q,
		Ru("Конвертер валют"),
		u"Currency converter"_q,
		currencyConverter,
		setCurrencyConverter));
	builder.addButton({
		.id = u"barnegram/currencyTargets"_q,
		.title = Value(
			Ru("Валюты конвертера"),
			u"Converter currencies"_q),
		.icon = { &st::menuIconNetwork },
		.onClick = [=] {
			if (const auto controller = builder.controller()) {
				BarneGram::ShowCurrencyTargetsBox(controller);
			}
		},
	});
	AddToggle(ayu, {
		u"barnegram/quoteCreator"_q,
		Ru("Создание картинок из сообщений"),
		u"Message quote image creator"_q,
		+[] { return BarneGram::QuoteCreator::IsEnabled(); },
		+[](bool value) { BarneGram::QuoteCreator::SetEnabled(value); },
	});
	AddToggle(ayu, {
		u"barnegram/secretFolders"_q,
		Ru("Секретные папки в архиве"),
		u"Secret folders in Archive"_q,
		+[] { return BarneGram::SecretFolders::IsEnabled(); },
		+[](bool value) { BarneGram::SecretFolders::SetEnabled(value); },
	});
	builder.addButton({
		.id = u"barnegram/secretFoldersManage"_q,
		.title = Value(
			Ru("Управление секретными папками"),
			u"Manage secret folders"_q),
		.icon = { &st::menuIconChats },
		.onClick = [=] {
			if (const auto controller = builder.controller()) {
				BarneGram::SecretFolders::ShowManageFoldersBox(controller);
			}
		},
	});
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/recentReadPostsEnabled"_q,
		Ru("Включить недавно прочитанные посты"),
		u"Enable recently read posts"_q,
		recentReadPostsEnabled,
		setRecentReadPostsEnabled));
	ayu.addChooseButton({
		.id = u"barnegram/recentReadPostsRetention"_q,
		.title = Value(
			Ru("Хранить недавно прочитанные посты"),
			u"Keep recently read posts for"_q),
		.boxTitle = Value(
			Ru("Срок хранения прочитанных постов"),
			u"Recently read posts retention"_q),
		.initialSelection = [] {
			const auto hours = BarneGram::Settings::instance()
				.recentReadPostsRetentionHours();
			return hours >= 168 ? 0 : (hours >= 72 ? 1 : 2);
		}(),
		.options = {
			Get(Ru("7 дней"), u"7 days"_q),
			Get(Ru("3 дня"), u"3 days"_q),
			Get(Ru("1 день"), u"1 day"_q),
		},
		.setter = [](int index) {
			const auto hours = (index == 0) ? 168 : ((index == 1) ? 72 : 24);
			BarneGram::Settings::instance()
				.setRecentReadPostsRetentionHours(hours);
			BarneGram::RecentPosts::PruneExpiredForAllAccounts();
		},
		.icon = { &st::menuIconFave },
	});
	builder.addSubsectionTitle(Value(
		Ru("Уведомления"),
		u"Notifications"_q));
	AddToggle(ayu, {
		u"barnegram/notifMute30m"_q,
		Ru("Кнопка \"Заглушить все уведомления на 30 минут\" на уведомлении"),
		u"\"Mute all notifications for 30 minutes\" button on notification"_q,
		+[] { return BarneGram::Notifications::Mute30mButtonEnabled(); },
		+[](bool value) {
			BarneGram::Notifications::SetMute30mButtonEnabled(value);
		},
	});
	AddToggle(ayu, {
		u"barnegram/notifCopy"_q,
		Ru("Кнопка \"Копировать в буфер обмена\" на уведомлении"),
		u"\"Copy to clipboard\" button on notification"_q,
		+[] { return BarneGram::Notifications::CopyButtonEnabled(); },
		+[](bool value) {
			BarneGram::Notifications::SetCopyButtonEnabled(value);
		},
	});
	AddToggle(ayu, {
		u"barnegram/notifHideReply"_q,
		Ru("Скрыть кнопку \"Ответить\""),
		u"Hide \"Reply\" button"_q,
		+[] { return BarneGram::Notifications::HideReplyButtonEnabled(); },
		+[](bool value) {
			BarneGram::Notifications::SetHideReplyButtonEnabled(value);
		},
	});
}

void BuildSideMenu(SectionBuilder &builder, AyuSectionBuilder &ayu) {
	builder.addSubsectionTitle(Value(
		Ru("Боковое меню"),
		u"Side menu"_q));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showProxyInMenu"_q,
		Ru("Вынести настройки прокси в меню"),
		u"Add Proxy Settings to side menu"_q,
		showProxyInMenu,
		setShowProxyInMenu));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/quickAccountSwitch"_q,
		Ru("Быстрая смена аккаунта"),
		u"Quick account switch"_q,
		quickAccountSwitch,
		setQuickAccountSwitch));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideMyProfileButton"_q,
		Ru("Скрыть кнопку \"Мой профиль\""),
		u"Hide \"My Profile\" button"_q,
		hideMyProfileButton,
		setHideMyProfileButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideAddAccountButton"_q,
		Ru("Убрать кнопку \"Добавить аккаунт\""),
		u"Hide \"Add Account\" button"_q,
		hideAddAccountButton,
		setHideAddAccountButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/disableNewsFeed"_q,
		Ru("Убрать новостную ленту"),
		u"Disable News Feed"_q,
		disableNewsFeed,
		setDisableNewsFeed));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideWalletButton"_q,
		Ru("Убрать кнопку \"Деньги\""),
		u"Hide \"Money\" button"_q,
		hideWalletButton,
		setHideWalletButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideCreateChannelButton"_q,
		Ru("Скрыть кнопку \"Создать канал\""),
		u"Hide \"New Channel\" button"_q,
		hideCreateChannelButton,
		setHideCreateChannelButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideCreateGroupButton"_q,
		Ru("Скрыть кнопку \"Создать группу\""),
		u"Hide \"New Group\" button"_q,
		hideCreateGroupButton,
		setHideCreateGroupButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideContactsButton"_q,
		Ru("Скрыть вкладку \"Контакты\""),
		u"Hide \"Contacts\" tab"_q,
		hideContactsButton,
		setHideContactsButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideCallsButton"_q,
		Ru("Скрыть вкладку \"Звонки\""),
		u"Hide \"Calls\" tab"_q,
		hideCallsButton,
		setHideCallsButton));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/hideNightModeButton"_q,
		Ru("Скрыть кнопку \"Ночной режим\""),
		u"Hide \"Night Mode\" button"_q,
		hideNightModeButton,
		setHideNightModeButton));
	AddToggle(ayu, {
		u"barnegram/hideSavedMessagesButton"_q,
		Ru("Скрыть кнопку \"Избранные\""),
		u"Hide \"Saved Messages\" button"_q,
		+[] { return BarneGram::ChatGrid::HideSavedMessagesButton(); },
		+[](bool value) {
			BarneGram::ChatGrid::SetHideSavedMessagesButton(value);
		},
	});
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showFavoriteChannelsInMenu"_q,
		Ru("Вынести любимые каналы в меню"),
		u"Add favorite channels to side menu"_q,
		showFavoriteChannelsInMenu,
		setShowFavoriteChannelsInMenu));
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/showFavoriteChatsInMenu"_q,
		Ru("Вынести любимые чаты в меню"),
		u"Add favorite chats to side menu"_q,
		showFavoriteChatsInMenu,
		setShowFavoriteChatsInMenu));
}

void BuildContextMenu(SectionBuilder &builder, AyuSectionBuilder &ayu) {
	builder.addSubsectionTitle(Value(
		Ru("Контекстное меню"),
		u"Context menu"_q));
	builder.addDividerText(Value(
		Ru("Скрывайте редко используемые пункты, чтобы сделать контекстное меню компактнее. Удерживайте Shift при нажатии правой кнопкой мыши, чтобы открыть полное стандартное меню."),
		u"Hide rarely used items to keep context menus compact. Hold Shift while right-clicking to open the full standard context menu."_q));

	builder.addSubsectionTitle(Value(Ru("По сообщениям"), u"Messages"_q));
	AddFlag(ayu, u"barnegram/ctxMsgReply"_q, Flag::MsgReply,
		Ru("Ответить"), u"Reply"_q);
	AddFlag(ayu, u"barnegram/ctxMsgPin"_q, Flag::MsgPin,
		Ru("Закрепить"), u"Pin"_q);
	AddFlag(ayu, u"barnegram/ctxMsgForward"_q, Flag::MsgForward,
		Ru("Переслать"), u"Forward"_q);
	AddFlag(ayu, u"barnegram/ctxMsgCopyLink"_q, Flag::MsgCopyLink,
		Ru("Копировать ссылку на сообщение"), u"Copy message link"_q);
	AddFlag(ayu, u"barnegram/ctxMsgReport"_q, Flag::MsgReport,
		Ru("Пожаловаться"), u"Report"_q);
	AddFlag(ayu, u"barnegram/ctxMsgSelect"_q, Flag::MsgSelect,
		Ru("Выделить"), u"Select"_q);

	builder.addSubsectionTitle(Value(
		Ru("В контекстном меню слева"),
		u"Chat list context menu"_q));
	AddFlag(ayu, u"barnegram/ctxLeftNewWindow"_q, Flag::LeftNewWindow,
		Ru("Открыть в отдельном окне"), u"Open in new window"_q);
	AddFlag(ayu, u"barnegram/ctxLeftMarkRead"_q, Flag::LeftMarkRead,
		Ru("Пометить как прочитанное"), u"Mark as read"_q);
	AddFlag(ayu, u"barnegram/ctxLeftAddToFolder"_q, Flag::LeftAddToFolder,
		Ru("Добавить в папку"), u"Add to folder"_q);
	AddFlag(ayu, u"barnegram/ctxLeftBlock"_q, Flag::LeftBlock,
		Ru("Заблокировать"), u"Block user"_q);
	AddFlag(ayu, u"barnegram/ctxLeftClearHistory"_q, Flag::LeftClearHistory,
		Ru("Очистить историю"), u"Clear history"_q);
	AddToggle(ayu, {
		u"barnegram/ctxHideLeftSelectChats"_q,
		Ru("Выбрать чаты"),
		u"Select chats"_q,
		+[] { return BarneGram::ChatGrid::HideLeftSelectChats(); },
		+[](bool value) {
			BarneGram::ChatGrid::SetHideLeftSelectChats(value);
		},
	});

	builder.addSubsectionTitle(Value(
		Ru("У каналов и чатов на троеточие сверху"),
		u"Top three-dots menu in channels & chats"_q));
	AddFlag(ayu, u"barnegram/ctxTopStoriesArchive"_q, Flag::TopStoriesArchive,
		Ru("Архив историй"), u"Stories archive"_q);
	AddFlag(ayu, u"barnegram/ctxTopBoost"_q, Flag::TopBoost,
		Ru("Проголосовать"), u"Boost"_q);
	AddFlag(ayu, u"barnegram/ctxTopCreateTodo"_q, Flag::TopCreateTodo,
		Ru("Создать список"), u"Create checklist"_q);
	AddFlag(ayu, u"barnegram/ctxTopClearHistory"_q, Flag::TopClearHistory,
		Ru("Очистить историю"), u"Clear history"_q);
	AddFlag(ayu, u"barnegram/ctxTopExportHistory"_q, Flag::TopExportHistory,
		Ru("Экспорт истории чата"), u"Export chat history"_q);
	AddFlag(ayu, u"barnegram/ctxTopDirectMessages"_q, Flag::TopDirectMessages,
		Ru("Сообщение каналу"), u"Direct messages"_q);
	AddFlag(ayu, u"barnegram/ctxTopReport"_q, Flag::TopReport,
		Ru("Пожаловаться"), u"Report"_q);

	builder.addSubsectionTitle(Value(
		Ru("Работа с текстом"),
		u"Text editing"_q));
	AddFlag(ayu, u"barnegram/ctxTextUndo"_q, Flag::TextUndo,
		Ru("Отменить (Ctrl + Z)"), u"Undo (Ctrl + Z)"_q);
	AddFlag(ayu, u"barnegram/ctxTextRedo"_q, Flag::TextRedo,
		Ru("Повторить (Ctrl + Y)"), u"Redo (Ctrl + Y)"_q);
	AddFlag(ayu, u"barnegram/ctxTextCut"_q, Flag::TextCut,
		Ru("Вырезать (Ctrl + X)"), u"Cut (Ctrl + X)"_q);
	AddFlag(ayu, u"barnegram/ctxTextCopy"_q, Flag::TextCopy,
		Ru("Копировать (Ctrl + C)"), u"Copy (Ctrl + C)"_q);
	AddFlag(ayu, u"barnegram/ctxTextPaste"_q, Flag::TextPaste,
		Ru("Вставить (Ctrl + V)"), u"Paste (Ctrl + V)"_q);
	AddFlag(ayu, u"barnegram/ctxTextDelete"_q, Flag::TextDelete,
		Ru("Удалить (Backspace)"), u"Delete (Backspace)"_q);
	AddFlag(ayu, u"barnegram/ctxTextSelectAll"_q, Flag::TextSelectAll,
		Ru("Выбрать всё (Ctrl + A)"), u"Select all (Ctrl + A)"_q);
	AddToggle(ayu, BARNE_SETTING_TOGGLE(
		u"barnegram/ctxPromoteFormatting"_q,
		Ru("Перенести контекстное меню форматирования в основное"),
		u"Move Formatting menu into main context menu"_q,
		promoteFormattingMenu,
		setPromoteFormattingMenu));

	builder.addSubsectionTitle(Value(
		Ru("Форматирование текста"),
		u"Text formatting"_q));
	AddFlag(ayu, u"barnegram/ctxFmtBold"_q, Flag::FmtBold,
		Ru("Жирный"), u"Bold"_q);
	AddFlag(ayu, u"barnegram/ctxFmtItalic"_q, Flag::FmtItalic,
		Ru("Курсив"), u"Italic"_q);
	AddFlag(ayu, u"barnegram/ctxFmtUnderline"_q, Flag::FmtUnderline,
		Ru("Подчёркнутый"), u"Underline"_q);
	AddFlag(ayu, u"barnegram/ctxFmtStrikeOut"_q, Flag::FmtStrikeOut,
		Ru("Зачёркнутый"), u"Strikethrough"_q);
	AddFlag(ayu, u"barnegram/ctxFmtBlockquote"_q, Flag::FmtBlockquote,
		Ru("Цитата"), u"Quote"_q);
	AddFlag(ayu, u"barnegram/ctxFmtMonospace"_q, Flag::FmtMonospace,
		Ru("Моноширинный"), u"Monospace"_q);
	AddFlag(ayu, u"barnegram/ctxFmtSpoiler"_q, Flag::FmtSpoiler,
		Ru("Скрытый"), u"Spoiler"_q);
	AddFlag(ayu, u"barnegram/ctxFmtCreateLink"_q, Flag::FmtCreateLink,
		Ru("Добавить ссылку"), u"Create link"_q);
	AddFlag(ayu, u"barnegram/ctxFmtDate"_q, Flag::FmtDate,
		Ru("Дата"), u"Date"_q);
	AddFlag(ayu, u"barnegram/ctxFmtClear"_q, Flag::FmtClear,
		Ru("Без форматирования"), u"Clear formatting"_q);
}

const auto kMediaMeta = BuildHelper({
	.id = BarneGramMedia::Id(),
	.parentId = AyuMain::Id(),
	.title = Get(Ru("Медиа и чаты"), u"Media & Chats"_q),
	.icon = &st::menuIconChats,
}, [](SectionBuilder &builder) {
	auto ayu = AyuSectionBuilder(builder);
	builder.addSkip();
	BuildChatsAndMessages(builder, ayu);
	BuildMedia(builder, ayu);
	builder.addSkip();
});

const auto kExtrasMeta = BuildHelper({
	.id = BarneGramExtras::Id(),
	.parentId = AyuMain::Id(),
	.title = Get(Ru("Live-обои и экстры"), u"Live Wallpapers & Extras"_q),
	.icon = &st::menuIconPalette,
}, [](SectionBuilder &builder) {
	auto ayu = AyuSectionBuilder(builder);
	builder.addSkip();
	BuildLiveWallpapers(builder, ayu);
	BuildExtras(builder, ayu);
	builder.addSkip();
});

const auto kMenuMeta = BuildHelper({
	.id = BarneGramMenu::Id(),
	.parentId = AyuMain::Id(),
	.title = Get(Ru("Меню и интерфейс"), u"Menu & Interface"_q),
	.icon = &st::menuIconShowAll,
}, [](SectionBuilder &builder) {
	auto ayu = AyuSectionBuilder(builder);
	builder.addSkip();
	BuildSideMenu(builder, ayu);
	BuildContextMenu(builder, ayu);
	builder.addSkip();
});

#undef BARNE_SETTING_TOGGLE

} // namespace

rpl::producer<QString> BarneGramMedia::title() {
	return Value(Ru("Медиа и чаты"), u"Media & Chats"_q);
}

BarneGramMedia::BarneGramMedia(
		QWidget *parent,
		not_null<Window::SessionController*> controller)
: Section(parent, controller) {
	setupContent();
}

void BarneGramMedia::setupContent() {
	const auto content = Ui::CreateChild<Ui::VerticalLayout>(this);
	build(content, kMediaMeta.build);
	Ui::ResizeFitChild(this, content);
}

rpl::producer<QString> BarneGramExtras::title() {
	return Value(Ru("Live-обои и экстры"), u"Live Wallpapers & Extras"_q);
}

BarneGramExtras::BarneGramExtras(
		QWidget *parent,
		not_null<Window::SessionController*> controller)
: Section(parent, controller) {
	setupContent();
}

void BarneGramExtras::setupContent() {
	const auto content = Ui::CreateChild<Ui::VerticalLayout>(this);
	build(content, kExtrasMeta.build);
	Ui::ResizeFitChild(this, content);
}

rpl::producer<QString> BarneGramMenu::title() {
	return Value(Ru("Меню и интерфейс"), u"Menu & Interface"_q);
}

BarneGramMenu::BarneGramMenu(
		QWidget *parent,
		not_null<Window::SessionController*> controller)
: Section(parent, controller) {
	setupContent();
}

void BarneGramMenu::setupContent() {
	const auto content = Ui::CreateChild<Ui::VerticalLayout>(this);
	build(content, kMenuMeta.build);
	Ui::ResizeFitChild(this, content);
}

Type BarneGramMediaId() {
	return BarneGramMedia::Id();
}

Type BarneGramExtrasId() {
	return BarneGramExtras::Id();
}

Type BarneGramMenuId() {
	return BarneGramMenu::Id();
}

} // namespace Settings
