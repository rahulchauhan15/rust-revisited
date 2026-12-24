// &String borrows a whole String. &str also accepts literals and substrings.
fn print_name(name: &str) {
    println!("{name}");
}

// &[i32; 5] requires five elements. &[i32] accepts any length.
fn print_numbers(numbers: &[i32]) {
    println!("{numbers:?}");
}

fn main() {
    let name = String::from("Rahul Chauhan");
    print_name(&name); // Rust borrows the whole text as &str.
    print_name("Rahul"); // A literal already has type &str.
    print_name(&name[..5]); // The substring "Rahul" also has type &str.

    let pair = [1, 2];
    let mut numbers = [10, 20, 30, 40];
    print_numbers(&pair); // [1, 2]
    print_numbers(&numbers); // [10, 20, 30, 40]
    print_numbers(&numbers[1..3]); // [20, 30]

    // A mutable slice gives exclusive access to the original elements.
    let selected: &mut [i32] = &mut numbers[..2];
    selected[0] = 100;
    selected[1] = 200;

    // After the last use of selected, we can read numbers again.
    print_numbers(&numbers); // [100, 200, 30, 40]
}
