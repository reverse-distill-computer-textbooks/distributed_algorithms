---- MODULE Transfer ----
EXTENDS Naturals

CONSTANT Total
VARIABLES source, queued, delivered

Init == /\ source = Total
        /\ queued = 0
        /\ delivered = 0

Send == /\ source > 0
        /\ source' = source - 1
        /\ queued' = queued + 1
        /\ UNCHANGED delivered

Receive == /\ queued > 0
           /\ delivered' = delivered + 1
           /\ queued' = queued - 1
           /\ UNCHANGED source

Next == Send \/ Receive
Spec == Init /\ [][Next]_<<source, queued, delivered>>
TypeOK == /\ source \in 0..Total
          /\ queued \in 0..Total
          /\ delivered \in 0..Total
Conservation == source + queued + delivered = Total
Terminal == (source = 0 /\ queued = 0) => delivered = Total
====
