// This is the source code of BarneGram for Desktop.
//
// We do not and cannot prevent the use of our code,
// but be respectful and credit the original author.
//
// Copyright @Radolyn, 2026
#pragma once

#include "rpl/lifetime.h"

#include <QtCore/QJsonDocument>
#include <QtNetwork/QNetworkAccessManager>
#include <QtNetwork/QNetworkReply>

class AyuLanguage : public QObject {
	Q_OBJECT
	Q_DISABLE_COPY(AyuLanguage)

public:
	AyuLanguage();

private:
	void reloadLanguage();
	void fetchLanguage(const QString &id, const QString &baseId);
	void applyLanguageJson(const QJsonDocument &doc);
	void fetchFinished(not_null<QNetworkReply*> reply);
	void loadCachedLanguage();
	void saveCachedLanguage(const QByteArray &json, const QString &langId);
	[[nodiscard]] QString getCacheDir() const;
	[[nodiscard]] QString getCachePath(const QString &langId) const;

	QNetworkAccessManager _networkManager;
	QNetworkReply *_chkReply = nullptr;
	bool _needFallback = false;
	QString _currentLangId;
	rpl::lifetime _lifetime;

};
