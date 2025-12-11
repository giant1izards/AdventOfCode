use std::{self, fmt, env};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::str::{FromStr, Lines};

#[derive(Debug, Clone)]
struct Valve {
    flow_rate: u32,
    neighbors: Vec<usize>,
    name: String,
}

impl fmt::Display for Valve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "valve: {}, flow rate: {}, neighbors: {:?}", self.name(), self.flow_rate(), self.neighbors())
    }
}

impl Valve {
    fn new(name: String, flow_rate: u32) -> Valve {
        Valve {
            name,
            flow_rate,
            neighbors: Vec::new()
        }
    }

    fn flow_rate(&self) -> u32 {
        self.flow_rate
    }

    fn name(&self) -> &str {
        self.name.as_str()
    }

    fn add_neighbors(&mut self, neighbors: &Vec<usize>) {
        for neighbor in neighbors {
            self.neighbors.push(*neighbor);
        }
    }

    fn neighbors(&self) -> &Vec<usize> {
        &self.neighbors
    }
}

fn get_data() -> String {
    let input = match fs::read_to_string("input") {
        Ok(data) => data,
        Err(error) => panic!("Error opening input file: {:?}", error),
    };

    input
}

fn get_valves(data: &str) -> Vec<Valve> {
    data.lines()
        .map(|line| {
            let stripped_line = line.strip_prefix("Valve ");

            if let None = stripped_line {
                panic!("Found line not starting with 'Valve '");
            }

            let line_parts: Vec<&str> = stripped_line.unwrap().split_whitespace().collect();

            let valve_name = String::from(line_parts[0]);
            let flow_rate = line_parts
                .iter()
                .filter(|part| part.starts_with("rate="))
                .map(|part| {
                    let stripped_part = part
                        .strip_prefix("rate=")
                        .unwrap()
                        .strip_suffix(";")
                        .unwrap();

                    u32::from_str(stripped_part).unwrap()
                })
                .collect::<Vec<u32>>()[0];

            Valve::new(valve_name, flow_rate)
        })
        .collect()
}

fn get_valve_neighbors(line: &str) -> Vec<&str> {
    line.split_terminator(if line.contains("valves") {
        " valves "
    } else {
        "valve"
    })
    .skip(1)
    .map(|part| part.split(", "))
    .flatten()
    .map(|i| i.trim())
    .collect()
}

fn setup_valve_neighbors(lines: Lines, valves: &mut Vec<Valve>) {
    for line in lines {
        let neighbors = get_valve_neighbors(line);
        let neighbor_indices: Vec<usize> = neighbors
            .iter()
            .map(|n| valves.iter().position(|v| &v.name() == n).unwrap())
            .collect();
        let current_valve_position = valves
            .iter()
            .position(|v| {
                v.name()
                    == line
                        .strip_prefix("Valve ")
                        .unwrap()
                        .split_whitespace()
                        .take(1)
                        .collect::<Vec<&str>>()[0]
            })
            .unwrap();

        let current_valve = valves.get_mut(current_valve_position).unwrap();
        current_valve.add_neighbors(&neighbor_indices);
    }
}

fn find_distance(start: usize, target: usize, valves: &Vec<Valve>) -> (u32, String) {
    let mut distances: HashMap<usize, u32> = valves.iter().enumerate()
        .map(|(i, _v)| if i == start { (i, 0) } else { (i, u32::MAX) })
        .collect::<HashMap<_, _>>();

    let mut parents: Vec<usize> = vec![start; valves.len()];
    let mut unvisited_nodes: Vec<usize> = valves.iter().enumerate().map(|(i, _v)| i).collect();

    let min_distance = loop {
        if unvisited_nodes.iter().map(|n| distances[n]).min().unwrap_or(u32::MAX) == u32::MAX {
            break u32::MAX;
        }

        let mut closest_node = unvisited_nodes[0];

        for unvisited_node in unvisited_nodes.iter() {
            if distances[unvisited_node] < distances[&closest_node] {
                closest_node = *unvisited_node;
            }
        }

        if closest_node == target {
            break distances[&target];
        }

        let v = unvisited_nodes.swap_remove(unvisited_nodes.iter().position(|n| *n == closest_node).unwrap());

        for n in valves[v].neighbors().iter().filter(|n| unvisited_nodes.contains(n)) {
            let new_distance = distances[&v] + 1;

            if new_distance < distances[n] {
                // println!("New parent of {} is {}", n, v);
                parents[*n] = v;
                distances.insert(*n, new_distance);
            }
        }
    };

    let mut current_valve = target;
    let mut path: Vec<usize> = vec![current_valve];

    while current_valve != start {
        current_valve = parents[current_valve];
        path.push(current_valve);
        // println!("{}, {}", start, current_valve);
    }

    (min_distance, path.iter().rev().map(|v| valves[*v].name.as_str()).collect::<Vec<&str>>().join(" -> "))

}

