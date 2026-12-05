use std::{
    env, fs,
    io::{self, Read, stdin},
    process,
};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let show_name: bool = !args.is_empty();

    let sources = if args.is_empty() {
        vec!["-".to_string()]
    } else {
        args
    };

    let mut exit_code = 0;

    for source in sources {
        let content = match read_inputs(&source) {
            Ok(content) => content,
            Err(err) => {
                eprintln!("Error reading file {source}: {err}");
                exit_code = 1;
                continue;
            }
        };

        let result: (usize, usize, usize) = process_words(&content);
        print_result(result, &source, show_name);
    }

    process::exit(exit_code)
}

fn process_words(content: &str) -> (usize, usize, usize) {
    let lines = content.matches("\n").count();
    let words = content.split_whitespace().count();
    let chars = content.chars().count();

    (lines, words, chars)
}

fn print_result(result: (usize, usize, usize), file_name: &str, show_name: bool) {
    let (lines, words, chars) = result;
    let width = 8;

    let mut row = format!("{:>width$}{:>width$}{:>width$}", lines, words, chars);
    if show_name {
        row.push(' ');
        row.push_str(file_name);
    }

    println!("{row}");
}
fn read_inputs(source: &str) -> io::Result<String> {
    if source == "-" {
        eprintln!("Enter text, then press Ctrl+D (macOS/Linux) after.");

        let mut content = String::new();

        stdin().read_to_string(&mut content)?;
        Ok(content)
    } else {
        fs::read_to_string(source)
    }
}
