# xmip-core-debugger

What the debugger decides, and nothing it does: what a breakpoint is, what a
paused Journey is, and whether a Journey pauses. It holds no I/O. Xmip
Storage keeps its records (`xmip-core-persist`), a node pauses and moves on
Journeys by it (`xmip-core-runtime`), and every surface reads and sets them
through the C ABI (`xmip_operate.h` section 33).

## The surface

- **The debugger is activated for the cluster**, `Activation`: by whom and
  when. While it is not active no Journey pauses, and a node's whole cost is
  one look at a value in memory. Deactivating resumes every paused Journey.
  An activation does not last past a restart of the whole cluster.
- **A `Breakpoint`** stands on a scope: a Subscription of the cluster,
  `xmip:///<cluster>/subscription/<name>`, or of one node,
  `xmip:///<cluster>/node/<node>/subscription/<name>`. It may name an
  Expression the Message's promoted properties must hold, the hit it pauses
  from, and one Journey or Message it is for. It pauses one Journey at a
  time, and the others pass, unless it is set to pause all.
- **A `XmipPausedJourney`** is a record: the Journey, the breakpoint it paused
  at, its Message, its Subscription, the node it paused on and since when.
  It is never a waiting thread. Its Message keeps its place in every
  sequence, so those behind it wait; it is resumed on any node.
- **The rule is in two halves.** A node asks `Watch::reached` which
  breakpoints a Journey reaches: the scope, the Journey and the Expression.
  Xmip Storage then decides under its one writer, `Breakpoint::pauses`: the
  hit count, and whether another Journey is paused there already.

## Build and test

```sh
cargo test -p xmip-core-debugger
```
