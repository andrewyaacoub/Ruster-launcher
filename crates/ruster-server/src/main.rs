//! Thin executable for the shared server CLI and supervisor library.
fn main() -> std::process::ExitCode {
    ruster_platform::prepare_main_stack();
    ruster_server::main()
}
