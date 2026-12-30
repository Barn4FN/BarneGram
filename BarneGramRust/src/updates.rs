use super::Bytes;

fn version(tag: &[u8]) -> [i32; 4] {
    let tag = match tag {
        [b'v' | b'V', rest @ ..] => rest,
        _ => tag,
    };
    let mut parts = [0; 4];
    let mut component = parts.iter_mut();
    let mut value = Some(0i32);
    for &byte in tag {
        match byte {
            b'0'..=b'9' => {
                value = value
                    .and_then(|v| v.checked_mul(10))
                    .and_then(|v| v.checked_add(i32::from(byte - b'0')));
            }
            b'.' => {
                let Some(slot) = component.next() else { break };
                *slot = value.unwrap_or(0);
                value = Some(0);
            }
            // QString::toInt rejects non-ASCII digits in a component.
            0 => value = None,
            _ => break,
        }
    }
    if let Some(slot) = component.next() {
        *slot = value.unwrap_or(0);
    }
    parts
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

#[no_mangle]
unsafe extern "C" fn bg_update_available(latest: Bytes, current: Bytes) -> bool {
    // SAFETY: the caller passes two byte arrays valid until return.
    unsafe { version(latest.read()) > version(current.read()) }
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
