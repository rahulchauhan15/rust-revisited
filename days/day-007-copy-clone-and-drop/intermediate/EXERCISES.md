# Intermediate exercises

## 1. Passing values to functions

Write one function that accepts an integer and another that accepts a `String`. Call both from `main`. After each call, try using the original argument again. Explain why the integer remains available while the `String` has moved. Then change the String function to return its argument so ownership comes back to `main`.

## 2. Clone selected names

Create an array of usernames and use a loop and a condition to build a separate `Vec<String>` containing names that match a criterion you choose. Clone each selected name into the new vector. Print both collections and explain why the original names remain available.
