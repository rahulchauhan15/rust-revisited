# Advanced exercises

## 1. Fix the status update

Create a mutable `String` containing an order status. Borrow it, attempt to update it, and then use the reference. Identify the compiler error and fix the code without cloning or removing the original output.

## 2. End both log borrows

Create a mutable `String` containing a log message. Borrow it from two places. Use one reference to print the message and the other to check its byte length. Append information to the original message. Arrange the statements so the code compiles without cloning, then explain when each borrow ends.
