mod keccak;
mod selector;

use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        print_help();
        process::exit(2);
    }

    if args[0] == "--help" || args[0] == "-h" {
        print_help();
        return;
    }

    for raw in args {
        let signature = raw.trim();
        if !looks_like_signature(signature) {
            eprintln!("invalid signature: {raw}");
            process::exit(2);
        }
        println!("{}  {}", selector::selector_hex(signature), signature);
    }
}

fn looks_like_signature(signature: &str) -> bool {
    signature.contains('(') && signature.ends_with(')')
}

fn print_help() {
    println!("Usage: selector <signature> [signature ...]");
    println!();
    println!("Examples:");
    println!("  selector \"transfer(address,uint256)\"");
    println!("  selector \"balanceOf(address)\" \"approve(address,uint256)\"");
    println!();
    println!("Whitespace is removed before the signature is hashed.");
}
