# BarneGram Desktop с модулями Rust

В ветке `main` модули Rust встроены в полную версию BarneGram Desktop. Вход, чаты, группы, каналы, звонки, медиа, темы, прокси и настройки AyuGram обслуживают штатные компоненты Telegram Desktop. Нет отдельной формы API ID и API Hash, тестовых диалогов или дополнительного формата сессий.

Перенос на Rust идёт по частям. Qt пока отвечает за интерфейс. Код C++ по-прежнему управляет сетью, хранением данных, уведомлениями и жизненным циклом приложения. Rust получает только значения, нужные конкретной функции. Обе части входят в один исполняемый файл.

| Модуль Rust | Что в нём выполняется |
| --- | --- |
| `ayu.rs` | Определение режима невидимки с учётом зафиксированных параметров и фильтрация сообщений по отправителю |
| `chat_grid.rs` | Расчёт числа колонок, обработка избранного и порядка записей быстрого поиска |
| `language.rs` | Выбор языкового пакета и сопоставление кодов языка для настроек AyuGram |
| `notifications.rs` | Расчёт оставшегося времени отключения уведомлений и задержки таймера |
| `recent_posts.rs` | Отбор, время сортировки и ширина боковой панели недавних публикаций |
| `updates.rs` | Сопоставление версий и выбор совместимого установщика |

## Проверки

Из корня репозитория запустите

```sh
bash BarneGramRust/tests/check.sh
```

Тесты требуют Rust 1.85 или новее, Cargo и компилятор C++20. Для проверки границы между языками используются вызовы тех же функций, которые подключены к клиенту. Личные данные не нужны.

## Сборка

Клонируйте ветку со всеми подмодулями. Укажите два параметра приложения Telegram при сборке, как описано в [документации](../docs/api_credentials.md). Не сохраняйте их в исходниках и не публикуйте рабочий каталог сборки.

### Linux x86-64

Понадобятся Docker, Python 3 и Jinja2. Из корня репозитория подготовьте окружение и соберите клиент. Если нужен только тестовый запуск, укажите `BUILD_KIND=test` вместо `BUILD_KIND=release`.

```sh
git submodule update --init --recursive
DEBUG= LTO= JOBS=4 bash Telegram/build/prepare/linux.sh
docker run --rm -u "$(id -u):$(id -g)" -v "$PWD:/usr/src/tdesktop" \
    -e CONFIG=Release -e BUILD_KIND=release -e TDESKTOP_API_ID -e TDESKTOP_API_HASH \
    tdesktop:centos_env bash BarneGramRust/build-linux.sh
bash BarneGramRust/package-linux.sh
```

Запускайте `out/Release/BarneGram` или распакуйте архив из `dist`. Оставьте папку `TelegramHelpers` и файл `Updater` рядом с программой. Чтобы использовать отдельный профиль при проверке, создайте пустой каталог и запустите `BarneGram -workdir /путь/к/каталогу`.

### Windows x64

Следуйте [инструкции для Windows](../docs/building-win.md). Для сборки установщика из командной строки Visual Studio x64 выполните

```bat
python Telegram\build\build_barnegram.py --prepare --installer
```

CMake использует компилятор Rust из подготовленного каталога `ThirdParty` или из PATH. Модуль связывается с обычной целью `Telegram`.

### GitHub Actions

Откройте [сборку Windows x64](https://github.com/Barn4FN/BarneGram/actions/workflows/barnegram-windows.yml), выберите ветку `main` и режим `release`. Используются существующие секреты `TDESKTOP_API_ID` и `TDESKTOP_API_HASH`. После проверки установки в разделе **Artifacts** появится `BarneGram-x64-release` с установщиком, идентификатором коммита и контрольной суммой. Подробности публикации в [инструкции для Windows](../docs/building-win.md).

Лицензия GPL-3.0-or-later. См. [LICENSE](../LICENSE) и [LEGAL](../LEGAL).
