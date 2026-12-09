use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
    time::Instant,
};

type Rect = ((i16, i16), (i16, i16), (i16, i16), (i16, i16));

fn main() {
    let results = [
        Some(1),
        Some(1),
        Some(1),
        Some(1),
        Some(6),
        Some(6),
        Some(5),
        Some(196),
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
            println!("{line}");
            let chars = line.trim().chars();
            for (column, char) in chars.enumerate() {
                if char == '#' {
                    field[column][row] = true;
                }
            }
        }

        let mut candidates = HashSet::new();
        for (row, line) in field.iter().enumerate() {
            for (column, _is_tree) in line.iter().enumerate() {
                if column == y - 1 {
                    break;
                }
                if !field[column][row] {
                    continue;
                }

                let rotations =
                    get_all_rotations((column as i16, row as i16), (x as i16, y as i16));
                for r in rotations {
                    candidates.insert(r);
                }
            }
        }

        // println!("--------------");
        // for c in &candidates {
        //     draw(*c, (x as i16, y as i16));
        // }

        candidates.retain(|(a, b, c, d)| {
            field[a.0 as usize][a.1 as usize]
                && field[b.0 as usize][b.1 as usize]
                && field[c.0 as usize][c.1 as usize]
                && field[d.0 as usize][d.1 as usize]
        });

        let our_result = candidates.len();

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

fn get_all_rotations(anchor: (i16, i16), field_dimensions: (i16, i16)) -> Vec<Rect> {
    let mut res = Vec::new();

    for dimension in 1..field_dimensions.0 {
        let mut rect = rect(dimension, anchor);

        // println!("------orignal-------");
        // draw(rect, field_dimensions);

        if rect_fits(rect, field_dimensions) {
            res.push(rect);
        }
        for _rot in 1..dimension {
            rect = pivot(rect);
            if rect_fits(rect, field_dimensions) {
                // println!("------rotation {_rot}-------");
                // draw(rect, field_dimensions);

                res.push(rect);
            }
        }
    }
    res
}

fn pivot((a, b, c, d): Rect) -> Rect {
    (
        (a.0, a.1),
        (b.0 - 1, b.1 + 1),
        (c.0 - 2, c.1),
        (d.0 - 1, d.1 - 1),
    )
}

fn rect(dim: i16, anchor: (i16, i16)) -> Rect {
    (
        anchor,
        (anchor.0 + dim, anchor.1),
        (anchor.0 + dim, anchor.1 + dim),
        (anchor.0, anchor.1 + dim),
    )
}

fn rect_fits(rect: Rect, field_dimensions: (i16, i16)) -> bool {
    rect.0.0 >= 0
        && rect.0.0 < field_dimensions.0
        && rect.0.1 >= 0
        && rect.0.1 < field_dimensions.1
        && rect.1.0 >= 0
        && rect.1.0 < field_dimensions.0
        && rect.1.1 >= 0
        && rect.1.1 < field_dimensions.1
        && rect.2.0 >= 0
        && rect.2.0 < field_dimensions.0
        && rect.2.1 >= 0
        && rect.2.1 < field_dimensions.1
        && rect.3.0 >= 0
        && rect.3.0 < field_dimensions.0
        && rect.3.1 >= 0
        && rect.3.1 < field_dimensions.1
}

fn draw(rect: Rect, (dimx, dimy): (i16, i16)) {
    for y in 0..2 * dimy {
        let mut line = "".to_string();
        for x in 0..2 * dimx {
            if rect.0.eq(&(x, y)) || rect.1.eq(&(x, y)) || rect.2.eq(&(x, y)) || rect.3.eq(&(x, y))
            {
                line += "#";
            } else {
                line += ".";
            }
        }
        println!("{line}");
    }
    println!("--------------");
}
