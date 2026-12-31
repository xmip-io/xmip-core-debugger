//! The debugger's rule: what a breakpoint is, what a paused Journey is, and
//! which Journeys pause. No I/O: Xmip Storage keeps the records, a node
//! asks [`Watch::reached`] and pauses what [`Breakpoint::pauses`] says, and
//! every surface reads them through the C ABI.

#![forbid(unsafe_code)]

mod breakpoint;
mod change;
mod form;
mod paused;
mod scope;
#[cfg(test)]
mod tests;
mod watch;

pub use breakpoint::{Breakpoint, LONGEST, MOST_BREAKPOINTS};
pub use change::Change;
pub use paused::{Activation, Read, Standing, Which, XmipPausedJourney};
pub use scope::{of_subscription, subscription};
pub use watch::{Reach, Watch};
