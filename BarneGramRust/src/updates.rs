use super::Bytes;
use core::cmp::Ordering;

struct ParsedTag<'a> {
    core: [i32; 4],
    suffix: &'a [u8],
}

fn parse_tag(tag: &[u8]) -> ParsedTag<'_> {
    let mut rest = match tag {
        [b'v' | b'V', rest @ ..] => rest,
        _ => tag,
    };
    let mut parts = [0; 4];
    let mut index = 0usize;
    let mut value = Some(0i32);
    let mut overflow = false;
    while let Some((&byte, tail)) = rest.split_first() {
        match byte {
            b'0'..=b'9' => {
                value = value
                    .and_then(|v| v.checked_mul(10))
                    .and_then(|v| v.checked_add(i32::from(byte - b'0')));
                rest = tail;
            }
            b'.' => {
                // QString::toInt rejects components that overflow or contain non-ASCII digits.
                if let Some(slot) = parts.get_mut(index) {
                    *slot = value.unwrap_or(0);
                    index += 1;
                    value = Some(0);
                    rest = tail;
                } else {
                    overflow = true;
                    rest = &[];
                    break;
                }
            }
            0 => {
                value = None;
                rest = tail;
            }
            _ => break,
        }
    }
    if !overflow {
        if let Some(slot) = parts.get_mut(index) {
            *slot = value.unwrap_or(0);
        }
    }
    ParsedTag {
        core: parts,
        suffix: rest,
    }
}

fn is_prerelease_suffix(suffix: &[u8]) -> bool {
    suffix.len() > 1 && suffix.first() == Some(&b'-')
}

fn split_identifiers(mut suffix: &[u8]) -> impl Iterator<Item = &[u8]> {
    if let Some(rest) = suffix.strip_prefix(b"-") {
        suffix = rest;
    }
    suffix
        .split(|&byte| byte == b'.' || byte == b'-')
        .filter(|part| !part.is_empty())
}

fn numeric(part: &[u8]) -> Option<&[u8]> {
    if part.is_empty() || !part.iter().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut rest = part;
    while rest.len() > 1 {
        let Some(tail) = rest.strip_prefix(b"0") else {
            break;
        };
        rest = tail;
    }
    Some(rest)
}

fn compare_numeric(left: &[u8], right: &[u8]) -> Ordering {
    let left = numeric(left).unwrap_or(left);
    let right = numeric(right).unwrap_or(right);
    left.len().cmp(&right.len()).then_with(|| left.cmp(right))
}

fn split_digit_run(value: &[u8]) -> (&[u8], &[u8]) {
    let mut length = 0usize;
    let mut rest = value;
    while let Some((&byte, tail)) = rest.split_first() {
        if !byte.is_ascii_digit() {
            break;
        }
        length += 1;
        rest = tail;
    }
    let digits = value.get(..length).unwrap_or(value);
    let tail = value.get(length..).unwrap_or(&[]);
    (digits, tail)
}

fn compare_natural(mut left: &[u8], mut right: &[u8]) -> Ordering {
    while let (Some((&l, ltail)), Some((&r, rtail))) = (left.split_first(), right.split_first()) {
        if l.is_ascii_digit() && r.is_ascii_digit() {
            let (lrun, lrest) = split_digit_run(left);
            let (rrun, rrest) = split_digit_run(right);
            let order = compare_numeric(lrun, rrun);
            if order != Ordering::Equal {
                return order;
            }
            left = lrest;
            right = rrest;
        } else {
            let order = l.cmp(&r);
            if order != Ordering::Equal {
                return order;
            }
            left = ltail;
            right = rtail;
        }
    }
    left.len().cmp(&right.len())
}

fn compare_prerelease(left: &[u8], right: &[u8]) -> Ordering {
    let mut left = split_identifiers(left);
    let mut right = split_identifiers(right);
    loop {
        match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(l), Some(r)) => {
                let order = match (numeric(l), numeric(r)) {
                    (Some(l), Some(r)) => {
                        l.len().cmp(&r.len()).then_with(|| l.cmp(r))
                    }
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => compare_natural(l, r),
                };
                if order != Ordering::Equal {
                    return order;
                }
            }
        }
    }
}

fn compare_tags(left: &[u8], right: &[u8]) -> Ordering {
    let left = parse_tag(left);
    let right = parse_tag(right);
    let core = left.core.cmp(&right.core);
    if core != Ordering::Equal {
        return core;
    }
    let left_pre = is_prerelease_suffix(left.suffix);
    let right_pre = is_prerelease_suffix(right.suffix);
    match (left_pre, right_pre) {
        (false, false) => Ordering::Equal,
        (false, true) => Ordering::Greater,
        (true, false) => Ordering::Less,
        (true, true) => compare_prerelease(left.suffix, right.suffix),
    }
}

#[cfg(test)]
fn version(tag: &[u8]) -> [i32; 4] {
    parse_tag(tag).core
}

fn contains(name: &[u8], part: &[u8]) -> bool {
    name.windows(part.len()).any(|window| window == part)
}

