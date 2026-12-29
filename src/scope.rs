//! The scopes a breakpoint stands on: a Subscription of the cluster, or of
//! one node of it.

use node::Scope;

/// The segment that marks a Subscription beneath a node or a cluster.
const SUBSCRIPTION: &str = "subscription";

/// The scheme and the empty authority a scope is written with.
const SCHEME: &str = "xmip:///";

/// The scope of the Subscription `name` at `at`, a cluster's scope or a
/// node's.
#[must_use]
pub fn of_subscription(at: &str, name: &str) -> String {
    format!("{}/{SUBSCRIPTION}/{name}", at.trim_end_matches('/'))
}

/// The scope a Subscription's `scope` is at — a cluster's or a node's — and
/// its name: none where `scope` is no Subscription's. Read by position, so
/// no name is taken for a kind.
#[must_use]
pub fn subscription(scope: &str) -> Option<(&str, &str)> {
    let beneath = scope.strip_prefix(SCHEME)?;
    let depth = if Scope::new(scope).node().is_some() {
        3
    } else {
        1
    };
    let marker = beneath
        .match_indices('/')
        .nth(depth - 1)
        .map(|(at, _)| SCHEME.len() + at)?;
    let (at, rest) = scope.split_at(marker);
    let name = rest
        .strip_prefix('/')?
        .strip_prefix(SUBSCRIPTION)?
        .strip_prefix('/')?;
    let whole = Scope::new(at).segments().count() == depth && !name.trim().is_empty();
    whole.then_some((at, name))
}

/// The cluster's scope of a node's: `xmip:///<cluster>`.
pub(crate) fn cluster(node: &str) -> Option<&str> {
    let beneath = node.strip_prefix(SCHEME)?;
    let end = beneath.find('/').unwrap_or(beneath.len());
    node.get(..SCHEME.len() + end)
}
