mod utils;

fn main() {
    println!("Hello, world!");
    let data : Vec<String> = utils::fileReader::readToArrayByDelimiter("./src/day2/test.txt", ',');

    for x in data {
        println!("{}", x);
    }
}
