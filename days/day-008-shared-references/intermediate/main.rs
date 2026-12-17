fn print_name(name: &String) {
    println!("Name: {name}");
}

fn is_name_empty(name: &String) -> bool {
    name.is_empty()
}

fn total_time(times: &[i32; 5]) -> i32 {
    let mut total = 0;
    for time in times {
        total += time;
    }
    total
}

fn read_message(message: &String) {
    println!("Message: {message}");
}

fn print_username(username: &String) {
    println!("Username: {username}");
}

fn username_is_long_enough(username: &String) -> bool {
    username.len() >= 5
}

fn count_slow_responses(times: &[i32; 5]) -> i32 {
    let mut count = 0;
    for time in times {
        if *time > 200 {
            count += 1;
        }
    }
    count
}

fn main() {
    let name = String::from("Mira");
    print_name(&name);
    println!("Is empty: {}", is_name_empty(&name));
    println!("Still owned here: {name}");

    let response_times = [120, 240, 180, 310, 150];
    println!("Total: {} ms", total_time(&response_times));
    // This integer array implements Copy; borrowing is still explicit here.
    println!("First response: {} ms", response_times[0]);

    let message = String::from("Build complete");
    // Cloning just to let a read-only function accept a String duplicates text.
    read_message(&message);
    println!("Original message: {message}");

    let username = String::from("rahul");
    print_username(&username);
    println!(
        "At least five bytes: {}",
        username_is_long_enough(&username)
    );
    println!("Original username: {username}");

    let api_times = [95, 220, 310, 180, 275];
    println!("Total API time: {} ms", total_time(&api_times));
    println!("Over 200 ms: {}", count_slow_responses(&api_times));
    println!("Original API times: {api_times:?}");
}
