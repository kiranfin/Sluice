use super::*;

const ERROR: Option<LogLevel> = Some(LogLevel::Error);
const WARNING: Option<LogLevel> = Some(LogLevel::Warning);
const INFO: Option<LogLevel> = Some(LogLevel::Info);
const DEBUG: Option<LogLevel> = Some(LogLevel::Debug);

fn each(lines: &[(&str, Option<LogLevel>)]) {
    for (line, level) in lines {
        assert_eq!(log_level(line), *level, "{line}");
    }
}

#[test]
fn nginx_names_the_level_in_brackets() {
    each(&[
        (
            "2026/12/27 10:02:11 [error] 812#812: *5 open() \"/var/www/a\" failed (2: No such file)",
            ERROR,
        ),
        (
            "2026/12/27 10:02:11 [crit] 812#812: *5 connect() failed",
            ERROR,
        ),
        (
            "2026/12/27 10:02:11 [warn] 812#812: an upstream response is buffered",
            WARNING,
        ),
        (
            "2026/12/27 10:02:11 [notice] 1#1: signal process started",
            INFO,
        ),
        ("2026/12/27 10:02:11 [debug] 1#1: epoll add", DEBUG),
    ]);
}

#[test]
fn apache_and_php_are_read_too() {
    each(&[
        (
            "[Sun Dec 27 10:00:00.123456 2026] [php:error] [pid 7] [client 10.0.0.1:52] oops",
            ERROR,
        ),
        (
            "[Sun Dec 27 10:00:00.123456 2026] [core:warn] [pid 7] AH00098: pid file overwritten",
            WARNING,
        ),
        (
            "[Sun Dec 27 10:00:00.123456 2026] [mpm_event:notice] [pid 7] AH00489: resuming",
            INFO,
        ),
        (
            "[27-Dec-2026 10:00:00 UTC] PHP Fatal error:  Uncaught Exception: boom",
            ERROR,
        ),
        (
            "[27-Dec-2026 10:00:00 UTC] PHP Warning:  Undefined variable $a",
            WARNING,
        ),
        (
            "[27-Dec-2026 10:00:00 UTC] PHP Notice:  Undefined index",
            INFO,
        ),
    ]);
}

#[test]
fn laravel_and_json_lines_carry_a_level() {
    each(&[
        (
            "[2026-12-27 10:00:00] production.ERROR: SQLSTATE[HY000] [2002] refused",
            ERROR,
        ),
        (
            "[2026-12-27 10:00:00] local.WARNING: cache is cold",
            WARNING,
        ),
        ("[2026-12-27 10:00:00] local.DEBUG: took 3 ms", DEBUG),
        (
            r#"{"time":"2026-12-27T10:00:00Z","level":"error","msg":"x"}"#,
            ERROR,
        ),
        (
            r#"{"severity": "WARNING", "message": "error rate"}"#,
            WARNING,
        ),
        (r#"{"level":"info","msg":"no error here"}"#, INFO),
    ]);
}

#[test]
fn systemd_and_sshd_say_that_something_failed() {
    each(&[
        (
            "Dec 27 10:00:00 web systemd[1]: Failed to start nginx.service - web server.",
            ERROR,
        ),
        (
            "Dec 27 10:00:00 web sshd[990]: Failed password for invalid user admin",
            ERROR,
        ),
        (
            "Dec 27 10:00:00 web systemd[1]: Started nginx.service.",
            None,
        ),
    ]);
}

#[test]
fn a_request_is_judged_by_its_status_alone() {
    let request = |request: &str, status: u16| {
        format!(
            "10.0.0.1 - - [27/Dec/2026:10:00:00 +0000] \"{request}\" {status} 12 \"-\" \"curl\""
        )
    };
    assert_eq!(log_level(&request("GET /error HTTP/1.1", 200)), None);
    assert_eq!(log_level(&request("GET /a HTTP/1.1", 404)), WARNING);
    assert_eq!(log_level(&request("POST /b HTTP/2.0", 502)), ERROR);
    assert_eq!(log_level(&request("-", 400)), WARNING);
}

#[test]
fn a_word_far_behind_is_only_part_of_the_message() {
    let long = format!("{} error", "a".repeat(200));
    each(&[
        (&long, None),
        (
            "one two three four five six seven eight nine ten eleven twelve error",
            None,
        ),
        ("0 errors, all warnings fixed", None),
        ("the upload failed", None),
        ("", None),
    ]);
}

#[test]
fn the_lines_of_a_trace_go_on() {
    for line in [
        "    at com.example.Main.run(Main.java:12)",
        "#0 /srv/app/index.php(3): run()",
        "Stack trace:",
        "[stacktrace]",
        "Caused by: java.io.IOException",
        "\"} ",
    ] {
        assert!(goes_on(line), "{line}");
    }
    assert!(!goes_on("# a heading"));
    assert!(!goes_on("2026/12/27 [error] x"));
    assert!(!goes_on(""));
}
