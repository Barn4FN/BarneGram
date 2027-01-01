/*
This file is part of BarneGram,
a custom Telegram Desktop client fork.
*/
#include "barnegram/barnegram_updater.h"
#include "barnegram_rust.h"

#include "barnegram/barnegram_lang.h"
#include "barnegram/barnegram_settings.h"
#include "core/application.h"
#include "core/click_handler_types.h"
#include "core/version.h"
#include "lang/lang_keys.h"
#include "settings.h"
#include "ui/layers/generic_box.h"
#include "ui/widgets/buttons.h"
#include "ui/widgets/labels.h"
#include "window/window_session_controller.h"

#include "styles/style_boxes.h"
#include "styles/style_layers.h"
#include "styles/style_widgets.h"

#include <QtCore/QCryptographicHash>
#include <QtCore/QDir>
#include <QtCore/QFile>
#include <QtCore/QFileInfo>
#include <QtCore/QJsonArray>
#include <QtCore/QJsonDocument>
#include <QtCore/QJsonObject>
#include <QtCore/QPointer>
#include <QtCore/QProcess>
#include <QtNetwork/QNetworkAccessManager>
#include <QtNetwork/QNetworkReply>
#include <QtNetwork/QNetworkRequest>
#include <memory>
#include <optional>
#include <rpl/event_stream.h>

namespace BarneGram {

void CleanOldUpdateFiles() {
	const auto dir = cWorkingDir() + u"tupdates/barnegram"_q;
	if (QDir(dir).exists()) {
		QDir(dir).removeRecursively();
	}
}

namespace {

[[nodiscard]] QString Ru(const char *utf8) {
	return QString::fromUtf8(utf8);
}

[[nodiscard]] QByteArray VersionBytes(const QString &tag) {
	auto result = QByteArray();
	result.reserve(tag.size());
	for (const auto ch : tag.trimmed()) {
		const auto latin = ch.toLatin1();
		result.append(latin ? latin : (ch.isDigit() ? char(0) : '?'));
	}
	return result;
}

struct ReleaseAsset {
	QString name;
	QString url;
	qint64 size = 0;
	QString digest;
};

struct ReleaseInfo {
	QString tag;
	QString name;
	QString body;
	QString htmlUrl;
	ReleaseAsset asset;
	bool prerelease = false;
};

rpl::event_stream<> &UpdateStateChanges() {
	static auto result = rpl::event_stream<>();
	return result;
}

[[nodiscard]] ReleaseAsset ParseAsset(const QJsonObject &object) {
	return {
		.name = object.value(u"name"_q).toString(),
		.url = object.value(u"browser_download_url"_q).toString(),
		.size = object.value(u"size"_q).toInteger(),
		.digest = object.value(u"digest"_q).toString(),
	};
}

[[nodiscard]] ReleaseAsset SelectAsset(const QJsonArray &assets) {
	ReleaseAsset fallback;
	for (const auto &value : assets) {
		const auto object = value.toObject();
		const auto name = object.value(u"name"_q).toString().toLower();
		const auto rank = Rust::bg_setup_rank(Rust::View(name.toUtf8()));
		if (!rank) {
			continue;
		}
		const auto parsed = ParseAsset(object);
		if (!parsed.url.isEmpty() && rank == 2) {
			return parsed;
		}
		if (fallback.url.isEmpty()) {
			fallback = parsed;
		}
	}
	return fallback;
}

[[nodiscard]] bool DigestMatches(const QString &path, QString expected) {
	expected = expected.trimmed().toLower();
	if (expected.startsWith(u"sha256:"_q)) {
		expected = expected.mid(7);
	}
	if (expected.isEmpty()) {
		return true;
	}
	auto file = QFile(path);
	if (!file.open(QIODevice::ReadOnly)) {
		return false;
	}
	auto hash = QCryptographicHash(QCryptographicHash::Sha256);
	hash.addData(&file);
	return QString::fromLatin1(hash.result().toHex()) == expected;
}

[[nodiscard]] bool LaunchInstallerAndQuit(
		const QString &installerPath,
		QString *error) {
#ifdef Q_OS_WIN
	const auto escape = [](QString value) {
		return value.replace(u"'"_q, u"''"_q);
	};
	const auto currentExe = QDir::toNativeSeparators(cExeDir() + cExeName());
	const auto appData = QDir::fromNativeSeparators(
		qEnvironmentVariable("APPDATA"));
	const auto installedExe = QDir::toNativeSeparators(
		appData
			+ u"/BarneGram Desktop/"_q
			+ QString::fromLatin1(AppFile)
			+ u".exe"_q);
	const auto script = QString(
		"Start-Sleep -Milliseconds 800; "
		"$p = Start-Process -FilePath '%1' -ArgumentList "
		"'/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/CLOSEAPPLICATIONS' "
		"-Wait -PassThru; "
		"if ($p.ExitCode -eq 0) { "
		"$exe = '%2'; "
		"if (!(Test-Path -LiteralPath $exe)) { $exe = '%3' }; "
		"if (Test-Path -LiteralPath $exe) { Start-Process -FilePath $exe } "
		"}")
		.arg(escape(QDir::toNativeSeparators(installerPath)))
		.arg(escape(installedExe))
		.arg(escape(currentExe));
	const auto utf16 = script.toStdWString();
	const auto bytes = QByteArray(
		reinterpret_cast<const char*>(utf16.data()),
		int(utf16.size() * sizeof(wchar_t)));
	const auto encoded = QString::fromLatin1(bytes.toBase64());
	const auto started = QProcess::startDetached(
		u"powershell.exe"_q,
		{
			u"-NoProfile"_q,
			u"-NonInteractive"_q,
			u"-WindowStyle"_q,
			u"Hidden"_q,
			u"-EncodedCommand"_q,
			encoded,
		});
	if (started) {
		cSetRestarting(false);
		Core::Quit();
		return true;
	}
#else
	Q_UNUSED(installerPath);
#endif
	if (error) {
		*error = Tr::Get(
			Ru("Не удалось запустить установщик обновления."),
			u"Failed to launch the update installer."_q);
	}
	return false;
}

struct DownloadSession {
	QPointer<QNetworkReply> reply;
	std::unique_ptr<QFile> file;
	QString downloadPath;
	QString digest;
	qint64 expectedSize = 0;
	bool readyToInstall = false;
};

class UpdateManager final : public QObject {
public:
	static UpdateManager &instance() {
		static auto manager = UpdateManager();
		return manager;
	}

