//! Where events that overlap stand beside each other in a day.

/// The place of one event across a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    /// Counted from the left, from 0.
    pub at: usize,
    /// How many share the width.
    pub of: usize,
}

/// A lane for each piece of time, given as its first minute and the one after its last. Two that overlap never get the
/// same lane, and all that hang together share the width evenly. The pieces come sorted by their first minute.
#[must_use]
pub fn lanes(pieces: &[(i64, i64)]) -> Vec<Lane> {
    let mut all: Vec<Lane> = Vec::with_capacity(pieces.len());
    // The minute at which each lane of this group is free again.
    let mut free: Vec<i64> = Vec::new();
    let mut begun = 0;
    for &(from, to) in pieces {
        if free.iter().all(|&end| end <= from) {
            share(&mut all[begun..], free.len());
            begun = all.len();
            free.clear();
        }
        // A piece without a length is still seen, and takes its minute.
        let at = take(&mut free, from, to.max(from + 1));
        all.push(Lane { at, of: 1 });
    }
    share(&mut all[begun..], free.len());
    all
}

/// The first lane that is free at `from`. It is taken until `end`.
fn take(free: &mut Vec<i64>, from: i64, end: i64) -> usize {
    let at = free.iter().position(|&end| end <= from).unwrap_or(free.len());
    match free.get_mut(at) {
        Some(lane) => *lane = end,
        None => free.push(end),
    }
    at
}

fn share(group: &mut [Lane], of: usize) {
    group.iter_mut().for_each(|lane| lane.of = of);
}
