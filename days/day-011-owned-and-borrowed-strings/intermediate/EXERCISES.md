# Intermediate exercises

## 1. Print the byte length

Write `fn print_byte_length(text: &str)` using `.len()`.
Call it with the literal `"Hi"`, a reference to a String containing
`Review notes` and the slice `&task[..6]` of that String.
Expect 2, 12 and 6 bytes.

## 2. Complete a task

Write `fn complete(task: &mut String)` that appends `" completed"`.
Keep ownership with the caller and avoid cloning. After the call,
print the original variable and check that `Build` became `Build completed`.
