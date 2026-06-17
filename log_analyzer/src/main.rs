use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::time::Instant;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <path_to_log_file>", args[0]);
        std::process::exit(1);
    }

    let file_path = &args[1];
    println!("Starting log analysis for file: {}", file_path);
    let start_time = Instant::now();

    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut error_count = 0;
    let mut warn_count = 0;
    let mut fatal_count = 0;
    let mut total_lines = 0;

    for line_result in reader.lines() {
        let line = match line_result {
            Ok(l) => l,
            Err(_) => continue, // Skip unreadable lines
        };
        
        total_lines += 1;
        let upper_line = line.to_uppercase();

        if upper_line.contains("ERROR") {
            error_count += 1;
        }
        if upper_line.contains("WARN") {
            warn_count += 1;
        }
        if upper_line.contains("FATAL") {
            fatal_count += 1;
        }
    }

    let duration = start_time.elapsed();

    println!("--------------------------------------------------");
    println!("Log Analysis Complete!");
    println!("Time taken    : {:?}", duration);
    println!("Total lines   : {}", total_lines);
    println!("Errors found  : {}", error_count);
    println!("Warnings found: {}", warn_count);
    println!("Fatals found  : {}", fatal_count);
    println!("--------------------------------------------------");

    Ok(())
}