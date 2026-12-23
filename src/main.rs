use std::process::ExitCode;
use tape_area::{parse_area, Area};

const HELP: &str = "\
Work out square footage from tape-measure lengths.

Usage: tape-area AREA...

Each AREA is one rectangle, such as \"14' 6\\\" x 11' 3\\\"\" or \"4 x 5 m\".
With more than one, the total is printed last.
";

/// Two decimals, with exact halves rounded up (163.125 shows as 163.13).
fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

fn show(label: &str, area: Area) {
    println!(
        "{label} = {:.2} sq ft ({:.2} sq yd, {:.2} m²)",
        round2(area.square_feet()),
        round2(area.square_yards()),
        round2(area.square_meters())
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            eprint!("{HELP}");
            return ExitCode::from(2);
        }
        Some("-h" | "--help") => {
            print!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version") => {
            println!("tape-area {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let mut areas = Vec::new();
    for arg in &args {
        match parse_area(arg) {
            Ok(area) => areas.push(area),
            Err(e) => {
                eprintln!("tape-area: {arg}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    for (arg, area) in args.iter().zip(&areas) {
        show(arg, *area);
    }
    if areas.len() > 1 {
        show("Total", areas.into_iter().sum());
    }
    ExitCode::SUCCESS
}
