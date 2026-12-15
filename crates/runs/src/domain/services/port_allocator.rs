//! Chooses a run's port: its default when nothing uses it, else the next free one after it
//! (`default+1`…`default+SPAN`), never one another live run holds. `None`: none of them is
//! free (the caller asks the system for any free port).

pub const SPAN: u16 = 100;

pub fn choose(default: u16, held: &[u16], is_free: impl Fn(u16) -> bool) -> Option<u16> {
    (0..=SPAN)
        .filter_map(|offset| default.checked_add(offset))
        .find(|port| !held.contains(port) && is_free(*port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_when_it_is_free() {
        assert_eq!(choose(3000, &[], |_| true), Some(3000));
    }

    #[test]
    fn the_next_free_one_when_it_is_taken_or_held() {
        assert_eq!(choose(3000, &[], |port| port > 3001), Some(3002));
        assert_eq!(choose(3000, &[3000, 3001], |_| true), Some(3002));
    }

    #[test]
    fn none_when_the_span_is_full() {
        assert_eq!(choose(3000, &[], |_| false), None);
        assert_eq!(choose(65535, &[65535], |_| true), None);
    }
}