	void check(base::weak_ptr<Window::SessionController> weakController, bool silent) {
		if (_inProgress) {
			if (!silent) {
				if (const auto controller = weakController.get()) {
					controller->showToast(Tr::Get(
						Ru("Проверка обновлений уже выполняется..."),
						u"Update check is already in progress..."_q));
				}
			}
			return;
		}
		_inProgress = true;
		if (!_network) {
			_network = std::make_unique<QNetworkAccessManager>(this);
		}

		const auto url = QUrl(u"https://api.github.com/repos/%1/releases?per_page=30"_q
			.arg(QString::fromLatin1(kGitHubRepo)));
		auto request = QNetworkRequest(url);
		request.setAttribute(
			QNetworkRequest::RedirectPolicyAttribute,
			QNetworkRequest::NoLessSafeRedirectPolicy);
		request.setRawHeader(
			"User-Agent",
			QByteArray("BarneGram-") + BarneGramFullVersion);
		request.setRawHeader("Accept", "application/vnd.github+json");
		request.setTransferTimeout(15000);

		const auto reply = _network->get(request);
		connect(reply, &QNetworkReply::finished, this, [=]() {
			_inProgress = false;
			reply->deleteLater();

			const auto controller = weakController.get();
			if (reply->error() != QNetworkReply::NoError) {
				if (!silent && controller) {
					controller->showToast(Tr::Get(
						Ru("Не удалось проверить обновления. Проверьте соединение с интернетом."),
						u"Failed to check for updates. Check your internet connection."_q));
				}
				return;
			}

			auto parseError = QJsonParseError();
			const auto document = QJsonDocument::fromJson(
				reply->readAll(),
				&parseError);
			if (parseError.error != QJsonParseError::NoError
				|| !document.isArray()) {
				if (!silent && controller) {
					controller->showToast(Tr::Get(
						Ru("Ошибка обработки ответа от GitHub."),
						u"Error parsing response from GitHub."_q));
				}
				return;
			}

			const auto allowBeta = Settings::instance().betaUpdates();
			auto best = std::optional<ReleaseInfo>();
			for (const auto &value : document.array()) {
				const auto object = value.toObject();
				if (object.value(u"draft"_q).toBool()) {
					continue;
				}
				const auto tag = object.value(u"tag_name"_q).toString();
				if (tag.isEmpty()) {
					continue;
				}
				const auto prerelease = object.value(u"prerelease"_q).toBool();
				if (!Rust::bg_release_allowed(
						Rust::View(VersionBytes(tag)),
						prerelease,
						allowBeta)) {
					continue;
				}
				if (best && !Rust::bg_update_available(
						Rust::View(VersionBytes(tag)),
						Rust::View(VersionBytes(best->tag)))) {
					continue;
				}
				auto info = ReleaseInfo();
				info.tag = tag;
				info.name = object.value(u"name"_q).toString();
				info.htmlUrl = object.value(u"html_url"_q).toString();
				info.body = object.value(u"body"_q).toString();
				info.asset = SelectAsset(object.value(u"assets"_q).toArray());
				info.prerelease = prerelease || tag.contains(u'-');
				best = std::move(info);
			}

			if (best && Rust::bg_update_available(
					Rust::View(VersionBytes(best->tag)),
					Rust::View(QByteArray(BarneGramFullVersion)))) {
				const auto release = *best;
				setAvailable(release);
				if (!silent && controller) {
					showUpdateBox(controller, release);
				}
			} else {
				const auto empty = !best.has_value();
				setAvailable(std::nullopt);
				if (!silent && controller) {
					controller->showToast(empty
						? Tr::Get(
							Ru("На GitHub пока нет опубликованных релизов BarneGram."),
							u"No BarneGram releases published on GitHub yet."_q)
						: Tr::Get(
							Ru("У вас установлена последняя версия BarneGram (v%1).")
								.arg(QString::fromLatin1(BarneGramFullVersion)),
							u"You have the latest BarneGram version (v%1)."_q
								.arg(QString::fromLatin1(BarneGramFullVersion))));
				}
			}
		});
	}

