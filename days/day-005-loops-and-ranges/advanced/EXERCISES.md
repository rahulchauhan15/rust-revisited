# Advanced exercises

## 1. Simulate a bounded request workload

Use request timing samples and a backlog to write small functions that count successful requests over a latency limit and calculate cycles needed to clear work in batches. Choose loops that make the stopping rules clear. Handle zero backlog and zero batch size, and ensure a retry or processing loop always makes progress or stops.

Check timings `[100, 200, 201, 300]` with a 200 ms limit (2 over and 2 at or below), and backlog/batch pairs `(0, 4)`, `(8, 4)`, `(10, 4)`, `(3, 4)`, `(10, 0)`. Valid cycle counts are 0, 2, 3, and 1; handle the zero batch as invalid. Explain what could make a `while remaining > 0` loop infinite and what can happen if an unsigned counter is decreased below zero.

## 2. Compare two implementations

Implement a fixed five-attempt request check twice: once with `for attempt in 1..=5`, and once with a mutable counter and `while`. Use `continue` to skip one designated attempt and `break` after simulated success. Explain which version makes the attempt limit and progress easier to verify, and what should happen when the maximum is zero.

As a boundary check, use `0..array.len()` to visit all indexes of a five-entry array. Show what indexes `0..=array.len()` would visit and identify the invalid one.
