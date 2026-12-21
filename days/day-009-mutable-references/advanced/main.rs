fn increment(value: &mut i32) {
    *value += 1;
}

fn main() {
    // E0499: using first later keeps its borrow active when second is created.
    // let mut count = 10;
    // let first = &mut count;
    // let second = &mut count;
    // *first += 1;
    // *second += 1;

    let mut count = 10;
    let first = &mut count;
    *first += 1;
    // first is still in scope, but its borrow can end before this line.
    let second = &mut count;
    *second += 1;
    println!("Sequential updates: {count}");

    // E0502: the later read needs the shared borrow across the mutable borrow.
    // let mut status = String::from("Pending");
    // let shared = &status;
    // let update = &mut status;
    // println!("{shared}");
    // update.push_str(" review");

    let mut status = String::from("Pending");
    let shared = &status;
    println!("Before: {shared}");
    // Finish reading before borrowing for the update.
    let update = &mut status;
    update.push_str(" review");
    println!("After: {status}");

    {
        let mut number = 10;
        let first = &mut number;
        // This assignment moves the reference into second.
        let second = first;
        *second += 5;
        // E0382: first no longer holds the reference, even after second's last use.
        // *first += 5;
        println!("After moving the reference: {number}");
    }

    {
        let mut number = 10;
        let first = &mut number;
        // *first selects the original number. &mut borrows it again.
        let second = &mut *first;
        *second += 5;
        // The reborrow can end here, so first is usable again.
        *first += 5;
        println!("After reborrowing: {number}");
    }

    {
        let mut count = 10;
        let reference = &mut count;
        // The parameter expects &mut i32. Rust implicitly reborrows for each call.
        // increment returns without keeping the borrow, so we can reuse reference.
        increment(reference);
        increment(reference);
        println!("{reference}");
    }

    {
        let mut count = 10;
        let reference = &mut count;
        // Explicit reborrowing writes out the temporary borrow for each call.
        increment(&mut *reference);
        increment(&mut *reference);
        println!("{reference}");
    }
}
