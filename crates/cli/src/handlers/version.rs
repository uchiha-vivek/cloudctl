//! `cloudctl version`

pub fn run() {
    println!("cloudctl {}", env!("CARGO_PKG_VERSION"));
}
