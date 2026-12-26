# Day 11: Owned and Borrowed Strings (String vs &str)

Allow 1–2 hours for the three levels and exercises. Run each example from the repository root.

```sh
cargo run -p day-011-owned-and-borrowed-strings --bin beginner
cargo run -p day-011-owned-and-borrowed-strings --bin intermediate
cargo run -p day-011-owned-and-borrowed-strings --bin advanced
```

## Beginner

In the [greeting example](beginner/main.rs), the literal `"Mira"` is a `&str` pointing to text stored in the program. Both `String::from("Mira")` and `"Mira".to_string()` copy those bytes into a new owned `String`.

A `String` keeps a pointer to its heap buffer, its length and its capacity. Length counts the bytes in use. Capacity tells you how many bytes the buffer can hold before it needs to grow. When `push_str` runs out of room, the String can request a larger buffer. The exact capacity can vary.

A `&str` holds a pointer and a byte length. Calling `name.as_str()` borrows the bytes that `name` owns. It allocates nothing. Appending that view to the message copies the name's bytes into the message, and the original name stays usable.

[Beginner exercises](beginner/EXERCISES.md)

## Intermediate

Choose a parameter based on what the [task function](intermediate/main.rs) needs to do.

| Parameter | When to use it |
| --- | --- |
| `&str` | Read text. Rust can pass `&task` as a slice, so the same function accepts a String reference, a literal or part of a word or sentence. |
| `&String` | Inspect the owning String's buffer, for example to calculate spare capacity. A literal or substring alone cannot supply that information. |
| `&mut String` | Append text in place while the caller keeps ownership. |
| `String` | Take ownership when the caller is done with the value. The reminder can reuse the task's buffer and return it to the caller. |

[Intermediate exercises](intermediate/EXERCISES.md)

## Advanced

The [message example](advanced/main.rs) makes two different promises.

- `greeting` builds new text. Returning a slice of its local String would leave the caller pointing at freed memory (E0515). Returning the String moves ownership to the caller without cloning its buffer.
- `recipient` returns a view into the input. `strip_prefix` gives `Some` with the remaining slice if the greeting matches. Otherwise it gives `None` and we return the full input. Neither path allocates.

The caller must keep the source alive while using that view. After the last read of `name`, the caller can borrow the message mutably. Each call to `add_emphasis` borrows it again just for that call.

[Advanced exercises](advanced/EXERCISES.md)
