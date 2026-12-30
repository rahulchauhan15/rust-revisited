# Intermediate exercises

## 1. Check a pizza price

Write `validate_price(price: u32) -> Result<u32, &'static str>`.
Accept only prices greater than zero. Try 0 and 1 and print either
the accepted price or a helpful error.

## 2. Read a quantity from text

Try `"3"`, `"0"`, `"10"`, `"11"` and `"abc"`. Parse each input and
call `validate_quantity` only when parsing succeeds. Show a different
message for each kind of failure. Put `"abc"` first and check that
the remaining inputs still get processed.
