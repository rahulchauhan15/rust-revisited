fn main() {
    // Invalid: the shared borrow is used after a String mutation.
    // let mut name = String::from("Rahul");
    // let borrowed_name = &name;
    // name.push_str(" Chauhan");
    // println!("{borrowed_name}");
    // error[E0502]: cannot borrow `name` as mutable because it is also borrowed as immutable

    let mut name = String::from("Rahul");
    let borrowed_name = &name;
    println!("{borrowed_name}");
    name.push_str(" Chauhan");
    println!("{name}");

    let mut status = String::from("pending");
    {
        let borrowed_status = &status;
        println!("Before update: {borrowed_status}");
    } // This inner scope limits the borrow.
    status.push_str(" review");
    println!("Updated status: {status}");

    let mut message = String::from("service started");
    let first_reference = &message;
    let second_reference = &message;
    println!("Message: {first_reference}");
    println!("Byte length: {}", second_reference.len());
    message.push_str(" successfully");
    println!("Updated: {message}");

    // If either reference is used here, its borrow must remain valid across
    // the mutation above, so the compiler rejects the conflicting access.
}
