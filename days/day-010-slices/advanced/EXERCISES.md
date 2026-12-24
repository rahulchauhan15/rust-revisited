# Advanced exercises

## 1. Fix a borrowing conflict

Borrow `Red` from a mutable `String` containing `Red apple`.
Append `s` to the String and then try to print the slice.
Fix E0502 without cloning. Print both `Red` and `Red apples`.

## 2. Change both halves

Use `split_at_mut()` to divide `[1, 2, 3, 4]` into equal halves.
Change the last element of each half so the original array prints as `[1, 20, 3, 40]`.
