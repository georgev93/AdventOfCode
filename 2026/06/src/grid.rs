use std::collections::BTreeSet;

use rustc_hash::FxHashMap;

#[derive(Debug)]
pub struct Grid {
    nodes: Vec<Vec<usize>>,
    edge_length: usize,
    used_nodes: Vec<usize>,
    middle_node: Option<usize>,
    organized_grid: Option<Vec<Vec<usize>>>,
    nodes_with_dist_to_perim: Vec<Vec<usize>>,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub num: u64,
    pub connections: Vec<u64>,
}

impl<T: AsRef<str>> From<T> for Grid {
    fn from(value: T) -> Self {
        let mut nodes: Vec<Vec<usize>> = Vec::new();
        for line in value.as_ref().lines() {
            let new_node = Node::from(line);
            let num = new_node.num as usize;
            if num >= nodes.len() {
                nodes.resize_with(num + 1, || Vec::with_capacity(4));
            }
            for connection in &new_node.connections {
                if *connection as usize >= nodes.len() {
                    nodes.resize_with(*connection as usize + 1, || Vec::with_capacity(4));
                }
            }
            for connection in new_node.connections {
                if !nodes[num].contains(&(connection as usize)) {
                    nodes[num].push(connection as usize);
                }
                if !nodes[connection as usize].contains(&(new_node.num as usize)) {
                    nodes[connection as usize].push(new_node.num as usize);
                }
            }
        }

        let mut used_nodes = Vec::with_capacity(nodes.len());
        for (idx, node) in nodes.iter().enumerate() {
            if node.is_empty() {
                continue;
            }
            used_nodes.push(idx);
        }

        let edge_length = (used_nodes.len() as f64).sqrt() as usize;

        Self {
            nodes,
            edge_length,
            used_nodes,
            middle_node: None,
            organized_grid: None,
            nodes_with_dist_to_perim: Vec::with_capacity(edge_length.div_ceil(2)),
        }
    }
}

impl Grid {
    pub fn get_middle_node(&mut self) -> usize {
        if let Some(middle_node) = self.middle_node {
            middle_node
        } else {
            self.find_middle_node();
            self.middle_node.unwrap()
        }
    }

    fn find_middle_node(&mut self) {
        let mut nodes = self.nodes.clone();
        let mut used_nodes = self.used_nodes.clone();
        while !used_nodes.is_empty() {
            self.nodes_with_dist_to_perim.push(
                used_nodes
                    .iter()
                    .filter(|&&n| nodes[n].len() < 4)
                    .cloned()
                    .collect::<Vec<_>>(),
            );
            for &perimeter_node_num in self.nodes_with_dist_to_perim.last().unwrap().iter() {
                for connection in nodes[perimeter_node_num].clone() {
                    if nodes[connection].len() == 4 {
                        if let Some(position) = nodes[connection]
                            .iter()
                            .position(|&x| x == perimeter_node_num)
                        {
                            nodes[connection].remove(position);
                        } else {
                            panic!("Didn't find connection at node");
                        }
                    }
                }
                nodes[perimeter_node_num].clear();
                let used_nodes_position = used_nodes.binary_search(&perimeter_node_num).unwrap();
                used_nodes.remove(used_nodes_position);
            }
        }
        self.middle_node = Some(self.nodes_with_dist_to_perim.last().unwrap()[0]);
    }

    // fn organize_grid() {
    //     let
    // }
}

impl<T: AsRef<str>> From<T> for Node {
    fn from(value: T) -> Self {
        let value = value.as_ref().trim_end();
        let hypen_split = value.split('-').collect::<Vec<_>>();
        let node_str = hypen_split[0];
        let connection_strs = hypen_split[1].split(',').collect::<Vec<_>>();

        let mut connections: Vec<u64> = Vec::new();
        for connection_str in connection_strs {
            connections.push(str_to_num(connection_str));
        }

        Self {
            num: str_to_num(node_str),
            connections,
        }
    }
}

impl Node {
    fn add_connection(&mut self, new_connection: u64) {
        if !self.connections.contains(&new_connection) {
            self.connections.push(new_connection);
        }
    }

    fn from_nums(num: u64, connections: &[u64]) -> Self {
        Self {
            num,
            connections: connections.to_owned(),
        }
    }
}

fn str_to_num(input: impl AsRef<[u8]>) -> u64 {
    let mut digit_mult = 1u64;
    let mut output = 0;
    for c in input.as_ref().iter().rev() {
        output += ((*c - b'0') as u64) * digit_mult;
        digit_mult *= 10;
    }
    output
}

fn add_connection(optional_node: &mut Option<Node>, num: u64, connection: u64) {
    if let Some(node) = optional_node {
        node.add_connection(connection);
    } else {
        *optional_node = Some(Node::from_nums(num, &[connection]));
    }
}

#[cfg(test)]
mod tests {
    use crate::{file_parser, grid::str_to_num};

    use super::*;

    #[test]
    fn str_to_num_tests() {
        assert_eq!(123, str_to_num("123"));
        assert_eq!(0, str_to_num("0"));
        assert_eq!(9, str_to_num("9"));
    }

    #[test]
    fn input_line_parse() {
        let line1: Node = "23-999,1,40\n".into();
        assert_eq!(line1.num, 23);
        assert_eq!(line1.connections.len(), 3);
        assert_eq!(line1.connections[0], 999);
        assert_eq!(line1.connections[1], 1);
        assert_eq!(line1.connections[2], 40);
    }

    #[test]
    fn parse() {
        let mut grid = Grid::from(file_parser::FileParser::new("data/example.txt").get_str());
        assert_eq!(6, grid.get_middle_node());
    }
}
