fn summarize_response(response_times_ms: [u32; 3]) -> (u32, u32) {
    let total_ms = response_times_ms[0] + response_times_ms[1] + response_times_ms[2];
    let slowest_ms = response_times_ms[0]
        .max(response_times_ms[1])
        .max(response_times_ms[2]);
    (total_ms, slowest_ms)
}

fn main() {
    let mut response_times_ms = [120, 85, 210];
    response_times_ms[1] = 95;
    let retry_delays_ms = [250; 3];
    let [fastest_sample_ms, second_sample_ms, third_sample_ms] = response_times_ms;
    println!("Samples: {fastest_sample_ms}, {second_sample_ms}, {third_sample_ms} ms");
    println!("Retry delays: {:?}", retry_delays_ms);

    let request_labels = ["/health", "/orders", "/checkout"];
    let status_codes = [200, 503, 201];
    let requested_index = 1;
    match request_labels.get(requested_index) {
        Some(label) => println!("Request label: {label}"),
        None => println!("No request label at index {requested_index}"),
    }
    match status_codes.get(requested_index) {
        Some(status_code) => println!("Status code: {status_code}"),
        None => println!("No status code at index {requested_index}"),
    }

    let (total_ms, slowest_ms) = summarize_response(response_times_ms);
    println!("Total sample time: {total_ms} ms; slowest: {slowest_ms} ms");

    let response_metadata = ("/orders", 503, 210u32);
    let (_, status_code, response_time_ms) = response_metadata;
    println!("Status {status_code} for {response_time_ms} ms");
}
