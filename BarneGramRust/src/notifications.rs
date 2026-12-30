#[no_mangle]
extern "C" fn bg_mute_remaining(until: i64, now: i64) -> i64 {
    if until > 0 && until > now {
        until.saturating_sub(now)
    } else {
        0
    }
}

#[no_mangle]
extern "C" fn bg_unmute_delay(milliseconds: i64) -> i32 {
    milliseconds.clamp(100, 24 * 60 * 60 * 1000) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_is_relative_to_saved_deadline() {
        assert_eq!(bg_mute_remaining(0, -1), 0);
        assert_eq!(bg_mute_remaining(2800, 1000), 1800);
        assert_eq!(bg_mute_remaining(2800, 2799), 1);
        assert_eq!(bg_mute_remaining(2800, 2800), 0);
        assert_eq!(bg_mute_remaining(2800, 2801), 0);
    }

    #[test]
    fn single_shot_timer_does_not_wrap() {
        assert_eq!(bg_unmute_delay(-1000), 100);
        assert_eq!(bg_unmute_delay(1800000), 1800000);
        assert_eq!(bg_unmute_delay(i64::MAX), 86_400_000);
    }
}
