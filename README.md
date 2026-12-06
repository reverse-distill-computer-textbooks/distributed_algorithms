# Distributed Algorithms: study guide

Independent companion to Nancy A. Lynch, *Distributed Algorithms*, Morgan Kaufmann, first edition, 1996 (ISBN 9781558603486). The [publisher’s detailed contents](https://www.educate.elsevier.com/book/details/9781558603486) supplies the chapter and section numbers. Examples and questions are original and do not reproduce the textbook’s proofs, figures, or exercise solutions.

## Read and run

From the repository root, run `python3 -m http.server 8000`, then open [the searchable reader](http://localhost:8000/). It loads pinned browser dependencies for Markdown rendering, sanitization and highlighting. The Markdown links below also work without the reader.

[Python and Rust labs](labs/README.md) compare explicit legal interleavings against a direct definition of a consistent cut. A separate [TLA+ example](labs/Transfer.tla) checks conservation on an abstract channel at a finite bound. These executable checks illustrate invariants; they are not proofs of general algorithms or termination.

## Compare the models before comparing the algorithms

Write down the timing assumptions, allowed failures, delivery semantics, and progress assumptions before reading a theorem. A safety property can remain true while a run makes no progress. A termination theorem under a bound does not prove termination when the bound is absent. Comparing algorithms without naming the models can make valid results appear contradictory.

## Chapter index

- [1. Introduction](chapters/ch-01.md)
- [2. Modelling I: Synchronous Network Model](chapters/ch-02.md)
- [3. Leader Election in a Synchronous Ring](chapters/ch-03.md)
- [4. Algorithms in General Synchronous Networks](chapters/ch-04.md)
- [5. Distributed Consensus with Link Failures](chapters/ch-05.md)
- [6. Distributed Consensus with Process Failures](chapters/ch-06.md)
- [7. More Consensus Problems](chapters/ch-07.md)
- [8. Modelling II: Asynchronous System Model](chapters/ch-08.md)
- [9. Asynchronous Shared Memory Model](chapters/ch-09.md)
- [10. Mutual Exclusion](chapters/ch-10.md)
- [11. Resource Allocation](chapters/ch-11.md)
- [12. Consensus](chapters/ch-12.md)
- [13. Atomic Objects](chapters/ch-13.md)
- [14. Asynchronous Network Model](chapters/ch-14.md)
- [15. Basic Asynchronous Network Algorithms](chapters/ch-15.md)
- [16. Synchronizers](chapters/ch-16.md)
- [17. Shared Memory versus Networks](chapters/ch-17.md)
- [18. Logical Time](chapters/ch-18.md)
- [19. Consistent Global Snapshots and Stable Property Detection](chapters/ch-19.md)
- [20. Network Resource Allocation](chapters/ch-20.md)
- [21. Asynchronous Network Computing with Process Failures](chapters/ch-21.md)
- [22. Data Link Protocols](chapters/ch-22.md)
- [23. Partially Synchronous System Models](chapters/ch-23.md)
- [24. Mutual Exclusion with Partial Synchrony](chapters/ch-24.md)
- [25. Consensus with Partial Synchrony](chapters/ch-25.md)
