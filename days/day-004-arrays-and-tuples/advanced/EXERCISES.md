# Advanced exercises

## 1. Handle an index from a request parameter

Given a fixed array of three API response times, write a function that receives an index and safely returns the selected timing or reports that the requested sample does not exist. Exercise indexes `0`, `2`, and `3`. Do not use direct indexing for the runtime value.

Expected behavior: indexes `0` and `2` print their timings; index `3` prints a missing-sample message and the program continues.

## 2. Choose a readable representation

Represent an HTTP response with a request label, status code, timing, whether it was cached, and retry count. First use a tuple and destructure it, then define a small struct with named fields and print the same information. In a few sentences, explain which version makes call sites easier to read and why.

Use a success response such as `/orders`, `201`, `132 ms`, cached `false`, and `0` retries. Keep this focused on representation; do not add validation or new abstractions.
