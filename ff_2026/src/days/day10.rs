use std::collections::HashMap;
use itertools::Itertools;

use crate::{FFResult};

enum BanenaInstr {
	MOVI(u8, u8),		// Load immediate value into register. (val, dest_reg)
	MOVR(u8, u8),		// Copy value from one register to another. (src_reg, dest_reg)
	ADDR(u8, u8, u8), 	// Add values from two registers and store result in a third register. (src_reg1, src_reg2, dest_reg)
	SUBR(u8, u8, u8), 	// Subtract values from two registers and store result in a third. (src_reg1, src_reg2, dest_reg)
	MULR(u8, u8, u8), 	// Multiply values from two registers and store result in a third. (src_reg1, src_reg2, dest_reg)
	MODR(u8, u8, u8), 	// Modulo values from two registers and store result in a third. (src_reg1, src_reg2, dest_reg)
	INCR(u8), 			// Increment value in a register by 1. (reg)
	DECR(u8),			// Decrement value in a register by 1. (reg)
	JMP(u8), 			// Jump to label. (label)
	JMPZ(u8, u8), 		// Jump to label if value in register is zero. (reg, label)
	JMPNZ(u8, u8)		// Jump to label if value in register is not zero. (reg, label)
}

impl BanenaInstr {
	pub fn new(instr: u8, args: Vec<u8>) -> Self {
		match instr {
			0 => BanenaInstr::MOVI(args[0], args[1]),
			1 => BanenaInstr::MOVR(args[0], args[1]),
			2 => BanenaInstr::ADDR(args[0], args[1], args[2]),
			3 => BanenaInstr::SUBR(args[0], args[1], args[2]),
			4 => BanenaInstr::MULR(args[0], args[1], args[2]),
			5 => BanenaInstr::MODR(args[0], args[1], args[2]),
			6 => BanenaInstr::INCR(args[0]),
			7 => BanenaInstr::DECR(args[0]),
			8 => BanenaInstr::JMP(args[0]),
			9 => BanenaInstr::JMPZ(args[0], args[1]),
			10 => BanenaInstr::JMPNZ(args[0], args[1]),
			_ => unreachable!()
		}
	}
}

#[derive(PartialEq, Eq)]
enum BanenaProgramResult {
	HALT,
	LOOP
}

struct BanenaProgram {
	code: Vec<BanenaInstr>,
	labels: HashMap<u8, usize>,
	
	instr_ptr: usize,
	registers: [u16; 16],

	instr_exec_count: usize,
}

impl BanenaProgram {
	pub fn new(code: Vec<BanenaInstr>, labels: HashMap<u8, usize>) -> Self {
		Self {
			code,
			labels,
			instr_ptr: 0,
			registers: [0u16; 16],
			instr_exec_count: 0
		}
	}

	pub fn clear_registers(&mut self) {
		for i in 0..16 {
			self.registers[i] = 0;
		}
	}

	pub fn execute(&mut self) -> BanenaProgramResult {
		self.instr_exec_count = 0;
		self.instr_ptr = 0;

		while self.instr_ptr < self.code.len() {
			self.instr_exec_count += 1;

			if self.instr_exec_count > 5000000 {
				return BanenaProgramResult::LOOP;
			}

			let instr = &self.code[self.instr_ptr];
			match instr {
				BanenaInstr::MOVI(val, dest_reg) => {
					self.registers[*dest_reg as usize] = *val as u16;
					self.instr_ptr += 1;
				}
				BanenaInstr::MOVR(src_reg, dest_reg) => {
					self.registers[*dest_reg as usize] = self.registers[*src_reg as usize];
					self.instr_ptr += 1;
				}
				BanenaInstr::ADDR(src_reg1, src_reg2, dest_reg) => {
					self.registers[*dest_reg as usize] = self.registers[*src_reg1 as usize].wrapping_add(self.registers[*src_reg2 as usize]);
					self.instr_ptr += 1;
				}
				BanenaInstr::SUBR(src_reg1, src_reg2, dest_reg) => {
					self.registers[*dest_reg as usize] = self.registers[*src_reg1 as usize].wrapping_sub(self.registers[*src_reg2 as usize]);
					self.instr_ptr += 1;
				}
				BanenaInstr::MULR(src_reg1, src_reg2, dest_reg) => {
					self.registers[*dest_reg as usize] = self.registers[*src_reg1 as usize].wrapping_mul(self.registers[*src_reg2 as usize]);
					self.instr_ptr += 1;
				}
				BanenaInstr::MODR(src_reg1, src_reg2, dest_reg) => {
					self.registers[*dest_reg as usize] = if self.registers[*src_reg1 as usize] == 0 || self.registers[*src_reg2 as usize] == 0 {
						0
					} else {
						self.registers[*src_reg1 as usize] % self.registers[*src_reg2 as usize]
					};
					self.instr_ptr += 1;
				}
				BanenaInstr::INCR(reg) => {
					self.registers[*reg as usize] = self.registers[*reg as usize].wrapping_add(1);
					self.instr_ptr += 1;
				}
				BanenaInstr::DECR(reg) => {
					self.registers[*reg as usize] = self.registers[*reg as usize].wrapping_sub(1);
					self.instr_ptr += 1;
				}
				BanenaInstr::JMP(label) => {
					self.instr_ptr = self.labels[label];
				}
				BanenaInstr::JMPZ(reg, label) => {
					if self.registers[*reg as usize] == 0 {
						self.instr_ptr = self.labels[label];
					} else {
						self.instr_ptr += 1;
					}
				}
				BanenaInstr::JMPNZ(reg, label) => {
					if self.registers[*reg as usize] != 0 {
						self.instr_ptr = self.labels[label];
					} else {
						self.instr_ptr += 1;
					}
				}
			}
		}

		BanenaProgramResult::HALT
	}

}

