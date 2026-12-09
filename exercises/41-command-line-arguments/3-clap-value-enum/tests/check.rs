use clap::Parser;
use x41_3_clap_value_enum::{OutputFormat, ReportArgs, describe_report};

#[test]
fn defaults_to_text_and_all() {
    let args = ReportArgs::try_parse_from(["report"]).expect("valid defaults");
    assert_eq!(args.format, OutputFormat::Text);
    assert_eq!(args.limit, None);
    assert_eq!(describe_report(&args), "format=text, limit=all");
}

#[test]
fn parses_csv_and_json_with_limit() {
    let csv = ReportArgs::try_parse_from(["report", "--format", "csv", "--limit", "50"])
        .expect("valid csv flags");
    assert_eq!(describe_report(&csv), "format=csv, limit=50");

    let json = ReportArgs::try_parse_from(["report", "-f", "json"]).expect("valid json flag");
    assert_eq!(describe_report(&json), "format=json, limit=all");
}

#[test]
fn rejects_unknown_format() {
    assert!(
        ReportArgs::try_parse_from(["report", "--format", "xml"]).is_err(),
        "unknown format 'xml' must be rejected by ValueEnum"
    );
}
