#pragma once

#include "base/basic_types.h"

class PeerData;

namespace Window {
class SessionController;
} // namespace Window

namespace BarneGram::QuoteCreator {

[[nodiscard]] bool IsEnabled();
void SetEnabled(bool enabled);

void ShowQuoteCreatorBox(
	not_null<Window::SessionController*> controller,
	not_null<PeerData*> peer);

} // namespace BarneGram::QuoteCreator
