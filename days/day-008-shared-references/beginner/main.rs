fn take_name(name: String) {
    println!("Name: {name}");
}

fn print_name(name: &String) {
    println!("Borrowed name: {name}");
}

fn main() {
    let moved_name = String::from("Mira");
    take_name(moved_name);
    // moved_name cannot be used here: ownership moved into take_name.

    let name = String::from("Rahul");
    let borrowed_name = &name;
    println!("{borrowed_name}");
    println!("{name}");

    let first_reference = &name;
    let second_reference = &name;
    println!("First: {first_reference}; second: {second_reference}; owner: {name}");

    let city = String::from("Oslo");
    let borrowed_city = &city;
    println!("City reference: {borrowed_city}; owner: {city}");

    let language = String::from("Rust");
    let language_name = &language;
    let language_details = &language;
    println!(
        "Language: {language_name}; bytes: {}",
        language_details.len()
    );
    println!("Owner: {language}");

    // `borrowed_name` holds a reference, not a copied String. `name` remains
    // the owner. Multiple shared references are safe because they only read.
    print_name(&name);
}
