use super::Bytes;

fn primary(code: &[u8]) -> &[u8] {
    code.split(|&ch| ch == b'-').next().unwrap_or_default()
}

fn russian_text(code: &[u8]) -> bool {
    matches!(primary(code), b"ru" | b"be" | b"uk")
}

fn priority(locale: &[u8], code: &[u8]) -> u8 {
    if code == locale {
        3
    } else if code == primary(locale) {
        2
    } else if primary(code) == primary(locale) {
        1
    } else {
        0
    }
}

fn language_prefix(code: &[u8]) -> usize {
    match code {
        b"pt-br" => 2,
        b"zh-hans-beta" | b"zh-hant-beta" | b"zh-hans-raw" | b"zh-hant-raw" => 7,
        _ => 0,
    }
}

#[no_mangle]
unsafe extern "C" fn bg_russian_text(code: Bytes, base: Bytes) -> bool {
    // SAFETY: both Qt strings stay alive for the call.
    unsafe { russian_text(code.read()) || russian_text(base.read()) }
}

#[no_mangle]
unsafe extern "C" fn bg_language_priority(locale: Bytes, code: Bytes) -> u8 {
    // SAFETY: both Qt strings stay alive for the call.
    unsafe { priority(locale.read(), code.read()) }
}

#[no_mangle]
unsafe extern "C" fn bg_language_prefix(code: Bytes) -> usize {
    // SAFETY: the source QByteArray stays alive for the call.
    language_prefix(unsafe { code.read() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_locale_precedes_primary_and_its_variants() {
        let locale = b"pt-br";
        assert_eq!(priority(locale, b"pt-br"), 3);
        assert_eq!(priority(locale, b"pt"), 2);
        assert_eq!(priority(locale, b"pt-pt"), 1);
        assert_eq!(priority(locale, b"ptx"), 0);
        assert_eq!(priority(b"de", b"de"), 3);
        assert_eq!(priority(b"en", b"es"), 0);
    }

    #[test]
    fn translated_custom_packs_reuse_the_base() {
        for code in [b"ru".as_slice(), b"uk", b"be", b"ru-test", b"be-by"] {
            assert!(russian_text(code));
        }
        for code in [b"".as_slice(), b"rud", b"en", b"belarus", b"ukrainian"] {
            assert!(!russian_text(code));
        }
    }

    #[test]
    fn ayu_aliases_match_only_their_full_name() {
        assert_eq!(language_prefix(b"pt-br"), 2);
        for code in [
            b"zh-hant-beta".as_slice(),
            b"zh-hans-beta",
            b"zh-hant-raw",
            b"zh-hans-raw",
        ] {
            assert_eq!(language_prefix(code), 7);
        }
        for code in [
            b"zh-hans".as_slice(),
            b"pt-BR",
            b"pt",
            b"en",
            b"zh-hant-dev",
        ] {
            assert_eq!(language_prefix(code), 0);
        }
    }
}
