# Day 12: Structs

Day 11’s last intermediate exercise asked you to add ` completed` to a task title. What if we want to count completed tasks without reading every title?

A struct groups related values into one type and gives each value a name. We can keep the title unchanged and store the status in a separate field.

Allow 1–2 hours for the three levels and exercises. Run each example from the repository root.

```sh
cargo run -p day-012-structs --bin beginner
cargo run -p day-012-structs --bin intermediate
cargo run -p day-012-structs --bin advanced
```

## Beginner

In the [first example](beginner/main.rs), the definition lists the fields every task needs. An instance supplies the values for one task.

```rust
struct Task {
    id: u32,
    title: String,
    completed: bool,
}

let mut task = Task {
    id: 12,
    title: String::from("Review notes"),
    completed: false,
};

println!("{}", task.title);
task.completed = true;
```

A tuple like `(12, String::from("Review notes"), false)` also groups three values. With a tuple, you need to remember what `task.2` means. With a struct, `task.completed` tells you what the flag records.

The dot selects a field. Use `let mut task` when you need to change one. The same definition works for tasks you only read.

[Beginner exercises](beginner/EXERCISES.md)

## Intermediate

The [display and update example](intermediate/main.rs) uses the same task three times.

```rust
display_task(&task);
mark_completed(&mut task);
display_task(&task);
```

If `display_task` took a `Task` by value, the first call would move the task, including its title, into the function. The caller would lose access to it.

Instead, `&Task` lets the function read the fields. Once that call ends, `&mut Task` gives `mark_completed` exclusive access to update the original. The final call prints the new status. No title needs to be copied.

[Intermediate exercises](intermediate/EXERCISES.md)

## Advanced

The [tracker](advanced/main.rs) stores three tasks in an array. `print_counts` borrows a slice, counts completed tasks and subtracts that count from the total to get the pending count.

Task 12 is the second entry. Its ID is independent of its array position. `complete_by_id` walks a mutable slice and stops at the first matching ID. A missing ID requires checking every task. Repeating a completion request leaves the counts unchanged.

When the tracker closes, the final loop takes ownership of the tasks. In `archive_task`, `let title = task.title;` moves the String without copying its heap buffer. This is a **partial move**. We can still read `task.id` and `task.completed`, but we can't borrow the whole task until we replace the missing title.

[Advanced exercises](advanced/EXERCISES.md)

## Common mistakes

- Leaving out `completed` causes E0063. Supply an initial value such as `false` when creating the task.
- Assigning to `task.completed` on an immutable task causes E0594. Put `mut` on the binding in `let mut task`, outside the struct definition.
- Using `task.title` again after moving it causes E0382. If you only need to read it, use `let title = &task.title;` from the start.

## Learning outcome

You can model a task with named fields, update it by ID and decide when to borrow the task or take ownership of its title.
