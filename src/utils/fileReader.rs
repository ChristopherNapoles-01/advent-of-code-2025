use std::fs;
use std::io::{self, BufRead, BufReader};


pub fn readToArrayPerLine(filename: &str) -> Vec<String> {
   let file = read(filename);
   let mut contents: Vec<String> = vec![];
   let lines = file.lines();

    for line in lines {
        let line = line.expect("Could not read line");
        println!("{}", line);
        contents.push(line);
    }

    return contents;
}

pub fn readToArrayByDelimiter(filename:&str, delimiter:char) -> Vec<String> {
    let contents = fs::read_to_string(filename).expect("Could not read file");
    let mut splittedContents: Vec<String> = contents.split(delimiter)
                                                    .map(|s| s.trim())
                                                    .filter(|s| !s.is_empty())
                                                    .map(String::from)
                                                    .collect();
    splittedContents
}

fn read(filename:&str) -> BufReader<fs::File> {
    let file = match fs::File::open(filename){
        Ok(file) => file,
        Err(err) => panic!("{}", err),
    };

    let reader = BufReader::new(file);
    return reader;
}