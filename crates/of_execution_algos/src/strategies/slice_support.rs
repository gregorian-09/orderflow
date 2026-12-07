//! Shared child-order construction for time and volume based slice planners.
//!
//! Planners calculate their own due quantity, then use `finish_child_slice` to
//! apply the common parent clip limits and build the canonical child request.
//! Keeping this private helper beside the strategy modules makes those shared
//! invariants explicit without changing any planner's public API.

use super::*;

/// Applies the parent order's clip bounds and creates a child plan when quantity
/// is due. A below-minimum child is allowed only for the final slice or after
/// the parent schedule has ended.
pub(crate) fn finish_child_slice(
    parent: &ParentOrder,
    progress: AlgoProgress,
    now_ns: u64,
    due_qty: i64,
    child_id: ChildOrderId,
    client_order_id: ClientOrderId,
    ts_recv_ns: u64,
) -> Result<Option<ChildOrderPlan>, AlgoError> {
    if due_qty <= 0 {
        return Ok(None);
    }

    let leaves = parent
        .total_qty()
        .0
        .saturating_sub(progress.released_qty().0);
    let child_qty = due_qty.min(parent.max_clip().0).min(leaves);
    let final_slice = progress.released_qty().0.saturating_add(child_qty) >= parent.total_qty().0
        || now_ns >= parent.end_ns();

    if child_qty <= 0 || (child_qty < parent.min_clip().0 && !final_slice) {
        return Ok(None);
    }

    let request = parent.build_order_request(client_order_id, OrderQty(child_qty), ts_recv_ns);
    Ok(Some(ChildOrderPlan::new(
        child_id,
        parent.id(),
        request,
        now_ns,
    )?))
}
