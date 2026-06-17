use image::imageops::FilterType;
use rayon::prelude::*;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
use walkdir::WalkDir;

const MAX_WIDTH: u32 = 1920;
const MAX_HEIGHT: u32 = 1080;

fn optimize_image(input_path: &Path, output_dir: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let img = image::open(input_path)?;
    
    // Resize image if it exceeds max dimensions, preserving aspect ratio
    let optimized_img = if img.width() > MAX_WIDTH || img.height() > MAX_HEIGHT {
        img.resize(MAX_WIDTH, MAX_HEIGHT, FilterType::Lanczos3)
    } else {
        img
    };

    let file_name = input_path.file_name().ok_or("Invalid file name")?;
    let mut out_path = PathBuf::from(output_dir);
    out_path.push(file_name);
    out_path.set_extension("jpg"); // Standardizing to JPG for compression

    // Save with default standard optimization
    optimized_img.save(&out_path)?;

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <input_directory> <output_directory>", args[0]);
        std::process::exit(1);
    }

    let input_dir = &args[1];
    let output_dir = &args[2];

    if let Err(e) = fs::create_dir_all(output_dir) {
        eprintln!("Failed to create output directory: {}", e);
        std::process::exit(1);
    }

    println!("Starting Multi-Format Image Optimizer...");
    println!("Input Dir : {}", input_dir);
    println!("Output Dir: {}", output_dir);
    let start_time = Instant::now();

    let image_files: Vec<PathBuf> = WalkDir::new(input_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter(|e| {
            let ext = e.path().extension().unwrap_or_default().to_string_lossy().to_lowercase();
            ext == "png" || ext == "jpg" || ext == "jpeg" || ext == "webp"
        })
        .map(|e| e.path().to_path_buf())
        .collect();

    let total_images = image_files.len();
    println!("Found {} supported images. Starting optimization...", total_images);

    let success_count: usize = image_files.par_iter()
        .map(|file| {
            match optimize_image(file, Path::new(output_dir)) {
                Ok(_) => {
                    println!("Optimized: {:?}", file.file_name().unwrap_or_default());
                    1
                }
                Err(e) => {
                    eprintln!("Skipped {:?}: {}", file.file_name().unwrap_or_default(), e);
                    0
                }
            }
        })
        .sum();

    let duration = start_time.elapsed();
    println!("--------------------------------------------------");
    println!("Image Optimization Complete!");
    println!("Time taken       : {:?}", duration);
    println!("Images optimized : {}/{}", success_count, total_images);
    println!("--------------------------------------------------");
}