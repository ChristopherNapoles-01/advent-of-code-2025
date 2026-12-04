pub fn day2_test(data: Vec<String>) {
    let mut totals: i64 = 0;
    for d in data {
        let splitted: Vec<i64> = d
            .split("-")
            .filter_map(|s| s.trim().parse::<i64>().ok())
            .collect();

        let start: i64 = splitted[0];
        let end: i64 = splitted[1];

        println!("Start {} End {}", start, end);

        let mut numsInRange: Vec<i64> = vec![];
        let mut numsInRangeLength: Vec<usize> = vec![];

        for i in start..=end {
            numsInRange.push(i);
        }

        for i in numsInRange {
            let numString: String = i.to_string();
            let length: usize = numString.len();
            numsInRangeLength.push(i.to_string().len());
            if length % 2 == 0 {
                let half: usize = length / 2;
                let firstHalf = &numString[..half];
                let secondHalf = &numString[half..];

                if firstHalf.eq(secondHalf) {
                    totals += i;
                }
            }
        }

        // println!("{:?}", numsInRange);
        // println!("{:?}", numsInRangeLength);
    }
    println!("Total {}", totals);
}
