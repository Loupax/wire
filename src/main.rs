//! `wire`: the proxy binary. Everything lives in the library (src/lib.rs); see NOTES.md.

fn main() -> std::process::ExitCode {
    wire::proxy_main()
}
