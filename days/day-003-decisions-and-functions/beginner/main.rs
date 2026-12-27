fn is_on_time(response_time_ms: u32) -> bool {
    response_time_ms <= 200
}

fn response_status(response_time_ms: u32) -> &'static str {
    if response_time_ms <= 200 {
        "On time"
    } else {
        "Slow"
    }
}

fn main() {
    let measured_ms = 200;
    let limit_ms = 200;
    let exactly_at_limit = measured_ms == limit_ms;
    let is_different = 199 != 200;
    let is_faster = 199 < 200;
    let is_slower = 201 > 200;
    let at_or_below_limit = measured_ms <= limit_ms;
    let at_or_above_limit = measured_ms >= limit_ms;
    println!("{exactly_at_limit}, {is_different}, {is_faster}, {is_slower}");
    println!("{at_or_below_limit}, {at_or_above_limit}");

    let request_succeeded = true;
    let is_on_time = is_on_time(199);
    let should_report_success = request_succeeded && is_on_time;
    let should_retry = !request_succeeded || !is_on_time;
    println!("Report success: {should_report_success}; retry: {should_retry}");

    println!("199 ms: {}", response_status(199));
    println!("200 ms: {}", response_status(200));
    println!("201 ms: {}", response_status(201));

    let response_time_ms = 201;
    let status = if response_time_ms <= 200 {
        "On time"
    } else if response_time_ms <= 500 {
        "Delayed"
    } else {
        "Very slow"
    };
    println!("Current status: {status}");

    let message = if request_succeeded {
        "Request completed"
    } else {
        "Request failed"
    };
    println!("{message}");
}
