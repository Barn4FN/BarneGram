// This is the source code of BarneGram for Desktop.
//
// BarneGram settings UI.
// BarneGram by Radolyn Labs.
//
// This file is part of BarneGram, a fork of Telegram Desktop.
// Licensed under GPLv3.
#pragma once

#include "settings/settings_common.h"
#include "settings/settings_common_session.h"

namespace Window {
class SessionController;
} // namespace Window

namespace Settings {

class BarneGramMedia : public Section<BarneGramMedia> {
public:
	BarneGramMedia(
		QWidget *parent,
		not_null<Window::SessionController*> controller);

	[[nodiscard]] rpl::producer<QString> title() override;

private:
	void setupContent();
};

class BarneGramExtras : public Section<BarneGramExtras> {
public:
	BarneGramExtras(
		QWidget *parent,
		not_null<Window::SessionController*> controller);

	[[nodiscard]] rpl::producer<QString> title() override;

private:
	void setupContent();
};

class BarneGramMenu : public Section<BarneGramMenu> {
public:
	BarneGramMenu(
		QWidget *parent,
		not_null<Window::SessionController*> controller);

	[[nodiscard]] rpl::producer<QString> title() override;

private:
	void setupContent();
};

[[nodiscard]] Type BarneGramMediaId();
[[nodiscard]] Type BarneGramExtrasId();
[[nodiscard]] Type BarneGramMenuId();

} // namespace Settings
