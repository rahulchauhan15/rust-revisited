# Day 1 · How long did this request take?

Yesterday we asked how much time a faster program could actually save. Today we’ll put numbers on that question. All three examples use made-up timings and run offline.

## Pick a starting point

| Folder | Question | Open this file |
| --- | --- | --- |
| Beginner | Three steps run one after another. How long do they take? | [add_request_stages.rs](beginner/add_request_stages.rs) |
| Intermediate | A timer includes the database call. Which numbers can I add? | [read_nested_timings.rs](intermediate/read_nested_timings.rs) |
| Advanced | When would combining twelve database calls into one pay off? | [compare_database_round_trips.rs](advanced/compare_database_round_trips.rs) |

From the repository root, run these two commands. Replace `beginner` with your chosen folder if needed.

```sh
cd days/day-001-request-timings/beginner
cargo run
```

Read the matching `.rs` file. The exercises and answer checks are below the program in that same file. For a one-hour session, spend ten minutes tracing the original numbers, thirty making and checking your changes, and twenty working the last exercise from scratch. For a second hour, try the next example or swap inputs with someone and predict their output before you run it.

New to Cargo? Follow the [setup guide](../../START_HERE.md) first.
