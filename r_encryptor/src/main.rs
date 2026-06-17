use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use rand::Rng;
use rayon::prelude::*;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use walkdir::WalkDir;

fn encrypt_file(file_path: &PathBuf, key: &Key<Aes256Gcm>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let file_data = fs::read(file_path)?;
    
    let cipher = Aes256Gcm::new(key);
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let encrypted_data = cipher.encrypt(nonce, file_data.as_ref())
        .map_err(|e| format!("Encryption failure: {:?}", e))?;

    let mut final_data = nonce_bytes.to_vec();
    final_data.extend_from_slice(&encrypted_data);

    let mut new_path = file_path.clone();
    new_path.set_extension("enc");
    fs::write(&new_path, final_data)?;

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <directory_to_encrypt>", args[0]);
        std::process::exit(1);
    }

    let target_dir = &args[1];
    println!("Starting R-Encryptor for directory: {}", target_dir);
    let start_time = Instant::now();

    // Generate a random 32-byte key for AES-256
    let mut key_bytes = [0u8; 32];
    rand::thread_rng().fill(&mut key_bytes);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);

    println!("IMPORTANT: Save this encryption key to decrypt later!");
    println!("KEY (hex): {}", hex::encode(key_bytes));

    let files: Vec<PathBuf> = WalkDir::new(target_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file() && e.path().extension().unwrap_or_default() != "enc")
        .map(|e| e.path().to_path_buf())
        .collect();

    let total_files = files.len();
    println!("Found {} files. Starting parallel encryption...", total_files);

    let success_count: usize = files.par_iter()
        .map(|file| {
            match encrypt_file(file, &key) {
                Ok(_) => {
                    println!("Encrypted: {:?}", file.display());
                    1
                }
                Err(e) => {
                    eprintln!("Failed to encrypt {:?}: {}", file.display(), e);
                    0
                }
            }
        })
        .sum();

    let duration = start_time.elapsed();
    println!("--------------------------------------------------");
    println!("R-Encryptor Backup & Encryption Complete!");
    println!("Time taken      : {:?}", duration);
    println!("Files processed : {}/{}", success_count, total_files);
    println!("--------------------------------------------------");
}