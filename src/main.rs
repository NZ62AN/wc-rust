use std::{
    env,
    fs::{self, read_to_string},
    io::{self, Read, stdin},
    process,
};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let sources = if args.is_empty() {
        vec!["-".to_string()]
    } else {
        args
    };

    for source in sources {
        let contents = match read_inputs(&source) {
            Ok(content) => content,
            Err(err) => {
                eprintln!("Error reading file {source}: {err}");
                process::exit(1)
            }
        };

        println!("{contents}");
    }
}

fn read_inputs(source: &str) -> io::Result<String> {
    if source == "-" {
        println!("Enter text, then press Ctrl+D (macOS/Linux) after.`");

        let mut content = String::new();

        stdin()
            .read_to_string(&mut content)
            .expect("Error reading stdin.");
        Ok(content)
    } else {
        fs::read_to_string(source)
    }
}
