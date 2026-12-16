# Advanced exercises

## 1. Clone only selected records

Create a small array of owned records with a name and score. Use a condition and loop to clone qualifying names into a result collection. Print both collections and describe which data was copied, cloned, or moved.

## 2. Observe cleanup order

Create a small custom type that implements `Drop` and print its identifier from `drop`. Put several values in nested scopes, move one value into another binding, and explicitly drop one value with `std::mem::drop`. Predict and then observe the cleanup order. Explain why a type with `Drop` cannot implement `Copy`.
