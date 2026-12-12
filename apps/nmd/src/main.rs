//! Process entry. Routing and command bodies live in the library.

fn main() {
    std::process::exit(nmd::execute_from_env());
}
