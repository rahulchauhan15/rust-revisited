# Advanced exercises

## 1. Return a new label

Fix this function so the caller can print the label after the function returns.
Change the return type and the final expression. Avoid cloning.

```rust
// fn label(name: &str) -> &str {
//     let mut text = String::from("Guest: ");
//     text.push_str(name);
//     text.as_str()
// }
```

Check that `label("Mira")` returns `Guest: Mira`. Who owns the text now?

## 2. Borrow the first word

Write `fn first_word(text: &str) -> &str` without allocating or cloning.
Use a space as the separator. Try `text.find(' ')`. It gives `Some(index)`
with the byte position of the first space, or `None` if there is no space.
In that case, return the whole input.

Check that `""` gives `""`, `"Rust"` gives `"Rust"` and
`"Rust is fun"` gives `"Rust"`.
