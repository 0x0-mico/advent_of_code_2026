use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn Error>> {
    let tests: [(&str, Option<u16>); 2] = [("test1.txt", Some(6)), ("test2.txt", None)];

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
                println!("corner: {k}, connections: {v:?}");
                corners.push(*k);
            }
        }

        let mut center_points = HashSet::new();
        for corner in &corners {
            let mut shortest_paths = vec![];
            for corner2 in &corners {
                if corner != corner2 {
                    let path = find_path(&connection_map, *corner, *corner2);
                    shortest_paths.push(path);
                }
            }
            let min = shortest_paths[0].len().min(shortest_paths[1].len());
            for path in &shortest_paths {
                if path.len().eq(&min) {
                    let center_point = path[path.len() / 2];
                    center_points.insert(center_point);
                }
            }
        }

        println!("Centerpoints: {center_points:?}");

        let (mut len, mut center_node) = (None, None);
        for node in connection_map.keys() {
            if center_points.contains(node) {
                continue;
            }
            let mut sum = 0;
            for center_point in &center_points {
                let path = find_path(&connection_map, *node, *center_point);
                sum += path.len();
            }
            if let Some(len) = len
                && sum >= len
            {
                continue;
            }
            len = Some(sum);
            center_node = Some(node);
        }

        println!("sum: {len:?}, center_node: {center_node:?}");
        println!("Our result: {center_node:?}");
    }

    Ok(())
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
                    new_paths.push(new_path);
                    if connection == &to {
                        return path.clone();
                    }
                }
            }
        }
        paths = new_paths;
    }
}
