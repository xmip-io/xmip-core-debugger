//! The breakpoints a node holds in memory, and which of them a Journey
//! reaches: the node's half of the rule.

use expression::{Expression, Names};

use crate::scope::{cluster, of_subscription};
use crate::{Breakpoint, Standing};

/// A Journey at a Subscription, before the Subscription's destination takes
/// it.
#[derive(Clone, Copy, Debug)]
pub struct Reach<'a> {
    pub subscription: &'a str,
    /// The Journey, and what else it is known by: the Journey it goes on
    /// from and the Message its Stream was received as.
    pub journey: u128,
    pub from: [Option<u128>; 2],
}

/// The breakpoints of an active debugger, their Expressions read.
#[derive(Debug, Default)]
pub struct Watch {
    /// This node's scope, and its cluster's.
    node: String,
    cluster: String,
    breakpoints: Vec<(Breakpoint, Option<Expression>)>,
}

impl Watch {
    /// What the node at `node` watches for by `standing`: nothing while the
    /// debugger is not active. A breakpoint this node cannot read is passed
    /// over; Xmip Storage takes none such.
    #[must_use]
    pub fn of(node: &str, standing: Standing) -> Self {
        let breakpoints = if standing.activation.active {
            let checked = |one: Breakpoint| one.checked().ok().map(|expression| (one, expression));
            standing
                .breakpoints
                .into_iter()
                .filter_map(checked)
                .collect()
        } else {
            Vec::new()
        };
        Self {
            node: node.to_string(),
            cluster: cluster(node).unwrap_or(node).to_string(),
            breakpoints,
        }
    }

    /// Whether no Journey can pause.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.breakpoints.is_empty()
    }

    /// The breakpoints on the Subscription `name`, on this node or its
    /// cluster.
    fn on(&self, name: &str) -> impl Iterator<Item = &(Breakpoint, Option<Expression>)> {
        let at = [&self.node, &self.cluster].map(|at| of_subscription(at, name));
        self.breakpoints
            .iter()
            .filter(move |(one, _)| at.contains(&one.scope))
    }

    /// Whether any breakpoint stands on the Subscription `name` here.
    #[must_use]
    pub fn stands_on(&self, name: &str) -> bool {
        self.on(name).next().is_some()
    }

    /// The breakpoints `at` reaches, in the order they were set, over what
    /// `names` says its Message promoted. An Expression over a property the
    /// Message has none of does not hold.
    #[must_use]
    pub fn reached(&self, at: Reach<'_>, names: &dyn Names) -> Vec<u128> {
        let known = [Some(at.journey), at.from[0], at.from[1]];
        self.on(at.subscription)
            .filter(|(one, _)| one.journey.is_none() || known.contains(&one.journey))
            .filter(|(_, expression)| {
                let holds = |one: &Expression| one.holds(names);
                expression.as_ref().is_none_or(holds)
            })
            .map(|(one, _)| one.id)
            .collect()
    }
}
