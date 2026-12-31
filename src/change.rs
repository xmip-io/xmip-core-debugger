//! What is asked of Xmip Storage to change of the debugger.

use crate::{Breakpoint, XmipPausedJourney};

/// One change, asked by an operator or by a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// The debugger activated for the cluster.
    Activate { by: String },
    /// Deactivated: every paused Journey resumed.
    Deactivate { by: String },
    /// A breakpoint set, or the one of its identifier set anew, its hits
    /// counted from none.
    Set(Breakpoint),
    /// A breakpoint removed. What is paused at it stays so until resumed.
    Remove { breakpoint: u128 },
    /// A Journey that reached a breakpoint: whether it pauses is decided
    /// here ([`Breakpoint::pauses`]).
    Pause(XmipPausedJourney),
    /// A paused Journey resumed.
    Resume { journey: u128, by: String },
    /// A resumed Journey moved on, its record done with.
    Release { journey: u128 },
}
