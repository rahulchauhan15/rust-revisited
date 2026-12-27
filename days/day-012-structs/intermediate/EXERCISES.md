# Intermediate exercises

## 1. Print a reminder

Write `fn print_reminder(task: &Task)` that prints the ID and title only for
a pending task. Call it before and after marking the same task complete.
Check that you see just one reminder.

## 2. Correct a title

Write `fn rename_task(task: &mut Task, new_title: String)`. Change
`Review notse` to `Review notes` and display the task again in the caller.
Check that the ID and completion status are unchanged.
