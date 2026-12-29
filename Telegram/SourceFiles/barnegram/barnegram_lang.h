/*
This file is part of BarneGram,
a custom Telegram Desktop client fork.
*/
#pragma once

#include "lang/lang_keys.h"
#include "rpl/producer.h"
#include <QtCore/QString>

namespace BarneGram::Tr {

[[nodiscard]] bool IsRussian();

[[nodiscard]] QString Get(const QString &ru, const QString &en);

[[nodiscard]] rpl::producer<QString> Value(const QString &ru, const QString &en);

} // namespace BarneGram::Tr

namespace BarneGram {

[[nodiscard]] const QString &HiddenUserName();

} // namespace BarneGram
