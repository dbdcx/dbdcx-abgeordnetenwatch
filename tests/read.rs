//! The functions through `dbdcx-driver`, which answers their requests with the files of tests/answers: the first two
//! records of real answers, with short geometries and texts.

use std::cell::RefCell;
use std::sync::LazyLock;

use dbdcx::arrow_array::cast::AsArray;
use dbdcx::arrow_array::types::{Date32Type, Float64Type, Int64Type};
use dbdcx::arrow_array::{Array, RecordBatch};
use dbdcx::arrow_schema::DataType;
use dbdcx_driver::{Argument, Call, Extension, Host, HttpRequest, HttpResponse, Kind, Output, Result};

static EXTENSION: LazyLock<Extension> = LazyLock::new(|| {
    let path = std::env::var_os("EXTENSION_WASM").expect("EXTENSION_WASM is set by bazel test");
    Extension::load_file(path).unwrap()
});

/// Answers requests with a function that also gets the number of the requests before, and keeps them.
struct Source<F> {
    answer: F,
    requests: RefCell<Vec<HttpRequest>>,
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Source<F> {
    fn new(answer: F) -> Self {
        Self {
            answer,
            requests: RefCell::default(),
        }
    }
}

impl<F: Fn(&HttpRequest, usize) -> HttpResponse> Host for Source<F> {
    fn http(&self, request: HttpRequest) -> Result<HttpResponse> {
        let count = self.requests.borrow().len();
        self.requests.borrow_mut().push(request.clone());
        Ok((self.answer)(&request, count))
    }
}

fn respond(status: u16, body: impl Into<Vec<u8>>) -> HttpResponse {
    HttpResponse {
        status,
        headers: Vec::new(),
        body: body.into(),
    }
}

fn file(name: &str) -> Vec<u8> {
    std::fs::read(format!("tests/answers/{name}")).unwrap()
}

fn text(text: &str) -> Argument {
    Argument::Text(text.into())
}

fn run(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> Result<Output> {
    let mut call = Call::new(Kind::Table, function);
    call.arguments = arguments.into();
    let output = EXTENSION.run(&call, host)?;
    assert_eq!(output.live_http_requests, 0, "every request was dropped");
    Ok(output)
}

fn error(function: &str, arguments: impl Into<Vec<Argument>>, host: &dyn Host) -> String {
    match run(function, arguments, host) {
        Ok(_) => panic!("{function} did not fail"),
        Err(error) => error.0,
    }
}

/// The values of a column as texts, `NULL` for NULL. Dates are days since 1970, and times microseconds.
fn column(output: &Output, name: &str) -> Vec<String> {
    let values = |batch: RecordBatch| {
        let column = batch
            .column_by_name(name)
            .unwrap_or_else(|| panic!("a column {name}"))
            .clone();
        let value = move |row| {
            if column.is_null(row) {
                return "NULL".to_owned();
            }
            match column.data_type() {
                DataType::Int64 => column.as_primitive::<Int64Type>().value(row).to_string(),
                DataType::Float64 => column.as_primitive::<Float64Type>().value(row).to_string(),
                DataType::Boolean => column.as_boolean().value(row).to_string(),
                DataType::Date32 => column.as_primitive::<Date32Type>().value(row).to_string(),
                _ => column.as_string::<i32>().value(row).to_owned(),
            }
        };
        (0..batch.num_rows()).map(value).collect::<Vec<_>>()
    };
    output.batches().unwrap().into_iter().flat_map(values).collect()
}

/// Runs a function whose requests go to the URL and are answered with the file, and compares some columns.
fn reads(function: &str, arguments: impl Into<Vec<Argument>>, url: &str, answer: &str, columns: &[(&str, &[&str])]) {
    let source = Source::new(|_, _| respond(200, file(answer)));
    let output = run(function, arguments, &source).unwrap();
    for request in source.requests.borrow().iter() {
        assert!(
            request.method == "GET" && request.url.starts_with(url),
            "{}",
            request.url
        );
    }
    for (name, values) in columns {
        assert_eq!(column(&output, name), *values, "{name}");
    }
}

#[test]
fn reads_abgeordnetenwatch_periods() {
    reads(
        "abgeordnetenwatch_periods",
        [],
        "https://api.abgeordnetenwatch.de/api/v2/parliament-periods",
        "abgeordnetenwatch_periods.json",
        &[
            ("id", &["178", "177"]),
            (
                "label",
                &["Sachsen-Anhalt 2026 - 2031", "Mecklenburg-Vorpommern 2026 - 2031"],
            ),
            ("type", &["legislature", "legislature"]),
            ("parliament_id", &["8", "9"]),
            ("parliament", &["Sachsen-Anhalt", "Mecklenburg-Vorpommern"]),
            ("election_date", &["NULL", "NULL"]),
            ("start_date", &["20732", "20746"]),
            ("end_date", &["22582", "22582"]),
            (
                "url",
                &[
                    "https://api.abgeordnetenwatch.de/sachsen-anhalt",
                    "https://api.abgeordnetenwatch.de/mecklenburg-vorpommern",
                ],
            ),
        ],
    );
}

#[test]
fn reads_abgeordnetenwatch_polls() {
    reads(
        "abgeordnetenwatch_polls",
        [Argument::Integer(161)],
        "https://api.abgeordnetenwatch.de/api/v2/polls",
        "abgeordnetenwatch_polls.json",
        &[
            ("id", &["6846", "6845"]),
            (
                "label",
                &[
                    "Gesetzliche Rentenversicherung für Bundestagsabgeordnete (Antrag Grüne)",
                    "Ablehnung eines Antrags der Linken zur Altersversorgung von Abgeordneten (Beschlussempfehlung)",
                ],
            ),
            ("date", &["20805", "20805"]),
            ("accepted", &["false", "true"]),
            ("period_id", &["161", "161"]),
            ("period", &["Bundestag 2025 - 2029", "Bundestag 2025 - 2029"]),
            (
                "introduction",
                &[
                    "<p><span>Auch die </span><a class=\"link-committees\" href=\"https://www.abgeordnet",
                    "<p>Der Bundestag hat über <a class=\"link-read-more\" href=\"https://www.bundestag.",
                ],
            ),
        ],
    );
}

#[test]
fn reads_abgeordnetenwatch_votes() {
    reads(
        "abgeordnetenwatch_votes",
        [Argument::Integer(6846)],
        "https://api.abgeordnetenwatch.de/api/v2/votes",
        "abgeordnetenwatch_votes.json",
        &[
            ("id", &["700487", "700486"]),
            ("poll_id", &["6846", "6846"]),
            (
                "poll",
                &[
                    "Gesetzliche Rentenversicherung für Bundestagsabgeordnete (Antrag Grüne)",
                    "Gesetzliche Rentenversicherung für Bundestagsabgeordnete (Antrag Grüne)",
                ],
            ),
            ("mandate_id", &["72158", "70826"]),
            (
                "mandate",
                &[
                    "Felix Winter (Bundestag 2025 - 2029)",
                    "Katrin Zschau (Bundestag 2025 - 2029)",
                ],
            ),
            ("group_id", &["420", "425"]),
            (
                "group_name",
                &[
                    "BÜNDNIS 90/\u{ad}DIE GRÜNEN (Bundestag 2025 - 2029)",
                    "SPD (Bundestag 2025 - 2029)",
                ],
            ),
            ("vote", &["yes", "no"]),
            ("reason_no_show", &["NULL", "NULL"]),
        ],
    );
}

#[test]
fn reads_abgeordnetenwatch_mandates() {
    reads(
        "abgeordnetenwatch_mandates",
        [Argument::Integer(161)],
        "https://api.abgeordnetenwatch.de/api/v2/candidacies-mandates",
        "abgeordnetenwatch_mandates.json",
        &[
            ("id", &["72431", "72430"]),
            (
                "label",
                &[
                    "Ingo Tebje (Bremen 2023 - 2027)",
                    "Michel-Friedrich Schiefler (Mecklenburg-Vorpommern 2026 - 2031)",
                ],
            ),
            ("type", &["mandate", "mandate"]),
            ("politician_id", &["166058", "177024"]),
            ("politician", &["Ingo Tebje", "Michel-Friedrich Schiefler"]),
            ("period_id", &["146", "177"]),
            ("period", &["Bremen 2023 - 2027", "Mecklenburg-Vorpommern 2026 - 2031"]),
            ("start_date", &["20794", "20790"]),
            ("end_date", &["NULL", "NULL"]),
            (
                "constituency",
                &[
                    "1 - Bremen (Bremen 2023 - 2027)",
                    "23 - Vorpommern-Rügen I (Mecklenburg-Vorpommern 2026 - 2031)",
                ],
            ),
            ("constituency_result", &["NULL", "35.3"]),
            (
                "electoral_list",
                &[
                    "Wahlbereich Bremen (Bremen 2023 - 2027)",
                    "Landesliste SPD (Mecklenburg-Vorpommern 2026 - 2031)",
                ],
            ),
            ("list_position", &["8", "28"]),
            ("mandate_won", &["moved_up", "moved_up"]),
        ],
    );
}

#[test]
fn reads_abgeordnetenwatch_politicians() {
    reads(
        "abgeordnetenwatch_politicians",
        [Argument::Null, text("Merz")],
        "https://api.abgeordnetenwatch.de/api/v2/politicians",
        "abgeordnetenwatch_politicians.json",
        &[
            ("id", &["185739", "185738"]),
            ("name", &["Thorsten Schneider", "Florian Funk"]),
            ("first_name", &["Thorsten", "Florian"]),
            ("last_name", &["Schneider", "Funk"]),
            ("title", &["NULL", "NULL"]),
            ("sex", &["NULL", "m"]),
            ("year_of_birth", &["1977", "1998"]),
            ("party_id", &["1", "1"]),
            ("party", &["SPD", "SPD"]),
            ("education", &["Bankkaufmann", "NULL"]),
            ("occupation", &["NULL", "NULL"]),
            ("residence", &["Koblenz-Karthause", "NULL"]),
            ("questions", &["NULL", "NULL"]),
            ("questions_answered", &["NULL", "NULL"]),
            ("wikidata_id", &["NULL", "NULL"]),
            (
                "url",
                &[
                    "https://api.abgeordnetenwatch.de/profile/thorsten-schneider-0",
                    "https://api.abgeordnetenwatch.de/profile/florian-funk",
                ],
            ),
        ],
    );
}

#[test]
fn reads_abgeordnetenwatch_sidejobs() {
    reads(
        "abgeordnetenwatch_sidejobs",
        [text("2026-01-01")],
        "https://api.abgeordnetenwatch.de/api/v2/sidejobs",
        "abgeordnetenwatch_sidejobs.json",
        &[
            ("id", &["21779", "21778"]),
            ("label", &["Mitglied des Aufsichtsrates", "Mitglied des Stadtrates"]),
            ("organization_id", &["2027", "547"]),
            ("organization", &["Lausitz Energie Bergbau AG", "Stadt Kaufbeuren"]),
            ("category", &["29228", "29229"]),
            ("income", &["1000", "523"]),
            ("income_level", &["NULL", "NULL"]),
            ("income_total", &["NULL", "NULL"]),
            ("interval", &["NULL", "1"]),
            ("city", &["Cottbus", "Kaufbeuren"]),
            ("country", &["Deutschland", "Deutschland"]),
            ("title_addition", &["Einkommen im Jahr 2026", "Einkommen ab 01.10.2026"]),
            (
                "additional_information",
                &[
                    "<p>Brutto; zuzüglich Summe unregelmäßiger Zahlungen 2026</p>",
                    "<p>Brutto</p>",
                ],
            ),
            ("changed", &["20809", "20809"]),
        ],
    );
}

#[test]
fn retries_when_the_server_fails() {
    let source = Source::new(|_, count| match count {
        0 | 1 => respond(503, "busy"),
        _ => respond(200, file("abgeordnetenwatch_periods.json")),
    });
    run("abgeordnetenwatch_periods", [], &source).unwrap();
    let source = Source::new(|_, _| respond(503, "busy"));
    let message = error("abgeordnetenwatch_periods", [], &source);
    assert!(message.contains("HTTP 503") && message.contains("busy"), "{message}");
    assert_eq!(source.requests.borrow().len(), 3);
    let source = Source::new(|_, _| respond(404, "gone"));
    assert!(error("abgeordnetenwatch_periods", [], &source).contains("HTTP 404"));
    assert_eq!(source.requests.borrow().len(), 1);
}

#[test]
fn pages_are_read_until_one_is_not_full() {
    let page = |records: usize| format!(r#"{{"data": [{}]}}"#, vec![r#"{"id": 1}"#; records].join(","));
    let source = Source::new(|request, _| {
        let full = request.url.contains("range_start=0") || request.url.contains("range_start=1000");
        respond(200, page(if full { 1000 } else { 3 }))
    });
    let output = run("abgeordnetenwatch_polls", [], &source).unwrap();
    assert_eq!(column(&output, "id").len(), 2003);
    let first = &source.requests.borrow()[0].url;
    assert!(first.ends_with("/polls?range_end=1000&range_start=0"), "{first}");
}

#[test]
fn arguments_become_filters() {
    let source = Source::new(|_, _| respond(200, r#"{"data": []}"#));
    run("abgeordnetenwatch_mandates", [], &source).unwrap();
    run("abgeordnetenwatch_mandates", [Argument::Integer(161)], &source).unwrap();
    let requests = source.requests.borrow();
    assert!(!requests[0].url.contains("parliament_period"));
    assert!(requests[1].url.contains("parliament_period=161"));
}

#[test]
fn too_many_requests_are_explained() {
    let source = Source::new(|_, _| respond(429, "<html>"));
    let message = error("abgeordnetenwatch_politicians", [], &source);
    assert!(
        message.contains("HTTP 429") && message.contains("Ask for less"),
        "{message}"
    );
    assert_eq!(source.requests.borrow().len(), 1);
    assert!(error("abgeordnetenwatch_sidejobs", [text("May")], &source).contains("not 'May'"));
}
