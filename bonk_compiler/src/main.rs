use bonk_compiler::{lexer, parser, codegen};
use std::fs;
use std::process::Command;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        eprintln!("Usage: bonk_compiler <input.bonk>");
        std::process::exit(1);
    }
    
    let input_file = &args[1];
    
    // Create bin directory if it doesn't exist
    fs::create_dir_all("bin").expect("Failed to create bin directory");
    
    // Determine output name from input file
    let output_name = if let Some(stripped) = input_file.strip_suffix(".bonk") {
        stripped.split('/').last().unwrap_or("output")
    } else {
        "output"
    };
    
    let asm_file = format!("bin/{}.s", output_name);
    let obj_file = format!("bin/{}.o", output_name);
    let output_path = format!("bin/{}", output_name);
    
    // Read the bonk source file
    let source = fs::read_to_string(input_file)
        .expect("Failed to read input file");
    
    // Lex
    println!("Lexing...");
    let tokens = lexer::lex(&source);
    
    // Parse
    println!("Parsing...");
    let program = parser::parse(tokens);
    
    // Generate assembly
    println!("Generating assembly...");
    let asm = codegen::generate_with_data(&program);
    
    // Write assembly to file
    fs::write(&asm_file, asm)
        .expect("Failed to write assembly file");
    println!("Assembly written to {}", asm_file);
    
    // Assemble
    println!("Assembling...");
    let status = Command::new("as")
        .args(&["-o", &obj_file, &asm_file])
        .status()
        .expect("Failed to run assembler");
    
    if !status.success() {
        eprintln!("Assembly failed");
        std::process::exit(1);
    }
    
    // Link
    println!("Linking...");
    let sdk_path = Command::new("xcrun")
        .args(&["-sdk", "macosx", "--show-sdk-path"])
        .output()
        .expect("Failed to get SDK path");
    
    let sdk = String::from_utf8_lossy(&sdk_path.stdout).trim().to_string();
    
    let status = Command::new("ld")
        .args(&[
            "-o", &output_path,
            &obj_file,
            "-lSystem",
            "-syslibroot", &sdk,
            "-e", "_main",
        ])
        .status()
        .expect("Failed to run linker");
    
    if !status.success() {
        eprintln!("Linking failed");
        std::process::exit(1);
    }
    
    // Clean up intermediate files
    // let _ = fs::remove_file(&asm_file);
    // let _ = fs::remove_file(&obj_file);
    
    println!("Success! Binary written to ./{}", output_path);
    println!("Run it with: ./{}", output_path);
}
