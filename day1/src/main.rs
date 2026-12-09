use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut reader = BufReader::new(File::open("input.txt")?);
    let mut buf = String::new();
    let mut input_map = HashMap::new();
    loop {
        buf.clear();
        let bytes_read = reader.read_line(&mut buf)?;
        if bytes_read == 0 {
            break;
        }
        let line = buf.trim_end_matches(['\n', '\r']);
        let num: u32 = line.trim().parse()?;
        *input_map.entry(num).or_insert(100) -= 1;
        println!("{line}");
    }
    let mut arr: Vec<(u32, u32)> = input_map.iter().map(|(k, v)| (*k, *v)).collect();

    println!("{arr:?}");

    arr.sort_unstable_by(|a, b| a.1.cmp(&b.1));

    let results = (arr.pop().unwrap(), arr.pop().unwrap(), arr.pop().unwrap());
    let result = results.0.0 * results.1.0 * results.2.0;
    println!("Res: {:?} | {result}", results);
    Ok(())
}
