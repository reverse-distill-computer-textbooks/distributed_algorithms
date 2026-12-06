use std::collections::HashSet;

type Cut = [usize; 3];
type Edge = (usize, usize, usize, usize);
const LENGTHS: Cut = [3, 3, 3];
const OPTIONAL: [Edge; 5] = [(0, 1, 1, 2), (1, 1, 2, 3), (2, 1, 0, 3),
                              (0, 2, 2, 3), (2, 2, 1, 3)];

fn consistent(cut: Cut, edges: &[Edge]) -> bool {
    edges.iter().all(|&(p, i, q, j)| cut[q] < j || cut[p] >= i)
}

fn reachable(edges: &[Edge]) -> HashSet<Cut> {
    let initial = [0; 3];
    let mut states = HashSet::from([initial]);
    let mut todo = vec![initial];
    while let Some(state) = todo.pop() {
        for process in 0..3 {
            let count = state[process];
            if count == LENGTHS[process] { continue; }
            if edges.iter().any(|&(p, i, q, j)| q == process && j == count + 1 && state[p] < i) {
                continue;
            }
            let mut candidate = state;
            candidate[process] += 1;
            if states.insert(candidate) { todo.push(candidate); }
        }
    }
    states
}

fn quorum_checks() -> usize {
    let mut checked = 0;
    for n in 1..=7 {
        let size = n / 2 + 1;
        let quorums: Vec<_> = (0_u32..1 << n).filter(|x| x.count_ones() == size).collect();
        let minimum = quorums.iter().flat_map(|a| quorums.iter().map(move |b| (a & b).count_ones()))
            .min().unwrap();
        assert_eq!(minimum, 2 * size - n);
        checked += quorums.len() * quorums.len();
    }
    checked
}

fn main() {
    assert!(OPTIONAL.iter().all(|&(_, i, _, j)| i < j));
    let mut cases = 0;
    for mask in 0..1 << OPTIONAL.len() {
        let edges: Vec<_> = OPTIONAL.iter().copied().enumerate()
            .filter_map(|(bit, edge)| ((mask & (1 << bit)) != 0).then_some(edge)).collect();
        let states = reachable(&edges);
        for a in 0..=LENGTHS[0] {
            for b in 0..=LENGTHS[1] {
                for c in 0..=LENGTHS[2] {
                    let cut = [a, b, c];
                    assert_eq!(consistent(cut, &edges), states.contains(&cut), "{edges:?} at {cut:?}");
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 2048);
    println!("cut/network cases: {cases}");
    let state = [1, 1, 0];
    let in_flight: Vec<_> = OPTIONAL.iter().enumerate()
        .filter_map(|(bit, &(p, i, q, j))| (state[p] >= i && state[q] < j).then_some(bit))
        .collect();
    assert!(consistent(state, &OPTIONAL) && in_flight == [0, 1]);
    println!("two send edges in flight at cut (1, 1, 0)");
    println!("majority pairs checked: {}", quorum_checks());
}
