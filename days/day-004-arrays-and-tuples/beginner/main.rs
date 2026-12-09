fn main() {
    let response_times_ms = [120, 85, 210];
    let retry_delays_ms: [u32; 3] = [100, 250, 500];

    println!("First response: {} ms", response_times_ms[0]);
    println!("Checks recorded: {}", response_times_ms.len());
    println!("Second retry delay: {} ms", retry_delays_ms[1]);

    let request: (&str, u16) = ("/health", 200);
    println!("{} returned {}", request.0, request.1);

    let (request_label, status_code) = request;
    println!("{request_label} status: {status_code}");
}
