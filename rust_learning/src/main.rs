mod variables;
mod functions;
mod ownership;
mod structs;
mod enums;
mod errors;
mod loops;
mod closures;
mod traits;

fn main() {
    variables::run();
    variables::types();
    functions::run();
    ownership::run();
    structs::run();
    enums::run();
    enums::run_option();
    errors::run();
    loops::run();
    closures::run();
    traits::run();
}
