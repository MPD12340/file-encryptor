use std::io::{Read, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 5 {
        eprintln!(
            "Usage: {} <encrypt|decrypt> <input_file> <output_file> <key>",
            args[0]
        );
        std::process::exit(1);
    }

    let mode: &String = &args[1];
    let input_file: &String = &args[2];
    let output_file: &String = &args[3];
    let key: &String = &args[4];

    if let Err(e) = encrypt_decrypt_file(mode, input_file, output_file, key) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}


fn encrypt_decrypt_file(
    mode: &str,
    input_file: &str,
    output_file: &str,
    key: &str,
) -> Result<(), Box<dyn std::error::Error>> {

    let mut input_file: std::fs::File = std::fs::File::open(input_file)?;
    let mut output_file: std::fs::File = std::fs::File::create(output_file)?;

    let mut buffer: Vec<u8> = Vec::new();
    input_file.read_to_end(&mut buffer)?;


    let key_bytes: &[u8] = key.as_bytes();
    let mut result_bytes: Vec<u8> = Vec::new();

    for (i, byte) in buffer.iter().enumerate() {
        let key_byte: u8 = key_bytes[i % key_bytes.len()];
        result_bytes.push(byte ^ key_byte);
    }

    output_file.write_all(&result_bytes)?;

    println!("File {}d successfully!", mode);

    Ok(())
}
