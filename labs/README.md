# Consistent cuts and channel conservation

## Compare two ways to find a cut

Run `sh labs/check.sh` from the repository root. It needs Python 3, Rust 1.62
or newer, and standard shell utilities.

Three processes each have three ordered local events. A candidate cut says
how many events are included from each process. One checker asks whether each
included event has its direct causal predecessors within the cut. A second
checker explores states by scheduling only enabled next events. There are
64 cuts per graph and 32 graphs from five optional directed prerequisites.
Edges always go from a lower event index to a higher one, so the combined
graph has no cycle. Comparing the two methods gives 2,048 independent
cut/graph comparisons in each language. No single actual trace is required to
visit every consistent cut.

For a send-to-receive edge, if the send endpoint is in the cut and the receive
endpoint is outside it, the dependency represents a message in flight. A
receiver event that depends on two incoming messages is modeled by two
edges, not by two separately observable receive events.

## Check intersection, not consensus

The same lab enumerates all ordered pairs of minimal strict majorities for
membership sizes one through seven. The union has at most n members, so
the minimum intersection is twice the quorum size minus n. For example,
two majorities of three drawn from five processes may overlap at only one
process. Intersection is only a combinatorial fact: it does not prove the
overlapping process behaves correctly, that histories are compatible, or
that a quorum can be reached under a given failure pattern.

## Check a bounded transfer in TLA+

Obtain `tla2tools.jar` from the [TLA+ releases](https://github.com/tlaplus/tlaplus/releases/tag/v1.8.0).
From the repository root, set `TLA_JAR` to the absolute path of that jar:

```sh
cd labs
java -cp "$TLA_JAR" tlc2.TLC -workers 1 Transfer
```

The initial state has five identical units at the sender. Sending moves one unit
to the queue; receiving moves one queued unit to the receiver. TLC explored all
21 distinct states at that bound and checked type bounds, conservation and the
terminal condition. In a scratch copy, removing the decrement of `queued` on
receipt makes TLC report a conservation violation. The model checks safety, not
eventual delivery: without a fairness assumption the model admits stuttering.
It is not an implementation or proof of the distributed snapshot protocol.
