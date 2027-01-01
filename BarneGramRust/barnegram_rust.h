#pragma once

#include <cstddef>
#include <cstdint>

namespace BarneGram::Rust {

struct Bytes {
	const char *data;
	std::size_t size;
};

template <typename String>
[[nodiscard]] inline Bytes View(const String &value) {
	return { value.data(), static_cast<std::size_t>(value.size()) };
}

struct GhostOptions {
	bool messages, messagesLocked;
	bool stories, storiesLocked;
	bool online, onlineLocked;
	bool upload, uploadLocked;
	bool offlineAfterOnline, offlineLocked;
};

struct FilterOptions {
	bool enabled, hideBlocked, directDialog;
	bool senderHidden, senderBlocked;
	bool originalHidden, originalBlocked;
};

static_assert(sizeof(GhostOptions) == 10 && sizeof(FilterOptions) == 7);
static_assert(sizeof(unsigned long long) == 8);

extern "C" {

bool bg_ghost_active(GhostOptions options) noexcept;
bool bg_filter_sender(FilterOptions options) noexcept;

int bg_grid_columns(int preferred, int temporary, int low, int high) noexcept;
int bg_grid_fit(int width, int padding, int cell, int low, int high) noexcept;
std::size_t bg_grid_peers(
	unsigned long long *data,
	std::size_t size,
	std::size_t limit,
	unsigned long long promote) noexcept;

bool bg_russian_text(Bytes id, Bytes base) noexcept;
std::uint8_t bg_language_priority(Bytes locale, Bytes code) noexcept;
std::size_t bg_language_prefix(Bytes id) noexcept;

std::int64_t bg_mute_remaining(std::int64_t until, std::int64_t now) noexcept;
int bg_unmute_delay(std::int64_t milliseconds) noexcept;

bool bg_recent_post_kept(
	std::uint64_t channel,
	std::int64_t message,
	std::int64_t viewed,
	std::int64_t cutoff) noexcept;
std::int64_t bg_recent_post_time(std::int64_t millis, std::int64_t seconds) noexcept;
int bg_info_width(int total, int saved, int low, int high, int remaining) noexcept;

bool bg_update_available(Bytes latest, Bytes current) noexcept;
bool bg_release_allowed(Bytes tag, bool prerelease, bool allow_beta) noexcept;
std::uint8_t bg_setup_rank(Bytes name) noexcept;

} // extern "C"
} // namespace BarneGram::Rust
