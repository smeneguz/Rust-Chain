use std::ops::{Add, AddAssign};

use crate::transaction::{transaction_output::TransactionOutput, Transaction};

pub struct Totals {
    pub input: u64,
    pub output: u64,
}

impl Totals {
    pub fn calculate_fee(&self) -> u64 {
        match self.input.checked_sub(self.output) {
            Some(result) => result,
            None => 0,
        }
    }

    pub fn is_valid(&self) -> bool {
        return self.input >= self.output;
    }

    pub fn for_transaction(tx: &Transaction, previous_outputs: Vec<&TransactionOutput>) -> Self {
        let input_total: u64 = previous_outputs.iter().map(|output| output.amount).sum();
        let output_total = tx.get_output_total();

        Totals {
            input: input_total,
            output: output_total,
        }
    }

    pub fn new() -> Self {
        Totals {
            input: 0,
            output: 0,
        }
    }
}

impl Add for Totals {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            input: self.input + other.input,
            output: self.output + other.output,
        }
    }
}

impl AddAssign for Totals {
    fn add_assign(&mut self, rhs: Self) {
        self.input += rhs.input;
        self.output += rhs.output;
    }
}
