fn main() {
    let name = String::from("Mira");

    {
        let inner_name = name;
        println!("Inside the nested scope: {inner_name}");
    } // `inner_name` goes out of scope, so its String is dropped here.

    // `name` is still in scope, but its value was moved to `inner_name`.
    // Uncommenting this line causes a compile error:
    // println!("Name: {name}");

    let city = String::from("Oslo");
    let next_city = city;
    println!("The moved String is now owned by {next_city}");
}