fn asset_rank(name: &[u8]) -> u8 {
    if !name.ends_with(b".exe")
        || !contains(name, b"setup")
        || contains(name, b"arm")
        || contains(name, b"x86")
        || contains(name, b"ia32")
    {
        0
    } else if contains(name, b"x64") || contains(name, b"win64") {
        2
    } else {
        1
    }
}

fn release_allowed(tag: &[u8], prerelease: bool, allow_beta: bool) -> bool {
    if !prerelease && !is_prerelease_suffix(parse_tag(tag).suffix) {
        true
    } else {
        allow_beta
    }
}

#[no_mangle]
unsafe extern "C" fn bg_update_available(latest: Bytes, current: Bytes) -> bool {
    // SAFETY: the caller passes two byte arrays valid until return.
    unsafe { compare_tags(latest.read(), current.read()) == Ordering::Greater }
}

#[no_mangle]
unsafe extern "C" fn bg_release_allowed(
    tag: Bytes,
    prerelease: bool,
    allow_beta: bool,
) -> bool {
    // SAFETY: the caller retains the tag until return.
    release_allowed(unsafe { tag.read() }, prerelease, allow_beta)
}

#[no_mangle]
unsafe extern "C" fn bg_setup_rank(name: Bytes) -> u8 {
    // SAFETY: the caller retains the file name until return.
    asset_rank(unsafe { name.read() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_tags_follow_the_existing_four_part_comparison() {
        assert_eq!(version(b"v1.1.0v"), [1, 1, 0, 0]);
        assert_eq!(version(b"V1.1.2.3.4"), [1, 1, 2, 3]);
        assert_eq!(version(b"1..3-dev"), [1, 0, 3, 0]);
        assert_eq!(version(b"v2147483648.1"), [0, 1, 0, 0]);
        assert_eq!(version(b"v1.0\0.2"), [1, 0, 2, 0]);
        assert!(version(b"v1.10.0") > version(b"v1.9.9"));
        assert_eq!(version(b"v1.1"), version(b"1.1.0"));
        assert_eq!(version(b""), [0; 4]);
    }

    #[test]
    fn beta_suffixes_sort_after_release_and_numerically_between_themselves() {
        assert_eq!(compare_tags(b"v1.1.0", b"1.1.0"), Ordering::Equal);
        assert_eq!(compare_tags(b"v1.1.0", b"v1.1.0-b2"), Ordering::Greater);
        assert_eq!(compare_tags(b"v1.1.0", b"v1.1.0-b1"), Ordering::Greater);
        assert_eq!(compare_tags(b"v1.1.0-b2", b"v1.1.0-b1"), Ordering::Greater);
        assert_eq!(compare_tags(b"v1.1.0-b10", b"v1.1.0-b2"), Ordering::Greater);
        assert_eq!(compare_tags(b"v1.1.0-b2", b"v1.1.0-b02"), Ordering::Equal);
        assert_eq!(compare_tags(b"v1.1.1-b1", b"v1.1.0"), Ordering::Greater);
        assert_eq!(compare_tags(b"v1.0.0", b"v1.1.0-b1"), Ordering::Less);
        assert_eq!(compare_tags(b"v1.1.0-rc1", b"v1.1.0-b2"), Ordering::Greater);
        assert_eq!(compare_tags(b"v1.1.0-beta", b"v1.1.0-beta.2"), Ordering::Less);
    }

    #[test]
    fn prerelease_releases_are_only_selected_on_the_beta_channel() {
        assert!(release_allowed(b"v1.0.0", false, false));
        assert!(release_allowed(b"v1.0.0", false, true));
        assert!(!release_allowed(b"v1.1.0-b2", true, false));
        assert!(release_allowed(b"v1.1.0-b2", true, true));
        assert!(!release_allowed(b"v1.1.0-b2", false, false));
        assert!(release_allowed(b"v1.1.0-b2", false, true));
        assert!(release_allowed(b"v1.1.0", true, true));
        assert!(!release_allowed(b"v1.1.0", true, false));
    }

    #[test]
    fn update_available_compares_beta_versions() {
        let newer = |latest: &[u8], current: &[u8]| {
            compare_tags(latest, current) == Ordering::Greater
        };
        assert!(newer(b"v1.1.0-b2", b"1.1.0-b1"));
        assert!(!newer(b"v1.1.0-b1", b"1.1.0-b2"));
        assert!(!newer(b"v1.1.0-b2", b"1.1.0-b2"));
        assert!(newer(b"v1.1.0", b"1.1.0-b2"));
        assert!(!newer(b"v1.1.0-b2", b"1.1.0"));
        assert!(newer(b"v1.1.0-b1", b"1.0.0"));
    }

    #[test]
    fn only_compatible_setup_files_are_eligible() {
        assert_eq!(asset_rank(b"barnegram-1.1.0-x64-setup.exe"), 2);
        assert_eq!(asset_rank(b"win64-setup.exe"), 2);
        assert_eq!(asset_rank(b"barnegram-setup.exe"), 1);
        for name in [
            b"setup-arm64.exe".as_slice(),
            b"x86-setup.exe",
            b"setup-ia32.exe",
            b"x64.exe",
            b"setup.exe.sig",
            b"setup-linux.tar.xz",
        ] {
            assert_eq!(asset_rank(name), 0);
        }
    }
}
