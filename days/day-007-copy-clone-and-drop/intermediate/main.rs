fn print_attempts(attempts: [i32; 3]) {
    for attempt in attempts {
        println!("Attempt value: {attempt}");
    }
} // The copied array parameter goes out of scope here.

fn take_message(message: String) {
    println!("Received: {message}");
} // The owned String is dropped when this function ends.

struct Receipt(String);

impl Drop for Receipt {
    fn drop(&mut self) {
        println!("Cleaning up receipt: {}", self.0);
    }
}

fn main() {
    let attempts = [1, 2, 3];
    print_attempts(attempts);
    println!("Array remains usable: {}", attempts[0]);

    let message = String::from("ready");
    take_message(message);
    // Ownership moved into the function and its parameter is dropped at return.

    let receipt = Receipt(String::from("order-42"));
    let transferred = receipt;
    println!("Value is now owned by transferred");
    drop(transferred); // Explicitly run its destructor here.
}
