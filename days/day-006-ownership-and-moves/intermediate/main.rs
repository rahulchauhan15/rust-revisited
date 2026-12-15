fn print_name(name: String) {
    println!("Name: {name}");
}

fn give_name_back(name: String) -> String {
    name
}

fn main() {
    let name = String::from("Mira");
    print_name(name);
    // `name` moved into `print_name` and is dropped when that function ends.

    let name = String::from("Kai");
    let name = give_name_back(name);
    println!("Name returned to main: {name}");
}
