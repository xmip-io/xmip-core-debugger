//! What Xmip Storage keeps of the debugger beside its breakpoints: whether
//! it is active, and each paused Journey.

use crate::Breakpoint;

/// Whether the debugger is active for the cluster, and since when by whom.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Activation {
    pub active: bool,
    /// Who activated or deactivated it last, and when.
    pub by: String,
    pub since_unix_nanos: u64,
    /// How many times anything of the debugger changed: what a node waits
    /// on, and the place the next paused Journey takes.
    pub revision: u64,
    /// The place up to which every Journey paused is resumed: the revision
    /// the debugger was last deactivated at.
    pub resumed_through: u64,
}

/// A Journey paused at a breakpoint, before its Subscription's destination
/// takes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XmipPausedJourney {
    pub journey: u128,
    pub breakpoint: u128,
    /// The Message the Journey holds.
    pub message: u128,
    /// The node it paused on, by its scope.
    pub node: String,
    pub subscription: String,
    /// Its place among the paused, the oldest first.
    pub place: u64,
    pub paused_unix_nanos: u64,
    /// Who resumed it, until a node has moved it on.
    pub resumed_by: Option<String>,
    /// What its queue keeps beside its Message, moved on with it.
    pub kept: Vec<u8>,
}

impl XmipPausedJourney {
    /// Whether it is resumed, by an operator or by the deactivation, and a
    /// node is to move it on.
    #[must_use]
    pub const fn goes_on(&self, activation: &Activation) -> bool {
        self.resumed_by.is_some() || self.place <= activation.resumed_through
    }
}

/// Which paused Journeys a read asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Which {
    /// Those paused now, oldest first.
    #[default]
    Paused,
    /// Those resumed that no node has moved on yet, oldest first.
    Resumed,
    /// One, by its Journey, whether resumed or not.
    One(u128),
}

/// A read of the debugger: which paused Journeys, those after the place
/// `after`, at most `most` of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Read {
    pub which: Which,
    pub after: u64,
    pub most: u32,
}

/// The debugger as Xmip Storage keeps it: whether it is active, every
/// breakpoint, and the page of paused Journeys asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub activation: Activation,
    pub breakpoints: Vec<Breakpoint>,
    pub paused: Vec<XmipPausedJourney>,
}
