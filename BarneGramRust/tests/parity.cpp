#include "barnegram_rust.h"

#include <algorithm>
#include <cassert>
#include <cmath>
#include <iostream>
#include <random>
#include <string>
#include <string_view>
#include <vector>

using namespace BarneGram::Rust;
using Id = unsigned long long;

void CheckSettings() {
	for (auto mask = 0; mask != 1024; ++mask) {
		const auto bit = [&](int n) { return (mask & (1 << n)) != 0; };
		const auto result = bg_ghost_active({
			bit(0), bit(1), bit(2), bit(3), bit(4),
			bit(5), bit(6), bit(7), bit(8), bit(9),
		});
		const auto expected = (bit(1) || !bit(0))
			&& (bit(3) || !bit(2))
			&& (bit(5) || !bit(4))
			&& (bit(7) || !bit(6))
			&& (bit(9) || bit(8));
		assert(result == expected);
	}
	for (auto mask = 0; mask != 128; ++mask) {
		const auto bit = [&](int n) { return (mask & (1 << n)) != 0; };
		const auto result = bg_filter_sender({
			bit(0), bit(1), bit(2), bit(3), bit(4), bit(5), bit(6),
		});
		auto shadow = false;
		const auto blocked = [&] {
			if (bit(3) && !bit(2)) {
				shadow = true;
				return true;
			}
			if (bit(4)) {
				return !bit(2);
			}
			shadow = bit(5);
			return bit(5) || bit(6);
		}();
		assert(result == (bit(0) && (shadow || bit(1)) && blocked));
	}
}

void CheckGrid() {
	assert(!bg_grid_peers(nullptr, 0, 40, 0));
	auto random = std::mt19937_64(1317);
	for (auto i = 0; i != 5000; ++i) {
		auto actual = std::vector<Id>(random() % 100);
		for (auto &id : actual) {
			id = random() % 54;
		}
		auto expected = std::vector<Id>();
		for (const auto id : actual) {
			if (id && std::find(expected.begin(), expected.end(), id) == expected.end()) {
				expected.push_back(id);
			}
			if (expected.size() == 40) {
				break;
			}
		}
		actual.resize(bg_grid_peers(actual.data(), actual.size(), 40, 0));
		assert(actual == expected);

		for (auto n = 0; n != 5; ++n) {
			const auto click = Id(random() % 55 + 1);
			std::erase(expected, click);
			expected.insert(expected.begin(), click);
			if (expected.size() > 25) {
				expected.resize(25);
			}
			actual.push_back(0);
			actual.resize(bg_grid_peers(actual.data(), actual.size(), 25, click));
			assert(actual == expected);
		}
	}

	for (auto w = -5; w < 1600; ++w) {
		for (auto c = 0; c <= 120; ++c) {
			const auto raw = int(std::round(double(w - 12) / std::max(c, 1)));
			assert(bg_grid_fit(w, 12, c, 2, 6) == std::clamp(raw, 2, 6));
		}
		const auto oldMax = std::min(550, std::max(320, w - 360));
		for (const auto saved : { -1, 0, 320, 420, 550, 630 }) {
			assert(bg_info_width(w, saved, 320, 550, 360)
				== std::clamp(saved, 320, oldMax));
		}
	}
	for (auto n = 0; n < 20; ++n) {
		for (auto m = 0; m < 20; ++m) {
			assert(bg_grid_columns(n, m, 2, 6) == std::clamp(std::max(n, m), 2, 6));
		}
	}
}

void CheckLanguage() {
	using namespace std::literals;
	const auto choices = { ""sv, "en"sv, "es"sv, "ru"sv, "uk"sv, "be"sv,
		"en-us"sv, "en-gb"sv, "ru-custom"sv, "zh-hans"sv, "pt-br"sv, "pt"sv };
	for (const auto locale : choices) {
		const auto base = locale.substr(0, locale.find('-'));
		const auto prefix = std::string(base) + "-";
		for (const auto code : choices) {
			const auto rank = (code == locale) ? 3 : (code == base) ? 2 : code.starts_with(prefix);
			assert(bg_language_priority(View(locale), View(code)) == rank);
			const auto russian = [](std::string_view code) {
				const auto primary = code.substr(0, code.find('-'));
				return primary == "ru" || primary == "uk" || primary == "be";
			};
			assert(bg_russian_text(View(locale), View(code)) == (russian(locale) || russian(code)));
		}
	}
	assert(bg_language_prefix(View("pt-br"sv)) == 2);
	assert(bg_language_prefix(View("zh-hant-raw"sv)) == 7);
	assert(bg_language_prefix(View("zh-hans-beta"sv)) == 7);
	assert(bg_language_prefix(View("pt-pt"sv)) == 0);
}

int main() {
	using namespace std::literals;
	CheckSettings();
	CheckGrid();
	CheckLanguage();
	assert(bg_mute_remaining(1300, 1200) == 100);
	assert(bg_mute_remaining(1200, 1200) == 0);
	assert(bg_unmute_delay(-1000) == 100);
	assert(bg_unmute_delay(1800000) == 1800000);
	assert(bg_unmute_delay(90000000) == 86400000);
	assert(bg_recent_post_kept(1, 1, 100, 100));
	assert(!bg_recent_post_kept(1, 1, 99, 100));
	assert(bg_recent_post_time(0, 40) == 40000);
	assert(bg_recent_post_time(40033, 40) == 40033);
	assert(bg_update_available(View("v1.1.0"sv), View("1.0.0"sv)));
	assert(!bg_update_available(View("v1.1.0v"sv), View("1.1.0"sv)));
	assert(bg_update_available(View("v1.1.0-b2"sv), View("1.1.0-b1"sv)));
	assert(!bg_update_available(View("v1.1.0-b1"sv), View("1.1.0-b2"sv)));
	assert(bg_update_available(View("v1.1.0"sv), View("1.1.0-b2"sv)));
	assert(!bg_update_available(View("v1.1.0-b2"sv), View("1.1.0"sv)));
	assert(bg_release_allowed(View("v1.1.0-b2"sv), true, true));
	assert(!bg_release_allowed(View("v1.1.0-b2"sv), true, false));
	assert(bg_release_allowed(View("v1.0.0"sv), false, false));
	assert(!bg_release_allowed(View("v1.1.0-b2"sv), false, false));
	assert(bg_setup_rank(View("barnegram-1.1.0-x64-setup.exe"sv)) == 2);
	assert(bg_setup_rank(View("barnegram-1.1.0-arm64-setup.exe"sv)) == 0);
	std::cout << "Desktop C++ and Rust parity tests passed.\n";
}
