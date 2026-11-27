use std::{env::args, fs::read_to_string, process};

fn main() {
    let args: Vec<String> = args().skip(1).collect();

    if args.is_empty() {
        println!("Usage: cargo run <file-name>");
        process::exit(1);
    }

    let file_name = &args[0];

    let contents = match read_to_string(file_name) {
        Ok(content) => content,
        Err(err) => {
            println!("Error reading file: {}", err);
            process::exit(1);
        }
    };

    let words = count_words(&contents);

    println!("Words: {}", words);
}

fn count_words(content: &String) -> usize {
    content.split_whitespace().count()
}
