/*
This file is part of BarneGram,
a custom Telegram Desktop client fork.
*/
#pragma once

#include <QtCore/QString>
#include <rpl/producer.h>

namespace Window {
class SessionController;
} // namespace Window

namespace BarneGram {

inline constexpr auto kGitHubRepo = "Barn4FN/BarneGram";
inline constexpr auto kReleasesUrl = "https://github.com/Barn4FN/BarneGram/releases";

void CheckForUpdates(Window::SessionController *controller, bool silent = false);
void OpenAvailableUpdate(Window::SessionController *controller);
[[nodiscard]] bool HasAvailableUpdate();
[[nodiscard]] QString AvailableUpdateTag();
[[nodiscard]] rpl::producer<> AvailableUpdateChanges();
void CleanOldUpdateFiles();

} // namespace BarneGram
