#[repr(C)]
struct GhostOptions {
    messages: bool,
    messages_locked: bool,
    stories: bool,
    stories_locked: bool,
    online: bool,
    online_locked: bool,
    upload: bool,
    upload_locked: bool,
    offline_after_online: bool,
    offline_locked: bool,
}

#[no_mangle]
extern "C" fn bg_ghost_active(o: GhostOptions) -> bool {
    (o.messages_locked || !o.messages)
        && (o.stories_locked || !o.stories)
        && (o.online_locked || !o.online)
        && (o.upload_locked || !o.upload)
        && (o.offline_locked || o.offline_after_online)
}

#[repr(C)]
struct FilterOptions {
    enabled: bool,
    hide_blocked: bool,
    direct_dialog: bool,
    sender_hidden: bool,
    sender_blocked: bool,
    original_hidden: bool,
    original_blocked: bool,
}

#[no_mangle]
extern "C" fn bg_filter_sender(o: FilterOptions) -> bool {
    if !o.enabled {
        return false;
    }
    if o.sender_hidden && !o.direct_dialog {
        return true;
    }
    if o.sender_blocked {
        return !o.direct_dialog && o.hide_blocked;
    }
    o.original_hidden || (o.hide_blocked && o.original_blocked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_settings_do_not_change_ghost_state() {
        for mask in 0u16..1024 {
            let bit = |i: u32| mask & (1u16 << i) != 0;
            let active = bg_ghost_active(GhostOptions {
                messages: bit(0),
                messages_locked: bit(1),
                stories: bit(2),
                stories_locked: bit(3),
                online: bit(4),
                online_locked: bit(5),
                upload: bit(6),
                upload_locked: bit(7),
                offline_after_online: bit(8),
                offline_locked: bit(9),
            });
            assert_eq!(
                active,
                (0..5).all(|n| bit(n * 2 + 1) || bit(n * 2) == (n == 4))
            );
        }
    }

    #[test]
    fn sender_precedence_matches_ayu() {
        for mask in 0u8..128 {
            let bit = |i: u32| mask & (1u8 << i) != 0;
            let result = bg_filter_sender(FilterOptions {
                enabled: bit(0),
                hide_blocked: bit(1),
                direct_dialog: bit(2),
                sender_hidden: bit(3),
                sender_blocked: bit(4),
                original_hidden: bit(5),
                original_blocked: bit(6),
            });
            let (blocked, shadow) = if bit(3) && !bit(2) {
                (true, true)
            } else if bit(4) {
                (!bit(2), false)
            } else {
                (bit(5) || bit(6), bit(5))
            };
            assert_eq!(result, bit(0) && blocked && (bit(1) || shadow));
        }
    }
}
