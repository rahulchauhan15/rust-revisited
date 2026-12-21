fn main() {
    // mut lets us change count. &mut lends exclusive access to it.
    let mut count = 10;
    let reference = &mut count;
    // * dereferences the reference, so += updates count itself.
    *reference += 5;
    // The borrow can end at the last use of reference.
    println!("Count: {count}");

    let mut message = String::from("Build");
    let reference = &mut message;
    // Rust follows the reference automatically to find the String method.
    reference.push_str(" complete");
    println!("Message: {message}");

    // A binding is the name introduced by let. Can we reassign it?
    // Separately, can we change the value through it?
    {
        let value = 10;
        // Fixed binding, read-only access.
        let reference = &value;
        println!("Read: {reference}");
    }

    {
        let value = 10;
        let other = 20;
        // mut before the name lets us point elsewhere. Both borrows are shared.
        let mut reference = &value;
        println!("First read: {reference}");
        reference = &other;
        println!("Second read: {reference}");
    }

    {
        let mut value = 10;
        // The binding stays fixed, but &mut lets us change value.
        let reference = &mut value;
        *reference += 1;
        println!("Updated: {value}");
    }

    {
        let mut value = 10;
        let mut other = 20;
        // We can both change the value and point the reference elsewhere.
        let mut reference = &mut value;
        *reference += 1;
        reference = &mut other;
        *reference += 2;
        println!("Both updated: {value}, {other}");
    }
}
