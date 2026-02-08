use std::{env, error::Error, fs, process};

use txt_analyzer::TopWords;

struct Config{
    file_path: String,
    top_words: TopWords,
}

impl Config{
    fn build(mut args: impl Iterator<Item = String>) -> Result<Self, &'static str>{
        args.next();
        let  file_path = args.next().ok_or_else(|| "Didn't get a file path")?;
        println!("query: {file_path}");

        let top_words = match args.next(){
            Some(val) => {
                let n = val.parse::<usize>()
                    .map_err(|_| "top_words must be a number")?;
                TopWords::Val(n)
            }
            None => TopWords::Nil,
        };
        
        Ok(Self{ file_path, top_words })
    }
}

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err|{
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });
    if let Err(e) = run(config){
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>>{

    let contents = fs::read_to_string(config.file_path)?; 

    let txt_stats = txt_analyzer::analyse(&contents, config.top_words);

    println!("Text stats: \n{txt_stats:?}");

    Ok(())
}
