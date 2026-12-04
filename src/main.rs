mod day2;
mod utils;

use day2::challenge;

fn main() {
    // let data : Vec<String> = utils::fileReader::readToArrayPerLine("./src/day2/test.txt");
    // for x in data {
    //     println!("{}", x);
    // }
    challenge::day2_test(utils::fileReader::readToArrayByDelimiter(
        "./src/day2/actual.txt",
        ',',
    ));
}