struct SearchNode {
    valves_with_no_flow_rate: Vec<usize>,
    volume_released: u32,
    current_flow_rate: u32,
    current_valve: usize,
    time_remaining: u32,
    opened_valves: VecDeque<usize>
}

impl SearchNode {
    fn new(
        valves_with_no_flow_rate: Vec<usize>,
        volume_released: u32,
        current_flow_rate: u32,
        current_valve: usize,
        time_remaining: u32,
        opened_valves: VecDeque<usize>
    ) -> Self {
        SearchNode {
            valves_with_no_flow_rate,
            volume_released,
            current_flow_rate,
            current_valve,
            time_remaining,
            opened_valves
        }
    }
}

fn part_one() {
    let input = get_data();
    let mut valves: Vec<Valve> = get_valves(input.as_str());
    let initial_valves_with_no_flow_rate: Vec<usize> = valves.iter().enumerate().filter(|(_i, v)| v.flow_rate < 1).map(|(index, _v)| index).collect();
    let mut nodes_to_search: VecDeque<SearchNode> = vec![].into();
    let mut maximum_released_volume: u32 = 0;

    setup_valve_neighbors(input.lines(), &mut valves);

    // let trips: Vec<(usize, usize)> = vec![(0, 49), (49, 57), (57, 40), (40, 2), (2, 31), (31, 1), (1, 8), (8, 59)];
    // println!("{}",trips.iter().map(|t| find_distance(t.0, t.1, &valves)).map(|(distance, path)| format!("{}; {}", distance, path)).collect::<Vec<String>>().join("\n"));
    // return;

    nodes_to_search.push_back(SearchNode::new(
        initial_valves_with_no_flow_rate.clone(),
        0,
        0,
        16,
        30,
        VecDeque::from(vec![])
    ));

    loop {
        let current_node = nodes_to_search.pop_front();

        if current_node.is_none() {
            break;
        }

        let current_node = current_node.unwrap();

        // if current_node.time_remaining < 20 && current_node.volume_released < 250 {
        //     continue;
        // }

        if current_node.volume_released > maximum_released_volume {
            maximum_released_volume = current_node.volume_released;
        }

        let targets: Vec<usize> = valves.iter().enumerate().filter(|(index, _v)| !current_node.valves_with_no_flow_rate.contains(index) && *index != current_node.current_valve).map(|(index, _v)| index).collect();

        if targets.is_empty() {
            let total = current_node.volume_released + (current_node.time_remaining * current_node.current_flow_rate);

            if total > maximum_released_volume {
                let bla: Vec<String> = current_node.opened_valves.iter().map(|index| String::from(&valves.get(*index).unwrap().name)).collect();
                println!("{} = {}", bla.join(" -> "), total);
                maximum_released_volume = total;
            }

            continue;
        }

        for target in targets {
            let (distance, _path) = find_distance(current_node.current_valve, target, &valves);
            let mut new_opened_valves = current_node.opened_valves.clone();
            new_opened_valves.append(&mut VecDeque::from(vec![target]));

            if (distance + 1) < current_node.time_remaining {
                nodes_to_search.push_back(SearchNode::new(
                    [current_node.valves_with_no_flow_rate.clone(), vec![current_node.current_valve]].concat(),
                    current_node.volume_released + (distance * current_node.current_flow_rate) + current_node.current_flow_rate,
                    current_node.current_flow_rate + valves.get(target).unwrap().flow_rate,
                    target,
                    current_node.time_remaining - distance - 1,
                    new_opened_valves
                ))
            } else {
                let total = current_node.volume_released + (current_node.time_remaining * current_node.current_flow_rate);

                if total > maximum_released_volume {
                    let bla: Vec<String> = current_node.opened_valves.iter().map(|index| String::from(&valves.get(*index).unwrap().name)).collect();
                    println!("{} = {}", bla.join(" -> "), total);
                    maximum_released_volume = total;
                }
            }
        }
    }

    println!("pressure released: {}", maximum_released_volume);
}

