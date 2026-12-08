fn elapsed_ms(started_at_ms: u32, finished_at_ms: u32) -> Option<u32> {
    finished_at_ms.checked_sub(started_at_ms)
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

fn request_status(status_code: u16, response_time_ms: u32, limit_ms: u32) -> &'static str {
    if !is_successful(status_code) {
        return "Failed";
    }

    classify_response(response_time_ms, limit_ms)
}

fn request_status_with_timing(
    status_code: u16,
    started_at_ms: u32,
    finished_at_ms: u32,
    limit_ms: u32,
) -> &'static str {
    if !is_successful(status_code) {
        return "Failed";
    }

    let Some(response_time_ms) = elapsed_ms(started_at_ms, finished_at_ms) else {
        return "Invalid timing";
    };

    classify_response(response_time_ms, limit_ms)
}

fn main() {
    let limit_ms = 200;
    println!("199 ms: {}", request_status(200, 199, limit_ms));
    println!("200 ms: {}", request_status(200, 200, limit_ms));
    println!("201 ms: {}", request_status(200, 201, limit_ms));

    let boundary_bug = 200 < limit_ms;
    println!("Incorrect < comparison says 200 ms is on time: {boundary_bug}");

    let failed_request = request_status(503, 10_000, limit_ms);
    println!("Failed request: {failed_request}");

    let reversed_clock = elapsed_ms(900, 850);
    println!("Reversed clock timing: {reversed_clock:?}");
    let measured_request = request_status_with_timing(200, 1_000, 1_199, limit_ms);
    println!("Measured request: {measured_request}");

    let request_succeeded = false;
    let response_time_ms = 0;
    let should_alert = !request_succeeded || response_time_ms > limit_ms;
    let reportable_success = request_succeeded && response_time_ms <= limit_ms;
    println!("Alert for failed request: {should_alert}");
    println!("Reportable success: {reportable_success}");
}
