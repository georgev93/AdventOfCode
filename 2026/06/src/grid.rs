use std::collections::BTreeSet;

use rustc_hash::FxHashMap;

#[derive(Debug)]
pub struct Grid {
    nodes: Vec<Vec<usize>>,
    edge_length: usize,
    middle_nodes: Vec<usize>,
    edge_nodes: Vec<usize>,
    corner_nodes: Vec<usize>,
    used_nodes: Vec<usize>,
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
        let mut corner_nodes = Vec::with_capacity(4);
        let mut edge_nodes = Vec::with_capacity(nodes.len());
        let mut middle_nodes = Vec::with_capacity(nodes.len());
        for (idx, node) in nodes.iter().enumerate() {
            if node.is_empty() {
                continue;
            }
            used_nodes.push(idx);
            match node.len() {
                2 => corner_nodes.push(idx),
                3 => edge_nodes.push(idx),
                4 => middle_nodes.push(idx),
                _ => panic!("AAAhhh"),
            }
        }

        Self {
            nodes,
            edge_length: ((edge_nodes.len() + 4) / 4) + 1,
            middle_nodes,
            edge_nodes,
            corner_nodes,
            used_nodes,
        }
    }
}

impl Grid {
    pub fn find_opposite_midpoints(&self) -> (usize, usize) {
        let mut nodes_walked: Vec<usize> =
            vec![self.corner_nodes[0], self.nodes[self.corner_nodes[0]][0]];

        let midpoint_offset = self.edge_length.div_ceil(2);

        for _ in 2..(midpoint_offset + (self.edge_length - 1) * 2) {
            let last_node_num;
            let curr_node_num;
            if let [.., last_node_num_temp, curr_node_num_temp] = nodes_walked.as_slice() {
                last_node_num = *last_node_num_temp;
                curr_node_num = *curr_node_num_temp;
            } else {
                panic!("Failed to get two elements while walking perimeter");
            }
            let last_node = &self.nodes[last_node_num];
            let curr_node = &self.nodes[curr_node_num];
            for connected_node_num in curr_node {
                if !self.is_middle_node(*connected_node_num) && *connected_node_num != last_node_num
                {
                    nodes_walked.push(*connected_node_num);
                    break;
                }
            }
        }
        let midpoint_offset = self.edge_length / 2;
        let midpoint1 = nodes_walked[midpoint_offset];
        let midpoint2 = nodes_walked[midpoint_offset + (self.edge_length - 1) * 2];
        (midpoint1, midpoint2)
    }

    fn is_corner_node(&self, node_num: usize) -> bool {
        self.corner_nodes.binary_search(&node_num).is_ok()
    }

    fn is_middle_node(&self, node_num: usize) -> bool {
        self.middle_nodes.binary_search(&node_num).is_ok()
    }

    fn path_find_in_middle(
        &self,
        current_num: usize,
        last_num: usize,
        target: usize,
        current_length: usize,
        max_length: usize,
    ) -> Option<Vec<usize>> {
        if current_length >= max_length {
            return None;
        }
        for &connection in &self.nodes[current_num] {
            if connection == last_num {
                continue;
            }
            if connection == target {
                return Some(vec![connection]);
            }
            if self.is_middle_node(connection)
                && let Some(path_found) = self.path_find_in_middle(
                    connection,
                    current_num,
                    target,
                    current_length + 1,
                    max_length,
                )
            {
                let mut ret_val = path_found;
                ret_val.push(connection);
                return Some(ret_val);
            }
        }
        None
    }

    pub fn find_middle_node(&mut self) -> u64 {
        while self.used_nodes.len() > 1 {
            let mut perimeter_node_nums = self
                .used_nodes
                .iter()
                .filter(|&&n| self.nodes[n].len() < 4)
                .cloned()
                .collect::<Vec<_>>();
            perimeter_node_nums.sort();
            dbg!(&perimeter_node_nums);
            for &perimeter_node_num in perimeter_node_nums.iter() {
                dbg!(&perimeter_node_num);
                for connection in self.nodes[perimeter_node_num].clone() {
                    dbg!(&connection);
                    if self.is_middle_node(connection) {
                        if let Some(position) = self.nodes[connection]
                            .iter()
                            .position(|&x| x == perimeter_node_num)
                        {
                            dbg!(&position);
                            self.nodes[connection].remove(position);
                        } else {
                            panic!("Didn't find connection at node");
                        }
                    }
                }
                self.nodes[perimeter_node_num].clear();
                let used_nodes_position =
                    self.used_nodes.binary_search(&perimeter_node_num).unwrap();
                self.used_nodes.remove(used_nodes_position);
            }
        }
        self.used_nodes[0] as u64
    }

    // fn is_permiter_node(&self, node_num: usize) -> bool {
    //     self.corner_nodes.binary_search(&node_num).is_ok()
    //         || self.edge_nodes.binary_search(&node_num).is_ok()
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
        assert_eq!(6, grid.find_middle_node());
    }
}