fn part_two() {
    // let input = get_data();
    // let mut valves: Vec<Valve> = get_valves(input.as_str());
    // let initial_valves_with_no_flow_rate: Vec<usize> = valves.iter().enumerate().filter(|(_i, v)| v.flow_rate < 1).map(|(index, _v)| index).collect();
    // let mut nodes_to_search: VecDeque<SearchNode> = vec![].into();
    // let mut paths: HashMap<String, u32> = HashMap::new();

    // setup_valve_neighbors(input.lines(), &mut valves);

    // nodes_to_search.push_back(SearchNode::new(
    //     initial_valves_with_no_flow_rate.clone(),
    //     0,
    //     0,
    //     16,
    //     26,
    //     VecDeque::from(vec![])
    // ));

    // loop {
    //     let current_node = nodes_to_search.pop_front();

    //     if current_node.is_none() {
    //         break;
    //     }

    //     let current_node = current_node.unwrap();

    //     // if current_node.time_remaining < 20 && current_node.volume_released < 250 {
    //     //     continue;
    //     // }

    //     let targets: Vec<usize> = valves.iter().enumerate().filter(|(index, _v)| !current_node.valves_with_no_flow_rate.contains(index) && *index != current_node.current_valve).map(|(index, _v)| index).collect();

    //     if targets.is_empty() {
    //         let total = current_node.volume_released + (current_node.time_remaining * current_node.current_flow_rate);

    //         let mut indices = Vec::from(current_node.opened_valves.clone());
    //         let key = indices.iter().map(|v| format!("{}", v)).collect::<Vec<String>>().join("*");
            
    //         if !paths.contains_key(&key) || paths[&key] < total {
    //             paths.insert(key, total);
    //         }

    //         continue;
    //     }

    //     for target in targets {
    //         let (distance, _path) = find_distance(current_node.current_valve, target, &valves);
    //         let mut new_opened_valves = current_node.opened_valves.clone();
    //         new_opened_valves.append(&mut VecDeque::from(vec![target]));

    //         if (distance + 1) < current_node.time_remaining {
    //             nodes_to_search.push_back(SearchNode::new(
    //                 [current_node.valves_with_no_flow_rate.clone(), vec![current_node.current_valve]].concat(),
    //                 current_node.volume_released + (distance * current_node.current_flow_rate) + current_node.current_flow_rate,
    //                 current_node.current_flow_rate + valves.get(target).unwrap().flow_rate,
    //                 target,
    //                 current_node.time_remaining - distance - 1,
    //                 new_opened_valves
    //             ))
    //         } else {
    //             let total = current_node.volume_released + (current_node.time_remaining * current_node.current_flow_rate);

    //             let mut indices = Vec::from(current_node.opened_valves.clone());
    //             let key = indices.iter().map(|v| format!("{}", v)).collect::<Vec<String>>().join("*");
                
    //             if !paths.contains_key(&key) || paths[&key] < total {
    //                 paths.insert(key, total);
    //             }
    //         }
    //     }
    // }

    // let serialized_data = bincode::serialize(&paths).unwrap();
    // fs::write("paths", serialized_data).unwrap();

    // return;

    let paths: HashMap<String, u32> = bincode::deserialize(&fs::read("paths").unwrap()).unwrap();

    let mut a: Vec<(String, u32)> = paths.iter().map(|(s, t)| (String::from(s), *t)).collect();
    a.sort_by(|a, b| b.1.cmp(&a.1));

    let mut result = 0;
    
    for i in a.iter() {
        'bla: for j in a.iter() {
                for y in j.0.split("*") {
                    if i.0.split("*").collect::<Vec<&str>>().contains(&y) {
                        continue 'bla;
                    }
                }

                let current_result = i.1 + j.1;

                if current_result > result {
                    println!("{}; {}\n{}; {}", i.0, i.1, j.0, j.1);
                    result = current_result;
                }
        }
    }

    println!("{}", result);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 && args[1] == "one" {
        part_one();
    }

    part_two();
}
