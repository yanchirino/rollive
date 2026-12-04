/// One entry of a move transition's drawing order, indexing the plan's item lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MoveLayer {
    Pair(usize),
    Appearing(usize),
    Disappearing(usize),
}

impl MoveLayer {
    /// `base`'s order with the unmatched layers of `other` inserted next to the matched layer
    /// they sit by in `other`: above the one below them, or else below the one above them.
    pub(crate) fn interleave(base: &[Self], other: &[Self]) -> Vec<Self> {
        let mut order = base.to_vec();
        let mut pending = Vec::new();
        let mut cursor = None;
        for &layer in other {
            if let Self::Pair(_) = layer {
                let at = order
                    .iter()
                    .position(|l| *l == layer)
                    .unwrap_or(order.len());
                let count = pending.len();
                order.splice(at..at, pending.drain(..));
                cursor = Some(at + count + 1);
            } else if let Some(at) = cursor.as_mut() {
                order.insert(*at, layer);
                *at += 1;
            } else {
                pending.push(layer);
            }
        }
        order.extend(pending);
        order
    }
}
