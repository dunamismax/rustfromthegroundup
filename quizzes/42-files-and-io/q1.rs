use std::path::Path;

fn main() {
    let p = Path::new("logs").join("app.log");
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
    println!("name={name} ext={ext}");
}
