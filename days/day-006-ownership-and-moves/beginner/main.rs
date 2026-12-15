fn main() {
    let first_name = String::from("Mira");
    let second_name = first_name;

    // `first_name` was moved, so only `second_name` can be used now.
    println!("Hello, {second_name}!");
}
