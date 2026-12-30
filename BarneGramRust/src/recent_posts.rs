#[no_mangle]
extern "C" fn bg_recent_post_kept(channel: u64, message: i64, viewed: i64, cutoff: i64) -> bool {
    channel != 0 && message > 0 && viewed >= cutoff
}

#[no_mangle]
extern "C" fn bg_recent_post_time(millis: i64, seconds: i64) -> i64 {
    if millis != 0 {
        millis
    } else {
        seconds.saturating_mul(1000)
    }
}

#[no_mangle]
extern "C" fn bg_info_width(total: i32, saved: i32, min: i32, max: i32, remaining: i32) -> i32 {
    let available = total.saturating_sub(remaining).max(min).min(max);
    saved.max(min).min(available)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutoff_is_inclusive_and_invalid_posts_are_removed() {
        assert!(!bg_recent_post_kept(0, 5, 120, 100));
        assert!(!bg_recent_post_kept(14, -1, 120, 100));
        assert!(!bg_recent_post_kept(14, 5, 99, 100));
        assert!(bg_recent_post_kept(14, 5, 100, 100));
    }

    #[test]
    fn older_history_without_milliseconds_sorts_in_the_same_order() {
        assert_eq!(bg_recent_post_time(0, 12), 12000);
        assert_eq!(bg_recent_post_time(12003, 12), 12003);
        assert_eq!(bg_recent_post_time(0, i64::MAX), i64::MAX);
    }

    #[test]
    fn side_panel_keeps_minimum_chat_width() {
        assert_eq!(bg_info_width(620, 420, 300, 480, 360), 300);
        assert_eq!(bg_info_width(740, 420, 300, 480, 360), 380);
        assert_eq!(bg_info_width(1000, 0, 300, 480, 360), 300);
        assert_eq!(bg_info_width(1000, 700, 300, 480, 360), 480);
    }
}
