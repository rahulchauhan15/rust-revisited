# Beginner exercises

## 1. Summarize a fixed set of API timings

Create an array with three response times in milliseconds. Print its length and the second timing using zero-based indexing. Add an explicit `[u32; 3]` annotation to a second array of three timeout limits.

Expected output for timings `[90, 140, 75]`:

```text
Timing count: 3
Second timing: 140 ms
```

## 2. Read request metadata

Create a tuple containing a route label and an HTTP status code. Print both fields once using tuple positions and again after destructuring them into descriptive names. Include an explicit tuple type annotation.

Expected output for `("/orders", 201)` should identify the route and status in both lines.
