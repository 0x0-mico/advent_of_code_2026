use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn Error>> {
    let tests: [(&str, Option<u16>); 1] = [
        // ("test1.txt", Some(6)),
        ("test2.txt", None),
    ];

    for (input_file, _result) in tests {
        let mut connection_map: HashMap<u16, HashSet<u16>> = HashMap::new();
        let mut reader = BufReader::new(File::open(input_file)?);
        let mut buf = String::new();

        loop {
            buf.clear();
            let bytes_read = reader.read_line(&mut buf)?;
            if bytes_read == 0 {
                break;
            }
            let line = buf.trim_end_matches(['\n', '\r']).trim();
            let split: Vec<&str> = line.split("-").collect();
            let node: u16 = split[0].parse().unwrap();
            let connections: HashSet<u16> =
                split[1].split(",").map(|e| e.parse().unwrap()).collect();
            if let Some(connection) = connection_map.get_mut(&node) {
                for c in &connections {
                    connection.insert(*c);
                }
            } else {
                connection_map.insert(node, connections.clone());
            }
            for c in &connections {
                if let Some(connection) = connection_map.get_mut(c) {
                    connection.insert(node);
                } else {
                    let mut new_set = HashSet::new();
                    new_set.insert(node);
                    connection_map.insert(*c, new_set);
                }
            }
        }

        let mut corners = vec![];
        for (k, v) in &connection_map {
            if v.len() == 2 {
                corners.push(*k);
            }
        }

        let grid_len: u16 = u16::isqrt(connection_map.len() as u16);
        let map = make_map(&connection_map, corners);

        let mut map2 = map.clone();
        for j in 0..2 {
            if j > 0 {
                map2 = flip_vec(map.clone());
            }
            for i in 0..4 {
                if i > 0 {
                    map2 = pivot_vec(map2);
                }

                // print coords
                let mut id1 = (0, 0);
                let mut id2 = (0, 0);
                let mut id3 = (0, 0);
                let mut id2026 = (0, 0);
                for y in 0..grid_len {
                    for x in 0..grid_len {
                        if map2[y as usize][x as usize] == 1 {
                            id1 = (x, y);
                        }
                        if map2[y as usize][x as usize] == 2 {
                            id2 = (x, y);
                        }
                        if map2[y as usize][x as usize] == 3 {
                            id3 = (x, y);
                        }
                        if map2[y as usize][x as usize] == 2026 {
                            id2026 = (x, y);
                        }
                    }
                }

                if id2.1 as i16 - id1.1 as i16 == 29
                    && id2.1 as i16 - id3.1 as i16 == 24
                    && id3.1 as i16 - id1.1 as i16 == 5
                    && id1.0 as i16 - id2.0 as i16 == 18
                    && id3.0 as i16 - id2.0 as i16 == 27
                    && id3.0 as i16 - id1.0 as i16 == 9
                {
                    println!("ID1: {id1:?}, ID2: {id2:?}, ID3: {id3:?}, ID2026: {id2026:?}");

                    // draw
                    for y in 0..grid_len {
                        let mut line = "".to_string();
                        for x in 0..grid_len {
                            let num = map2[y as usize][x as usize];
                            let connections = connection_map.get(&num).unwrap();
                            let mut actual_connections = vec![];
                            let mut has_error = 0;
                            if x > 0 {
                                actual_connections.push(map2[y as usize][x as usize - 1]);
                            }
                            if x < 40 {
                                actual_connections.push(map2[y as usize][x as usize + 1]);
                            }
                            if y > 0 {
                                actual_connections.push(map2[y as usize - 1][x as usize]);
                            }
                            if y < 40 {
                                actual_connections.push(map2[y as usize + 1][x as usize]);
                            }
                            for connection in connections {
                                if !actual_connections.contains(connection) {
                                    has_error += 1;
                                }
                            }

                            if num == 2026 || num < 4 || num == 1461 {
                                line += &format!(" \x1b[93m{:0>4}\x1b[0m |", num.to_string());
                            } else if has_error > 0 {
                                line += &format!(
                                    " \x1b[9{}m{:0>4}\x1b[0m |",
                                    has_error + 3,
                                    num.to_string()
                                )
                            } else {
                                line += &format!(" {:0>4} |", num.to_string());
                            }
                        }
                        println!("{line}");
                    }

                    break;
                }
            }
        }
    }

    Ok(())
}

