/*
This file is part of BarneGram,
a custom Telegram Desktop client fork.
*/
#include "barnegram/barnegram_lang.h"

#include "core/application.h"

#include <QtCore/QLocale>

#include <rpl/rpl.h>

namespace BarneGram::Tr {

bool IsRussian() {
	if (!Core::IsAppLaunched()) {
		const auto language = QLocale::system().language();
		return language == QLocale::Russian
			|| language == QLocale::Ukrainian
			|| language == QLocale::Belarusian;
	}
	const auto id = ::Lang::Id();
	return id.startsWith(u"ru"_q, Qt::CaseInsensitive)
		|| id.isEmpty()
		|| id.startsWith(u"be"_q, Qt::CaseInsensitive)
		|| id.startsWith(u"uk"_q, Qt::CaseInsensitive);
}

QString Get(const QString &ru, const QString &en) {
	return IsRussian() ? ru : en;
}

rpl::producer<QString> Value(const QString &ru, const QString &en) {
	return rpl::single(Get(ru, en))
		| rpl::then(::Lang::Updated() | rpl::map([=] { return Get(ru, en); }));
}

} // namespace BarneGram::Tr

namespace BarneGram {

const QString &HiddenUserName() {
	static const auto kRu = QString::fromUtf8("Скрытый пользователь");
	static const auto kEn = QString::fromUtf8("Hidden User");
	return Tr::IsRussian() ? kRu : kEn;
}

} // namespace BarneGram
