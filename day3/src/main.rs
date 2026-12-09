use std::{
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

fn main() {
    let results = [
        Some(1),
        Some(1),
        Some(1),
        Some(1),
        Some(2),
        Some(2),
        Some(2),
        Some(2),
        Some(5),
        Some(30),
        None,
    ];

    for (index, result) in results.iter().enumerate() {
        let now = Instant::now();
        let reader = get_file_reader(index + 1);
        let y = reader.lines().count();
        let reader = get_file_reader(index + 1);
        let x = reader
            .lines()
            .next()
            .expect("there is a first line")
            .expect("line coulnt be read")
            .chars()
            .count();

        println!("Map size: {x} x {y}");

        let mut field = vec![vec![false; x]; y];
        let reader = get_file_reader(index + 1);
        for (row, line) in reader.lines().enumerate() {
            let line = line.expect("line cannot be read");
            // println!("{line}");
            let chars = line.trim().chars();
            for (column, char) in chars.enumerate() {
                if char == '#' {
                    field[column][row] = true;
                }
            }
        }

        let mut our_result = 0;
        for (row, line) in field.iter().enumerate() {
            for (column, _is_tree) in line.iter().enumerate() {
                if column == y - 1 {
                    break;
                }
                if !field[column][row] {
                    continue;
                }
                // println!("checking [{row},{column}]");
                for c_x in (row + 1)..x {
                    let distance = c_x - row;
                    if column + distance < y && row + distance < x {
                        // otherwise we cant make a square anymore
                        let corner_tr = field[column][c_x];
                        let corner_br = field[column + distance][c_x];
                        let corner_bl = field[column + distance][row];
                        // println!(
                        //     "vs [{c_x}, {}]: tr: {corner_tr}; br: {corner_br}; bl: {corner_bl}",
                        //     column + distance
                        // );
                        if corner_bl && corner_br && corner_tr {
                            our_result += 1;
                        }
                    }
                }
            }
        }

        println!("{}ms", now.elapsed().as_millis());

        if let Some(result) = result {
            assert!(
                result.eq(&our_result),
                "Error on map {index} | got: {our_result}, expected: {result}"
            );
            println!("Map {index} ok. Result: {our_result}");
        } else {
            println!("Map {index}. Result {our_result}");
        }
    }
}

fn get_file_reader(index: usize) -> BufReader<File> {
    BufReader::new(File::open(format!("src/test{}.txt", index)).expect("File cant be read"))
}
