# Beginner exercises

## 1. Build a full name

Create a mutable `String` containing `Mira`. Append a space and the last name
`Shah` with `push_str`. Print the result and check that it reads `Mira Shah`.

## 2. Borrow a message

Start with the literal `"Good morning"`. Convert it to a `String` with
`.to_string()`, then borrow that String as `&str` with `.as_str()`.
Print the borrowed text and the owner. Which step copied the text?
