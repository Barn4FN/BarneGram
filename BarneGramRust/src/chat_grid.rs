use core::slice;

#[no_mangle]
extern "C" fn bg_grid_columns(preferred: i32, temporary: i32, min: i32, max: i32) -> i32 {
    preferred.max(temporary).max(min).min(max)
}

#[no_mangle]
extern "C" fn bg_grid_fit(width: i32, padding: i32, cell: i32, min: i32, max: i32) -> i32 {
    let available = (i64::from(width) - i64::from(padding)).max(0);
    let cell = i64::from(cell.max(1));
    let nearest = (available + cell / 2) / cell;
    nearest.max(i64::from(min)).min(i64::from(max)) as i32
}

fn unique_peers(peers: &mut [u64], limit: usize) -> usize {
    let mut written = 0;
    for index in 0..peers.len() {
        if written == limit {
            break;
        }
        let id = peers[index];
        let Some((prefix, remaining)) = peers.split_at_mut_checked(written) else {
            break;
        };
        if id != 0 && !prefix.contains(&id) {
            let Some(first) = remaining.first_mut() else {
                break;
            };
            *first = id;
            written += 1;
        }
    }
    written
}

fn record_click(slots: &mut [u64], id: u64, limit: usize) -> usize {
    // The caller has appended an initialized slot for the new first entry.
    let mut previous = id;
    let mut written = 0;
    let mut seen = false;
    for slot in slots.iter_mut().take(limit) {
        if !seen {
            core::mem::swap(&mut previous, slot);
            seen = previous == id;
        } else if *slot == 0 {
            break;
        }
        written += 1;
    }
    written
}

#[no_mangle]
unsafe extern "C" fn bg_grid_peers(
    data: *mut u64,
    size: usize,
    limit: usize,
    promote: u64,
) -> usize {
    if data.is_null() || size == 0 || size > (isize::MAX as usize / size_of::<u64>()) {
        return 0;
    }
    // SAFETY: Qt lends an exclusively owned vector, including the optional last slot.
    let peers = unsafe { slice::from_raw_parts_mut(data, size) };
    if promote == 0 {
        unique_peers(peers, limit)
    } else {
        record_click(peers, promote, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorites_keep_first_occurrence_and_cap() {
        let mut ids = [0, 3, 5, 3, 0, 7, 9];
        let count = unique_peers(&mut ids, 3);
        assert_eq!(&ids[..count], &[3, 5, 7]);
        assert_eq!(unique_peers(&mut ids, 0), 0);
        assert_eq!(unique_peers(&mut [], 5), 0);
    }

    #[test]
    fn search_clicks_promote_existing_peers_without_losing_neighbors() {
        for id in 1..=6 {
            for limit in 1..=6 {
                let mut ids = [1, 2, 3, 4, 5, 0];
                let count = record_click(&mut ids, id, limit);
                let mut expected = [0; 6];
                expected[0] = id;
                let mut used = 1;
                for peer in 1..=5 {
                    if peer != id && used < limit {
                        expected[used] = peer;
                        used += 1;
                    }
                }
                assert_eq!(&ids[..count], &expected[..used]);
            }
        }
        let mut empty = [0];
        assert_eq!(record_click(&mut empty, 42, 25), 1);
        assert_eq!(empty, [42]);
    }

    #[test]
    fn grid_rounds_to_nearest_visible_column() {
        assert_eq!(bg_grid_fit(211, 12, 80, 2, 6), 2);
        assert_eq!(bg_grid_fit(212, 12, 80, 2, 6), 3);
        assert_eq!(bg_grid_fit(3000, 12, 80, 2, 6), 6);
        assert_eq!(bg_grid_fit(0, 12, 0, 2, 6), 2);
        assert_eq!(bg_grid_columns(2, 5, 2, 6), 5);
    }
}
