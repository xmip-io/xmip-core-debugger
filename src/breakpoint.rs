//! What a breakpoint is, and what one that is set must say.

use expression::Expression;

use crate::scope::subscription;

/// The most breakpoints a cluster holds at once: every Publication asks
/// each while the debugger is active.
pub const MOST_BREAKPOINTS: usize = 256;

/// The longest scope and the longest Expression a breakpoint is written
/// with, in bytes.
pub const LONGEST: usize = 4096;

/// Where Journeys pause, and which.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Breakpoint {
    pub id: u128,
    /// The scope it stands on: a Subscription of the cluster or of a node.
    pub scope: String,
    /// What the promoted properties of a Journey's Message must hold, where
    /// it says; every Message reaches it otherwise.
    pub expression: Option<String>,
    /// The hit it pauses from: one, or none, pauses the first to reach it.
    pub from_hit: u64,
    /// Whether it pauses every Journey that reaches it; one at a time
    /// otherwise, the others passing.
    pub all: bool,
    /// The one Journey it is for, by its own identifier, by the Journey it
    /// goes on from or by the Message its Stream was received as.
    pub journey: Option<u128>,
    /// Who set it, and when, nanoseconds since the Unix epoch.
    pub by: String,
    pub set_unix_nanos: u64,
    /// How many Journeys reached it since it was set, as Xmip Storage
    /// counts them.
    pub hits: u64,
}

impl Breakpoint {
    /// The breakpoint's Expression, read, where it may be set.
    ///
    /// # Errors
    ///
    /// In words, what of it can not be: a scope that is no Subscription's,
    /// or an Expression that does not parse, or either longer than
    /// [`LONGEST`].
    pub fn checked(&self) -> Result<Option<Expression>, String> {
        let expression = self.expression.as_deref().unwrap_or_default();
        if self.scope.len() > LONGEST || expression.len() > LONGEST {
            return Err(format!(
                "a breakpoint's scope and its Expression are at most {LONGEST} bytes each"
            ));
        }
        if subscription(&self.scope).is_none() {
            return Err(format!(
                "'{}' is not the scope of a Subscription: \
                 xmip:///<cluster>/subscription/<name>, or beneath one node, \
                 xmip:///<cluster>/node/<node>/subscription/<name>",
                self.scope
            ));
        }
        self.expression
            .as_deref()
            .map(Expression::parse)
            .transpose()
            .map_err(|why| format!("the breakpoint's Expression: {why}"))
    }

    /// Whether the Journey that made its hit number `hit` pauses, `occupied`
    /// saying that another is paused at it already: Xmip Storage's half of
    /// the rule, decided under its one writer, so two nodes never pause two
    /// Journeys at a breakpoint that pauses one.
    #[must_use]
    pub const fn pauses(&self, hit: u64, occupied: bool) -> bool {
        hit >= self.from_hit && (self.all || !occupied)
    }
}
