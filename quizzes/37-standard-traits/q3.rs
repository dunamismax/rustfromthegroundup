#[derive(Default)]
struct Options {
    retries: u32,
    timeout: u32,
}

fn main() {
    let opts = Options {
        retries: 3,
        ..Options::default()
    };
    println!("retries={} timeout={}", opts.retries, opts.timeout);
}
