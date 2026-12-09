struct HttpResponse {
    request_label: &'static str,
    status_code: u16,
    response_time_ms: u32,
}

fn main() {
    let response_times_ms = [84, 132, 205];
    let runtime_index = 3;
    match response_times_ms.get(runtime_index) {
        Some(response_time_ms) => println!("Response time: {response_time_ms} ms"),
        None => println!(
            "Index {runtime_index} is outside {} samples",
            response_times_ms.len()
        ),
    }

    // A constant out-of-range index is rejected at compile time:
    // let invalid_time = response_times_ms[3];
    // Indexing with runtime_index compiles, but would panic because it is out of range.
    // let invalid_time = response_times_ms[runtime_index];

    let response = HttpResponse {
        request_label: "/orders",
        status_code: 201,
        response_time_ms: 132,
    };
    println!(
        "{} returned {} in {} ms",
        response.request_label, response.status_code, response.response_time_ms
    );

    let positional_response = ("/orders", 201, 132u32, true, 2u8);
    let (request_label, status_code, response_time_ms, _, _) = positional_response;
    println!("{request_label}: status {status_code}, {response_time_ms} ms");
}
