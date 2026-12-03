use std::fs;
use std::io::{self, BufRead, BufReader};

fn readToArrayPerLine(filename: &str) -> Vec<String> {
   let lines = read(filename);
    let mut contents: Vec<String> = vec![];

    for line in lines {
        println!("{}", line);
        contents.push(line);
    }
}

pub fn readToArrayByDelimiter(filename:&str, delimiter:char) -> Vec<String> {
    let contents = fs::read_to_string(filename);
    let mut splittedContents: Vec<String> = contents.split(delimiter);
    Ok(splittedContents);
}

fn read(filename:&str) -> Vec<String> {
    file = match fs::File::open(filename){
        Ok(file) => file,
        Err(err) => panic!("{}", err),
    }
    let mut file = fs::File::open(filename);
    let reader = BufRead::new(file);
    let lines = reader.lines();
    
}