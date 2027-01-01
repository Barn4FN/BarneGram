"""Run with Python 3.10+ from a checkout. No Telegram account is needed."""

from pathlib import Path
import re
import unittest
import xml.etree.ElementTree as ET


TELEGRAM = Path(__file__).resolve().parents[1]
RESOURCES = TELEGRAM / "Resources"
LANGS = RESOURCES / "langs"
SRC = TELEGRAM / "SourceFiles"
LINE = re.compile(r'"([\w#]+)"\s*=\s*"((?:[^"\\]|\\[n"\\])*)";')
TAGS = re.compile(r"\{\w+\}")
PLURALS = {"one", "few", "many", "other"}


def read(path):
    return path.read_text(encoding="utf-8")


def phrases(filename, prefix=None):
    result = {}
    for number, line in enumerate(read(LANGS / filename).splitlines(), 1):
        if prefix and not line.startswith(f'"{prefix}'):
            continue
        if not line.strip() or line.lstrip().startswith("//"):
            continue
        match = LINE.fullmatch(line)
        if not match:
            raise ValueError(f"{filename}:{number} invalid string")
        key, value = match.groups()
        if not value.strip() or key in result:
            raise ValueError(f"{filename}:{number} empty or duplicate {key}")
        result[key] = value
    return result


class BarneGramResources(unittest.TestCase):
    def check_translation(self, filename, prefix):
        original = phrases("lang.strings", prefix)
        translated = phrases(filename)
        for key, value in translated.items():
            with self.subTest(key=key):
                base, _, suffix = key.partition("#")
                if suffix:
                    self.assertIn(suffix, PLURALS)
                    for form in PLURALS:
                        self.assertIn(f"{base}#{form}", translated)
                reference = original[base + "#other" if suffix else key]
                self.assertCountEqual(TAGS.findall(reference), TAGS.findall(value))
                self.assertEqual(value.count("**"), reference.count("**"))
                self.assertEqual(value.count(r"\n"), reference.count(r"\n"))
        return set(translated), set(original)

    def test_ayu_settings_and_menu(self):
        actual, expected = self.check_translation("ayu_ru.strings", "ayu_")
        self.assertFalse(expected - actual, sorted(expected - actual))
        for key in ("AyuPreferences", "GhostModeToggle", "SReadMessages",
                    "CategoryGeneral", "CategoriesHeader", "LinksHeader"):
            text = phrases("ayu_ru.strings")["ayu_" + key]
            self.assertRegex(text, "[А-Яа-яЁё]")

    def test_login_and_reconnect(self):
        actual, _ = self.check_translation("intro_ru.strings", "lng_")
        bases = {k.partition("#")[0] for k in actual}
        sources = list((SRC / "intro").glob("intro_*.cpp"))
        sources.append(SRC / "window/window_connecting_widget.cpp")
        used = set()
        for source in sources:
            used.update(re.findall(r"\btr::(lng_\w+)", read(source)))
        self.assertIn("lng_start_msgs", used)
        self.assertFalse(used - bases, sorted(used - bases))

    def test_embedded_packs(self):
        qrc = RESOURCES / "qrc/ayu/ayu.qrc"
        group = ET.parse(qrc).find("./qresource[@prefix='/gui']")
        files = {item.attrib["alias"]: (qrc.parent / item.text).resolve()
                 for item in group}
        for filename in ("ayu_ru.strings", "intro_ru.strings"):
            key = "langs/" + filename
            self.assertEqual(files[key], LANGS / filename)
            self.assertIn(":/gui/" + key, read(SRC / "ayu/ayu_lang.cpp"))
        self.assertIn("qrc/ayu/ayu.qrc", read(TELEGRAM / "CMakeLists.txt"))

    def test_windows_version(self):
        header = read(SRC / "core/version.h")
        version = re.search(r'BarneGramVersion = "(\d+\.\d+\.\d+)"', header)[1]
        full = re.search(r'BarneGramFullVersion = "([^"]+)"', header)[1]
        self.assertRegex(full, r"^\d+\.\d+\.\d+(?:-b\d+)?$")
        self.assertEqual(full.split("-", 1)[0], version)
        setup = read(TELEGRAM / "build/setup.iss")
        self.assertIn(f'#define MyBarneGramVersion "{full}"', setup)
        self.assertIn(f'#define MyBarneGramNumericVersion "{version}"', setup)
        self.assertIn('MyDisplayName MyAppShortName + " v" + MyBarneGramVersion', setup)
        for field in ("AppVerName", "UninstallDisplayName", "VersionInfoProductName"):
            self.assertIn(field + "={#MyDisplayName}", setup)
        self.assertIn("AppVersion={#MyBarneGramVersion}", setup)
        self.assertIn("VersionInfoVersion={#MyBarneGramNumericVersion}.0", setup)
        app_id = re.search(r'AppId = "\{([^}]+)\}"', header)[1]
        self.assertIn(f'#define MyAppId "{app_id}"', setup)
        self.assertIn('DefaultDirName={userappdata}\\{#MyAppName}', setup)
        self.assertIn('#define MyAppName "BarneGram Desktop"', setup)
        for name in ("Telegram", "Updater"):
            resource = read(RESOURCES / "winrc" / (name + ".rc"))
            for prop in ("FILEVERSION", "PRODUCTVERSION"):
                self.assertIn(f"{prop} {version.replace('.', ',')},0", resource)
            for prop in ("FileVersion", "ProductVersion"):
                self.assertIn(f'VALUE "{prop}", "{version}.0"', resource)
            product = "BarneGram v" + full
            self.assertIn(f'VALUE "ProductName", "{product}"', resource)
            label = product if name == "Telegram" else product + " Updater"
            self.assertIn(f'VALUE "FileDescription", "{label}"', resource)


if __name__ == "__main__":
    unittest.main()
