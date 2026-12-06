"""Finite, offline cut checker: compare direct closure to legal-interleaving reachability."""
from itertools import combinations, product

LENGTHS = (3, 3, 3)
# p, i, q, j means event i on process p must precede event j on process q.
OPTIONAL = ((0, 1, 1, 2), (1, 1, 2, 3), (2, 1, 0, 3),
            (0, 2, 2, 3), (2, 2, 1, 3))

def consistent(cut, edges):
    return all(cut[q] < j or cut[p] >= i for p, i, q, j in edges)

def reachable(edges):
    initial = (0, 0, 0)
    states, todo = {initial}, [initial]
    while todo:
        state = todo.pop()
        for process, count in enumerate(state):
            if count == LENGTHS[process]:
                continue
            if any(q == process and j == count + 1 and state[p] < i
                   for p, i, q, j in edges):
                continue
            candidate = state[:process] + (count + 1,) + state[process + 1:]
            if candidate not in states:
                states.add(candidate)
                todo.append(candidate)
    return states

def quorum_checks():
    """Compare cardinality bound to every pair of minimal quorums for n<=7."""
    checked = 0
    for n in range(1, 8):
        size = n // 2 + 1
        sets = [frozenset(q) for q in combinations(range(n), size)]
        hits = [len(a & b) for a in sets for b in sets]
        assert min(hits) == 2 * size - n
        checked += len(hits)
    return checked

def main():
    cases = 0
    assert all(i < j for _, i, _, j in OPTIONAL), "event graph must be acyclic"
    for mask in range(1 << len(OPTIONAL)):
        edges = tuple(edge for bit, edge in enumerate(OPTIONAL) if mask & (1 << bit))
        states = reachable(edges)
        for cut in product(*(range(n + 1) for n in LENGTHS)):
            assert consistent(cut, edges) == (cut in states), (edges, cut)
            cases += 1
    assert cases == 2048
    print("cut/network cases:", cases)
    state = (1, 1, 0)
    in_flight = tuple(bit for bit, (p, i, q, j) in enumerate(OPTIONAL)
                      if state[p] >= i and state[q] < j)
    assert consistent(state, OPTIONAL) and in_flight == (0, 1)
    print("two send edges in flight at cut (1, 1, 0)")
    print("majority pairs checked:", quorum_checks())

if __name__ == "__main__":
    main()
