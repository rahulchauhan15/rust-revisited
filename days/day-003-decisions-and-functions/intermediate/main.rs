fn elapsed_ms(started_at_ms: u32, finished_at_ms: u32) -> u32 {
    finished_at_ms - started_at_ms
}

fn is_successful(status_code: u16) -> bool {
    status_code >= 200 && status_code < 300
}

fn classify_response(response_time_ms: u32, limit_ms: u32) -> &'static str {
    if response_time_ms <= limit_ms {
        "On time"
    } else {
        "Slow"
    }
}

fn print_request_result(status_code: u16, response_time_ms: u32) {
    if is_successful(status_code) {
        println!("Success: {}", classify_response(response_time_ms, 200));
    } else {
        println!("Request failed with status {status_code}");
    }
}

fn request_result(status_code: u16, response_time_ms: u32) -> &'static str {
    if !is_successful(status_code) {
        return "Request failed";
    }

    classify_response(response_time_ms, 200)
}

fn main() {
    let started_at_ms = 1_250;
    let finished_at_ms = 1_438;
    let request_elapsed_ms = elapsed_ms(started_at_ms, finished_at_ms);
    println!("Request took {request_elapsed_ms} ms");

    let status_code = 204;
    let request_succeeded = is_successful(status_code);
    let within_service_limit = request_elapsed_ms <= 200;
    let should_alert = !request_succeeded || !within_service_limit;
    println!("Alert needed: {should_alert}");

    print_request_result(status_code, request_elapsed_ms);
    let result_message = request_result(status_code, request_elapsed_ms);
    println!("Returned result: {result_message}");

    let local_note = "This name exists only inside main";
    println!("{local_note}");
}
