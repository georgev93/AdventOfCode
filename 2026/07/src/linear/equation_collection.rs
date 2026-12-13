use std::fmt::Debug;

use rustc_hash::{FxHashMap, FxHashSet};

use crate::coord::Coord;
use crate::coord::float_coord::FloatCoord;
use crate::linear::equation::{Equation, Term};
use crate::locations::RelationID;

#[derive(Default)]
pub struct EquationCollection {
    pub matrix: Vec<Vec<f64>>,
    pub rhs: Vec<FloatCoord>,
    pub term_lookup: Vec<RelationID>,
}

impl Debug for EquationCollection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let max_term_width = self
            .term_lookup
            .iter()
            .max_by(|a, b| a.len().cmp(&b.len()))
            .unwrap()
            .len();
        let term_width = max_term_width;
        let coeficient_width = term_width;
        writeln!(f, "Matrix: ")?;
        for term in &self.term_lookup {
            write!(f, "{:>term_width$}  ", term)?;
        }
        writeln!(f)?;
        for (i, row) in self.matrix.iter().enumerate() {
            for element in row {
                write!(f, "{:coeficient_width$}, ", element)?;
            }
            write!(f, " = {}", self.rhs[i])?;

            writeln!(f)?;
        }
        Ok(())
    }
}

impl From<&[Equation]> for EquationCollection {
    fn from(equations: &[Equation]) -> Self {
        let mut term_hashset = FxHashSet::default();
        for equation in equations {
            for var_name in equation.get_related_variables() {
                term_hashset.insert(var_name);
            }
        }
        let mut term_list = term_hashset.into_iter().collect::<Vec<RelationID>>();
        if term_list.contains(&"X".to_owned()) {
            term_list.retain(|a| a != &"X".to_owned());
            term_list.insert(0, "X".to_owned());
        }
        let term_hashmap = term_list
            .iter()
            .enumerate()
            .map(|(idx, value)| (value, idx))
            .collect::<FxHashMap<&RelationID, usize>>();

        let mut matrix = vec![vec![0.0; term_list.len()]; equations.len()];
        let mut rhs = vec![FloatCoord::default(); equations.len()];
        for (equation_idx, equation) in equations.iter().enumerate() {
            for term in &equation.terms {
                let term_idx = term_hashmap
                    .get(&term.name)
                    .expect("term hashmap should contain the name of this term");
                matrix[equation_idx][*term_idx] = term.coefficient;
            }
            rhs[equation_idx] = equation.rhs.into();
        }

        Self {
            matrix,
            rhs,
            term_lookup: term_list,
        }
    }
}

impl EquationCollection {
    fn eq_count(&self) -> usize {
        self.rhs.len()
    }

    fn term_count(&self) -> usize {
        self.term_lookup.len()
    }

    pub fn gaussian_elimination(&mut self) {
        // Thanks Michael Kraemer! Glory be.
        let mut pivot_row = 0;
        let mut pivot_col = 0;

        while pivot_row < self.eq_count() && pivot_col < self.term_count() {
            let Some((curr_row, biggest_coeficient_in_curr_column)) = self
                .matrix
                .iter()
                .enumerate()
                .skip(pivot_row)
                .map(|(idx, v)| (idx, v[pivot_col]))
                .find(|(idx, c)| c.abs() > 0.000_000_1)
            else {
                pivot_col += 1;
                continue;
            };
            let curr_coeficient = biggest_coeficient_in_curr_column;

            self.matrix.swap(pivot_row, curr_row);
            self.rhs.swap(pivot_row, curr_row);

            for lower_row in (pivot_row + 1)..self.eq_count() {
                let lower_coeficient = self.matrix[lower_row][pivot_col];
                if lower_coeficient.abs() < 0.000_000_1 {
                    continue;
                }

                let factor = lower_coeficient / curr_coeficient;
                self.matrix[lower_row][pivot_col] = 0.0;

                for later_col in (pivot_col + 1)..self.term_count() {
                    self.matrix[lower_row][later_col] -= factor * self.matrix[pivot_row][later_col];
                }
                let new_rhs = self.rhs[lower_row] - self.rhs[pivot_row] * factor;
                self.rhs[lower_row] = new_rhs;
            }

            pivot_row += 1;
            pivot_col += 1;
        }
    }

    pub fn perform_back_substitution(&mut self) -> Vec<(RelationID, Coord)> {
        // Thanks again Michael Kraemer!
        let mut var_values: Vec<FloatCoord> = vec![FloatCoord::default(); self.term_count()];
        for (eq_idx, matrix_row) in self.matrix.iter().enumerate().rev() {
            let first_nonzero_column = matrix_row
                .iter()
                .position(|c| c.abs() > 0.000_000_1)
                .unwrap();
            let mut sum = self.rhs[eq_idx];
            for column in first_nonzero_column..self.term_count() {
                let coeficient = matrix_row[column];
                if coeficient.abs() > 0.000_000_1 {
                    sum -= var_values[column] * coeficient;
                }
            }
            var_values[first_nonzero_column] = sum / matrix_row[first_nonzero_column]
        }
        var_values
            .into_iter()
            .map(Coord::from)
            .zip(self.term_lookup.clone())
            .map(|(a, b)| (b, a))
            .collect()
    }
}
