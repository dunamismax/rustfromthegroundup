use std::path::Path;

fn main() {
    let csv = Path::new("report.txt").with_extension("csv");
    println!("{}", csv.display());
}