	void openAvailable(base::weak_ptr<Window::SessionController> weakController) {
		if (const auto controller = weakController.get()) {
			if (_hasAvailable) {
				showUpdateBox(controller, _available);
			} else {
				check(weakController, false);
			}
		}
	}

	[[nodiscard]] bool hasAvailable() const {
		return _hasAvailable;
	}

	[[nodiscard]] QString availableTag() const {
		return _hasAvailable ? _available.tag : QString();
	}

private:
	void setAvailable(std::optional<ReleaseInfo> release) {
		const auto changed = _hasAvailable != release.has_value()
			|| (release && _available.tag != release->tag);
		if (release) {
			_available = std::move(*release);
			_hasAvailable = true;
		} else {
			_available = ReleaseInfo();
			_hasAvailable = false;
		}
		if (changed) {
			UpdateStateChanges().fire({});
		}
	}

	void showUpdateBox(
			not_null<Window::SessionController*> controller,
			const ReleaseInfo &release) {
		controller->show(Box([=](not_null<Ui::GenericBox*> box) {
			box->setWidth(st::boxWideWidth);
			box->setTitle(Tr::Value(
				Ru("Доступно обновление BarneGram!"),
				u"BarneGram update available!"_q));

			const auto tagText = release.tag.startsWith(
				u"v"_q,
				Qt::CaseInsensitive)
				? release.tag
				: (u"v"_q + release.tag);
			auto versionInfo = Tr::Get(
				Ru("Найдена новая версия: %1 (текущая: v%2)"),
				u"New version available: %1 (current: v%2)"_q)
				.arg(tagText)
				.arg(QString::fromLatin1(BarneGramFullVersion));
			if (!release.name.isEmpty() && release.name != release.tag) {
				versionInfo += u"\n"_q + release.name;
			}
			if (release.asset.size > 0) {
				const auto mb = double(release.asset.size) / (1024.0 * 1024.0);
				versionInfo += u"\n"_q + Tr::Get(
					Ru("Размер обновления: ~%1 МБ")
						.arg(QString::number(mb, 'f', 1)),
					u"Update size: ~%1 MB"_q
						.arg(QString::number(mb, 'f', 1)));
			}

			box->addRow(
				object_ptr<Ui::FlatLabel>(box, versionInfo, st::boxLabel),
				st::boxRowPadding);

			if (!release.body.trimmed().isEmpty()) {
				const auto cleanBody = release.body.left(600)
					+ (release.body.length() > 600 ? u"..."_q : QString());
				box->addRow(
					object_ptr<Ui::FlatLabel>(box, cleanBody, st::boxDividerLabel),
					st::boxRowPadding);
			}

			const auto statusLabel = box->addRow(
				object_ptr<Ui::FlatLabel>(box, QString(), st::boxDividerLabel),
				st::boxRowPadding);
			statusLabel->hide();

			const auto weakStatus = QPointer<Ui::FlatLabel>(statusLabel);
			const auto session = std::make_shared<DownloadSession>();
			const auto weakActionBtn = std::make_shared<QPointer<Ui::RoundButton>>();
			const auto hasAsset = !release.asset.url.isEmpty();

			const auto actionBtn = box->addButton(
				hasAsset
					? Tr::Value(u"Скачать и обновить"_q, u"Download & Update"_q)
					: Tr::Value(
						Ru("Открыть страницу релиза"),
						u"Open release page"_q),
				[=]() {
					const auto btn = weakActionBtn ? weakActionBtn->data() : nullptr;
					const auto status = weakStatus.data();

					if (session->readyToInstall) {
						if (btn) {
							btn->setEnabled(false);
						}
						if (status) {
							status->setText(Tr::Get(
								Ru("Установка обновления и перезапуск..."),
								u"Installing update and restarting..."_q));
							status->show();
						}
						auto error = QString();
						if (!LaunchInstallerAndQuit(session->downloadPath, &error)) {
							if (status) {
								status->setText(error);
								status->show();
							}
							if (btn) {
								btn->setEnabled(true);
								btn->setText(Tr::Value(
									Ru("Попробовать снова"),
									u"Try again"_q));
							}
						}
						return;
					}

					if (!hasAsset) {
						UrlClickHandler::Open(release.htmlUrl.isEmpty()
							? QString::fromLatin1(kReleasesUrl)
							: release.htmlUrl);
						box->closeBox();
						return;
					}

					if (btn) {
						btn->setEnabled(false);
						btn->setText(Tr::Value(u"Загрузка..."_q, u"Downloading..."_q));
					}
					if (status) {
						status->setText(Tr::Get(
							Ru("Подключение к серверу обновлений..."),
							u"Connecting to update server..."_q));
						status->show();
					}

					const auto updateDir = cWorkingDir() + u"tupdates/barnegram/"_q;
					QDir().mkpath(updateDir);

					const auto fileName = QFileInfo(release.asset.name).fileName();
					session->downloadPath = updateDir + (fileName.isEmpty()
						? (QString::fromLatin1(AppFile) + u"-setup.exe"_q)
						: fileName);
					session->digest = release.asset.digest;
					session->expectedSize = release.asset.size;

					QFile::remove(session->downloadPath);
					session->file = std::make_unique<QFile>(session->downloadPath);
					if (!session->file->open(QIODevice::WriteOnly)) {
						if (status) {
							status->setText(Tr::Get(
								Ru("Ошибка: не удалось создать временный файл."),
								u"Error: failed to create temporary file."_q));
						}
						if (btn) {
							btn->setEnabled(true);
							btn->setText(Tr::Value(
								Ru("Попробовать снова"),
								u"Try again"_q));
						}
						return;
					}

					auto request = QNetworkRequest(QUrl(release.asset.url));
					request.setAttribute(
						QNetworkRequest::RedirectPolicyAttribute,
						QNetworkRequest::NoLessSafeRedirectPolicy);
					request.setRawHeader(
						"User-Agent",
						QByteArray("BarneGram-") + BarneGramFullVersion);

					const auto reply = _network->get(request);
					session->reply = reply;

					connect(reply, &QNetworkReply::readyRead, this, [=]() {
						if (session->file && session->file->isOpen()) {
							session->file->write(reply->readAll());
						}
					});

					connect(
						reply,
						&QNetworkReply::downloadProgress,
						this,
						[=](qint64 received, qint64 total) {
							if (const auto label = weakStatus.data()) {
								const auto receivedMb = double(received)
									/ (1024.0 * 1024.0);
								if (total > 0) {
									const auto totalMb = double(total)
										/ (1024.0 * 1024.0);
									const auto percent = int((received * 100) / total);
									label->setText(Tr::Get(
										Ru("Загрузка: %1 / %2 МБ (%3%)")
											.arg(QString::number(receivedMb, 'f', 1))
											.arg(QString::number(totalMb, 'f', 1))
											.arg(percent),
										u"Downloading: %1 / %2 MB (%3%)"_q
											.arg(QString::number(receivedMb, 'f', 1))
											.arg(QString::number(totalMb, 'f', 1))
											.arg(percent)));
								} else {
									label->setText(Tr::Get(
										Ru("Загружено: %1 МБ...")
											.arg(QString::number(receivedMb, 'f', 1)),
										u"Downloaded: %1 MB..."_q
											.arg(QString::number(receivedMb, 'f', 1))));
								}
							}
						});

					connect(reply, &QNetworkReply::finished, this, [=]() {
						reply->deleteLater();
						if (session->file && session->file->isOpen()) {
							if (reply->bytesAvailable() > 0) {
								session->file->write(reply->readAll());
							}
							session->file->flush();
							session->file->close();
						}

						const auto activeBtn = weakActionBtn
							? weakActionBtn->data()
							: nullptr;
						const auto label = weakStatus.data();

						if (reply->error() != QNetworkReply::NoError) {
							QFile::remove(session->downloadPath);
							if (reply->error() == QNetworkReply::OperationCanceledError) {
								return;
							}
							if (label) {
								label->setText(Tr::Get(
									Ru("Ошибка загрузки: %1")
										.arg(reply->errorString()),
									u"Download error: %1"_q
										.arg(reply->errorString())));
							}
							if (activeBtn) {
								activeBtn->setEnabled(true);
								activeBtn->setText(Tr::Value(
									Ru("Попробовать снова"),
									u"Try again"_q));
							}
							return;
						}

						const auto info = QFileInfo(session->downloadPath);
						const auto sizeValid = info.exists()
							&& info.size() >= 1024 * 1024
							&& (session->expectedSize <= 0
								|| info.size() == session->expectedSize);
						const auto digestValid = sizeValid
							&& (session->digest.isEmpty()
								|| DigestMatches(session->downloadPath, session->digest));
						if (!sizeValid || !digestValid) {
							QFile::remove(session->downloadPath);
							if (label) {
								label->setText(digestValid || !sizeValid
									? Tr::Get(
										Ru("Ошибка: загруженный файл повреждён или не полон."),
										u"Error: downloaded file is damaged or incomplete."_q)
									: Tr::Get(
										Ru("Ошибка: контрольная сумма обновления не совпадает."),
										u"Error: update checksum mismatch."_q));
							}
							if (activeBtn) {
								activeBtn->setEnabled(true);
								activeBtn->setText(Tr::Value(
									Ru("Попробовать снова"),
									u"Try again"_q));
							}
							return;
						}

						session->readyToInstall = true;
						if (label) {
							label->setText(Tr::Get(
								Ru("Обновление загружено и готово к установке.\nНажмите кнопку ниже, чтобы установить его и перезапустить BarneGram."),
								u"Update downloaded and ready to install.\nClick the button below to install it and restart BarneGram."_q));
						}
						if (activeBtn) {
							activeBtn->setEnabled(true);
							activeBtn->setText(Tr::Value(
								Ru("Установить и перезапустить"),
								u"Install & Restart"_q));
						}
					});
				});
			*weakActionBtn = actionBtn;

			box->addLeftButton(tr::lng_cancel(), [=] {
				if (session->reply) {
					session->reply->abort();
				}
				box->closeBox();
			});

			box->lifetime().add([=] {
				if (session->reply) {
					session->reply->abort();
				}
			});
		}));
	}

	std::unique_ptr<QNetworkAccessManager> _network;
	bool _inProgress = false;
	bool _hasAvailable = false;
	ReleaseInfo _available;
};

} // namespace

void CheckForUpdates(Window::SessionController *controller, bool silent) {
	if (!controller) {
		return;
	}
	UpdateManager::instance().check(base::make_weak(controller), silent);
}

void OpenAvailableUpdate(Window::SessionController *controller) {
	if (!controller) {
		return;
	}
	UpdateManager::instance().openAvailable(base::make_weak(controller));
}

bool HasAvailableUpdate() {
	return UpdateManager::instance().hasAvailable();
}

QString AvailableUpdateTag() {
	return UpdateManager::instance().availableTag();
}

rpl::producer<> AvailableUpdateChanges() {
	return UpdateStateChanges().events();
}

} // namespace BarneGram
