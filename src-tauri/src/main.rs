// Prevents an additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--daemon") {
        if let Err(e) = chitta_lib::daemon::run(&args) {
            eprintln!("chitta daemon: {e}");
            std::process::exit(1);
        }
        return;
    }
    chitta_lib::run()
}
