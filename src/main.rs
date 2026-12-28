fn main() {
    if let Err(error) = ultrawing::jugar(None) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