fn flip_vec(input: Vec<Vec<u16>>) -> Vec<Vec<u16>> {
    let mut new_vec = vec![vec![0; input.len()]; input.len()];
    let len = input.len();
    for y in 0..len {
        for x in 0..len {
            new_vec[y][x] = input[y][len - 1 - x];
        }
    }
    new_vec
}

fn pivot_vec(input: Vec<Vec<u16>>) -> Vec<Vec<u16>> {
    let mut new_vec = vec![vec![0; input.len()]; input.len()];
    let len = input.len();
    for y in 0..len {
        for x in 0..len {
            new_vec[y][x] = input[len - 1 - x][y];
        }
    }
    new_vec
}

fn find_path(map: &HashMap<u16, HashSet<u16>>, from: u16, to: u16) -> Vec<u16> {
    let mut visited = HashSet::new();
    let mut paths: Vec<Vec<u16>> = vec![];
    visited.insert(from);
    paths.push(vec![from]);

    loop {
        let mut new_paths = vec![];
        for path in paths {
            let last_node = path.last().unwrap();
            let connections = map.get(last_node).unwrap();
            for connection in connections {
                if !visited.contains(connection) {
                    let mut new_path = path.clone();
                    new_path.push(*connection);
                    visited.insert(*connection);
                    if connection == &to {
                        return new_path;
                    }
                    new_paths.push(new_path);
                }
            }
        }
        paths = new_paths;
    }
}

fn make_map(connections: &HashMap<u16, HashSet<u16>>, corners: Vec<u16>) -> Vec<Vec<u16>> {
    let mut map = vec![vec![1; 41]; 41];
    let (a, b, c, d) = (corners[0], corners[1], corners[2], corners[3]);

    let path_ab = find_path(connections, a, b);
    let path_ac = find_path(connections, a, c);

    let path_bc = find_path(connections, b, c);
    let path_bd = find_path(connections, b, d);

    let path_cd = find_path(connections, c, d);
    let path_da = find_path(connections, d, a);

    let mut paths = vec![];
    for p in [path_ab, path_bc, path_cd, path_ac, path_bd, path_da] {
        if p.len().eq(&41) {
            paths.push(p.clone());
        }
    }

    let path_a = paths.pop().unwrap();
    let mut path_b = vec![];
    let mut path_b_i = 0;
    for (i, path) in paths.iter().enumerate() {
        if path[0].eq(&path_a[40]) {
            path_b = path.clone();
            path_b_i = i;
        } else if path[40].eq(&path_a[40]) {
            path_b = path.iter().rev().copied().collect();
            path_b_i = i;
        }
    }
    paths.remove(path_b_i);
    let mut path_c = vec![];
    let mut path_c_i = 0;
    for (i, path) in paths.iter().enumerate() {
        if path[0].eq(&path_b[40]) {
            path_c = path.clone();
            path_c_i = i;
        } else if path[40].eq(&path_b[40]) {
            path_c = path.iter().rev().copied().collect();
            path_c_i = i;
        }
    }
    paths.remove(path_c_i);
    let mut path_d = vec![];
    if paths[0][0].eq(&path_c[40]) {
        path_d = paths[0].clone();
    } else if paths[0][40].eq(&path_c[40]) {
        path_d = paths[0].iter().rev().copied().collect();
    }

    map[0] = path_a;
    map[40] = path_c.iter().rev().copied().collect();

    for y in 0..41 {
        map[y][40] = path_b[y];
    }
    for y in 0..41 {
        map[y][0] = path_d[40 - y];
    }
    for y in 1..40 {
        let a = map[y][0];
        let b = map[y][40];
        let path = find_path(connections, a, b);
        map[y] = path;
    }
    map
}