fn build_prgm(input: &str) -> BanenaProgram {
	let mut code = Vec::new();
	let mut labels = HashMap::new();

	for l in input.lines() {
		let prefix = &l[0..2];
		let tokens: Vec<char> = l[2..].chars().collect();

		if prefix == "ba" {
			// Instruction:
			let mut instr_na_count = 0u8;
			let mut is_instr_token = true;

			let mut arg_na_count = 0u8;
			let mut args = Vec::new();
			for (c1, c2) in tokens.into_iter().tuples() {
				if (c1, c2) == ('n', 'a') {
					if is_instr_token { instr_na_count += 1; } else { arg_na_count += 1; }
				} else if (c1, c2) == ('n', 'e') {
					if is_instr_token { 
						is_instr_token = false;
					} else {
						args.push(arg_na_count);
						arg_na_count = 0;
					}
				}
			}

			args.push(arg_na_count);
			code.push(BanenaInstr::new(instr_na_count, args));
		} else {
			// Label:
			let mut na_count = 0u8;
			for (_, _) in tokens.into_iter().tuples() {
				na_count += 1;
			}
			labels.insert(na_count, code.len());
		}
	}

	BanenaProgram::new(code, labels)
}

pub fn solve_part1(input: &String) -> FFResult {
	let mut prgm = build_prgm(input);
	prgm.execute();
	FFResult::Num(prgm.registers[0] as u64)
}

pub fn solve_part2(input: &String) -> FFResult {
	let mut loop_count = 0;

	let mut prgm = build_prgm(input);
	for init in 0..=99 {
		prgm.clear_registers();
		prgm.registers[0] = init;
		if prgm.execute() == BanenaProgramResult::LOOP {
			loop_count += 1;
		}
	}

	FFResult::Num(loop_count)
}

pub fn solve_part3(_input: &String) -> FFResult {
	FFResult::Num(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
		let input = String::from(r#"banenanena
banenananenana
banenanananenanana
banananenanenananenananana
banananenananananenanananenanananana
bananenananananane"#);
        let mut pgrm = build_prgm(&input);
		pgrm.execute();
        assert_eq!(pgrm.registers, [6, 1, 2, 3, 3, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

	#[test]
    fn part1_example2() {
		let input = String::from(r#"banenane
banenananananananananananena
banenanananananananananananananananananananananananananananananananananenana
banenanananananananananananananenanana
banenananananananananananananananananananananananananananananananananananananananenananana
banananenenananane
bananananenenanane
banananananenenanananane
bananananananenenane
banananananananane
banananananananane
bananananananane
banananananananena
banananananananenana
banananananananenanana
banananananananenananana"#);
        let mut pgrm = build_prgm(&input);
		pgrm.execute();
        assert_eq!(pgrm.registers, [3, 11, 34, 14, 39, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

	#[test]
    fn part1_example3() {
		let input = String::from(r#"banenanane
banananananenenena
banananananenanenanenana
banananananenananenananenanana
banananenanananenanananenananana
banananenananananenananananenanananana
banananenanananananenanananananenananananana
banananenananananananenananananananenanananananana
banananenanananananananenanananananananenananananananana
banananenananananananananenananananananananenanananananananana
banananenanananananananananenanananananananananenananananananananana"#);
        let mut pgrm = build_prgm(&input);
		pgrm.execute();
        assert_eq!(pgrm.registers, [2, 4, 16, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 0, 0, 0, 0, 0]);
    }

	#[test]
    fn part1_example4() {
		let input = String::from(r#"banenane
banananananananananenananananananana
banenanena
be
banenanenana
banananananananananenanana
benana
banenanenanana
banananananananananena
benanana
banenanenananana
banananananananananenana
benananananananananana
banenanenanananana
bananananananananane
benananananananananananana
banenanenananananana
benanananananananana
banenanenanananananana
benananananananana
banenanenananananananana
banananananananananenananananananananana
bena
banenanenanananananananana"#);
        let mut pgrm = build_prgm(&input);
		pgrm.execute();
        assert_eq!(pgrm.registers, [1, 0, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0]);
    }

	#[test]
    fn part1_example5() {
		let input = String::from(r#"banenananenana
banenananananananananananenanananananananananananananana
be
banananenanenananena
banananananananenanana
bananananananananenananana
bananananananananenanananananananananananananana
banananananananananananenananananananananananananananane"#);
        let mut pgrm = build_prgm(&input);
		pgrm.execute();
        assert_eq!(pgrm.registers, [0, 20, 2, 10, 65526, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

	#[test]
    fn part1_example6() {
		let input = String::from(r#"banenananananananananananananananananananananena
benanana
bananananananananena
banenananananananananananananananenana
benananana
bananananananananenana
banenananananananananananenanana
bena
bananananananananenanana
banananenenane
banananenananene
banananananananananananenanananena
banananananananananananenananenananana
banananananananananananenanenanana
banenanena
bananananananananane
banene
be
bananananananananena
bananananananane
bananananananananananenane"#);
        let mut pgrm = build_prgm(&input);
		pgrm.execute();
        assert_eq!(pgrm.registers, [44802, 65535, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

	#[test]
    fn part1_example7() {
		let input = String::from(r#"banenanena
banenanananananananananananananananenanana
be
banananenenanenana
bananenane
bananenananena
bananananananananenanana
banananananananananananenananane
banenena
banenenana"#);
        let mut pgrm = build_prgm(&input);
		pgrm.execute();
        assert_eq!(pgrm.registers, [610, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
}