use std::{env, fs, io, path::PathBuf};
use zeroize::Zeroizing;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    Ru,
    En,
}

impl Language {
    pub fn from_locale(locale: &str) -> Self {
        match locale.split(['-', '_', '.', '@']).next() {
            Some(code) if code.eq_ignore_ascii_case("ru") => Self::Ru,
            _ => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        self.pick("ru", "en")
    }

    pub fn pick<'a>(self, ru: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Ru => ru,
            Self::En => en,
        }
    }

    pub fn switch(self) -> Self {
        match self {
            Self::Ru => Self::En,
            Self::En => Self::Ru,
        }
    }
}

pub fn system_language() -> String {
    sys_locale::get_locale()
        .and_then(|locale| {
            let code = locale.split(['-', '_', '.', '@']).next()?;
            (code.len() == 2 && code.bytes().all(|c| c.is_ascii_alphabetic()))
                .then(|| code.to_ascii_lowercase())
        })
        .unwrap_or_else(|| "en".into())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub language: Language,
    pub dark: bool,
}

impl Preferences {
    fn path() -> io::Result<PathBuf> {
        dirs::config_dir()
            .map(|dir| dir.join("BarneGramRust").join("appearance"))
            .ok_or_else(|| io::Error::other("No config directory"))
    }

    fn parse(settings: &str, locale: &str) -> Self {
        let mut prefs = Self {
            language: Language::from_locale(locale),
            dark: true,
        };
        for setting in settings.lines() {
            match setting {
                "language=ru" => prefs.language = Language::Ru,
                "language=en" => prefs.language = Language::En,
                "theme=light" => prefs.dark = false,
                "theme=dark" => prefs.dark = true,
                _ => {}
            }
        }
        prefs
    }

    pub fn load() -> Self {
        let text = Self::path()
            .and_then(fs::read_to_string)
            .unwrap_or_default();
        Self::parse(&text, &system_language())
    }

    fn encode(self) -> String {
        let theme = if self.dark { "dark" } else { "light" };
        format!("language={}\ntheme={theme}\n", self.language.code())
    }

    pub fn save(self) -> io::Result<()> {
        let path = Self::path()?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, self.encode())
    }
}

pub struct Api {
    pub id: i32,
    pub hash: Zeroizing<String>,
}

impl Api {
    pub fn load() -> Option<Self> {
        ["TELEGRAM", "TDESKTOP"].into_iter().find_map(|prefix| {
            Self::parse(
                &env::var(format!("{prefix}_API_ID")).ok()?,
                env::var(format!("{prefix}_API_HASH")).ok()?,
            )
        })
    }

    pub fn parse(id: &str, hash: String) -> Option<Self> {
        let hash = Zeroizing::new(hash);
        let id = id.parse::<i32>().ok()?;
        (id > 0 && hash.len() == 32 && hash.bytes().all(|c| c.is_ascii_hexdigit()))
            .then_some(Self { id, hash })
    }
}

pub fn device_model() -> String {
    model_or_fallback(&platform_model().unwrap_or_default())
}

fn model_or_fallback(value: &str) -> String {
    let model = value.trim();
    match model.to_ascii_lowercase().as_str() {
        ""
        | "default string"
        | "system product name"
        | "to be filled by o.e.m."
        | "unknown"
        | "not applicable"
        | "virtual machine"
        | "none" => {
            if cfg!(windows) {
                "Windows PC".into()
            } else {
                "Linux PC".into()
            }
        }
        _ => model.chars().filter(|c| !c.is_control()).take(64).collect(),
    }
}

#[cfg(windows)]
fn platform_model() -> Option<String> {
    use windows_sys::{
        Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
        w,
    };
    let mut buffer = [0u16; 256];
    let mut bytes = size_of_val(&buffer) as u32;
    // RegGetValueW receives the size in bytes and writes only to this stack buffer.
    let result = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("HARDWARE\\DESCRIPTION\\System\\BIOS"),
            w!("SystemProductName"),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if result != 0 {
        return None;
    }
    let end = buffer.iter().position(|ch| *ch == 0)?;
    String::from_utf16(&buffer[..end]).ok()
}

#[cfg(not(windows))]
fn platform_model() -> Option<String> {
    fs::read_to_string("/sys/class/dmi/id/product_name").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_launch_uses_system_locale_and_remembers_manual_choice() {
        for locale in ["RU", "ru_RU.UTF-8", "ru-BY", "ru@latin"] {
            let mut prefs = Preferences::parse("", locale);
            assert_eq!(prefs.language, Language::Ru);
            prefs.language = prefs.language.switch();
            prefs.dark = false;
            assert_eq!(Preferences::parse(&prefs.encode(), locale), prefs);
        }
        assert_eq!(
            Preferences::parse("invalid", "de-DE").language,
            Language::En
        );
    }

    #[test]
    fn rejects_invalid_app_credentials() {
        let hash = "a".repeat(32);
        assert!(Api::parse("17", hash.clone()).is_some());
        assert!(Api::parse("0", hash).is_none());
        assert!(Api::parse("17", "x".repeat(32)).is_none());
        assert!(Api::parse("17", String::new()).is_none());
    }

    #[test]
    fn model_uses_product_and_rejects_placeholder_values() {
        assert_eq!(model_or_fallback("  ThinkPad T480\n"), "ThinkPad T480");
        assert_eq!(
            model_or_fallback("System Product Name"),
            model_or_fallback("")
        );
        assert!(model_or_fallback("").ends_with(" PC"));
    }
}
