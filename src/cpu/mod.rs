//! RISC-V64 CPU 核心实现

pub mod registers;
pub mod memory;
pub mod instructions;

pub use registers::Registers;
pub use memory::Memory;
pub use instructions::Instruction;

use std::rc::Rc;
use std::cell::RefCell;

/// RISC-V64 CPU
pub struct Cpu {
    pub regs: Registers,
    pub pc: u64,
    pub memory: Rc<RefCell<Memory>>,
    pub running: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            regs: Registers::new(),
            pc: 0x8000_0000,
            memory: Rc::new(RefCell::new(Memory::new(128 * 1024 * 1024))),
            running: true,
        }
    }

    pub fn load_program(&mut self, data: &[u8], address: u64) {
        self.memory.borrow_mut().load(address, data);
        self.pc = address;
    }

    pub fn step(&mut self) -> Result<(), String> {
        if !self.running {
            return Ok(());
        }

        let opcode = self.fetch()?;
        self.execute(opcode)?;
        Ok(())
    }

    fn fetch(&self) -> Result<u32, String> {
        self.memory.borrow().read32(self.pc)
    }

    fn execute(&mut self, opcode: u32) -> Result<(), String> {
        let inst = Instruction::decode(opcode)?;
        self.regs.set(0, 0);

        match inst {
            Instruction::Add { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1);
                let b = self.regs.get(rs2);
                self.regs.set(rd, a.wrapping_add(b));
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Sub { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1);
                let b = self.regs.get(rs2);
                self.regs.set(rd, a.wrapping_sub(b));
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Addi { rd, rs1, imm } => {
                let a = self.regs.get(rs1);
                self.regs.set(rd, a.wrapping_add(imm as u64));
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::And { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1);
                let b = self.regs.get(rs2);
                self.regs.set(rd, a & b);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Or { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1);
                let b = self.regs.get(rs2);
                self.regs.set(rd, a | b);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Xor { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1);
                let b = self.regs.get(rs2);
                self.regs.set(rd, a ^ b);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Andi { rd, rs1, imm } => {
                let a = self.regs.get(rs1);
                self.regs.set(rd, a & (imm as u64));
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Ori { rd, rs1, imm } => {
                let a = self.regs.get(rs1);
                self.regs.set(rd, a | (imm as u64));
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Xori { rd, rs1, imm } => {
                let a = self.regs.get(rs1);
                self.regs.set(rd, a ^ (imm as u64));
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Slli { rd, rs1, shamt } => {
                let a = self.regs.get(rs1);
                self.regs.set(rd, a << shamt);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Srli { rd, rs1, shamt } => {
                let a = self.regs.get(rs1);
                self.regs.set(rd, a >> shamt);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Slt { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1) as i64;
                let b = self.regs.get(rs2) as i64;
                self.regs.set(rd, if a < b { 1 } else { 0 });
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Slti { rd, rs1, imm } => {
                let a = self.regs.get(rs1) as i64;
                self.regs.set(rd, if a < imm as i64 { 1 } else { 0 });
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Mul { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1) as i128;
                let b = self.regs.get(rs2) as i128;
                self.regs.set(rd, ((a * b) & 0xFFFF_FFFF_FFFF_FFFF) as u64);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Div { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1) as i64;
                let b = self.regs.get(rs2) as i64;
                if b == 0 {
                    self.regs.set(rd, u64::MAX);
                } else {
                    self.regs.set(rd, (a / b) as u64);
                }
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Rem { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1) as i64;
                let b = self.regs.get(rs2) as i64;
                if b == 0 {
                    self.regs.set(rd, a as u64);
                } else {
                    self.regs.set(rd, (a % b) as u64);
                }
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Ld { rd, rs1, imm } => {
                let base = self.regs.get(rs1);
                let addr = (base as i64).wrapping_add(imm as i64) as u64;
                let value = self.memory.borrow().read64(addr)?;
                self.regs.set(rd, value);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Lw { rd, rs1, imm } => {
                let base = self.regs.get(rs1);
                let addr = (base as i64).wrapping_add(imm as i64) as u64;
                let value = self.memory.borrow().read32(addr)? as i32 as u64;
                self.regs.set(rd, value);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Lb { rd, rs1, imm } => {
                let base = self.regs.get(rs1);
                let addr = (base as i64).wrapping_add(imm as i64) as u64;
                let value = self.memory.borrow().read8(addr)? as i8 as i32 as u64;
                self.regs.set(rd, value);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Lbu { rd, rs1, imm } => {
                let base = self.regs.get(rs1);
                let addr = (base as i64).wrapping_add(imm as i64) as u64;
                let value = self.memory.borrow().read8(addr)? as u64;
                self.regs.set(rd, value);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Sd { rs1, rs2, imm } => {
                let base = self.regs.get(rs1);
                let addr = (base as i64).wrapping_add(imm as i64) as u64;
                let value = self.regs.get(rs2);
                self.memory.borrow_mut().write64(addr, value)?;
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Sw { rs1, rs2, imm } => {
                let base = self.regs.get(rs1);
                let addr = (base as i64).wrapping_add(imm as i64) as u64;
                let value = self.regs.get(rs2) as u32;
                self.memory.borrow_mut().write32(addr, value)?;
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Sb { rs1, rs2, imm } => {
                let base = self.regs.get(rs1);
                let addr = (base as i64).wrapping_add(imm as i64) as u64;
                let value = self.regs.get(rs2) as u8;
                self.memory.borrow_mut().write8(addr, value)?;
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Beq { rs1, rs2, imm } => {
                let a = self.regs.get(rs1);
                let b = self.regs.get(rs2);
                if a == b {
                    self.pc = (self.pc as i64).wrapping_add(imm as i64) as u64;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }
            Instruction::Bne { rs1, rs2, imm } => {
                let a = self.regs.get(rs1);
                let b = self.regs.get(rs2);
                if a != b {
                    self.pc = (self.pc as i64).wrapping_add(imm as i64) as u64;
                } else {
                    self.pc = self.pc.wrapping_add(4);
                }
            }
            Instruction::Jal { rd, imm } => {
                let return_addr = self.pc.wrapping_add(4);
                self.pc = (self.pc as i64).wrapping_add(imm as i64) as u64;
                if rd != 0 {
                    self.regs.set(rd, return_addr);
                }
            }
            Instruction::Jalr { rd, rs1, imm } => {
                let return_addr = self.pc.wrapping_add(4);
                let base = self.regs.get(rs1);
                self.pc = (base as i64).wrapping_add(imm as i64) as u64;
                self.pc &= !1;
                if rd != 0 {
                    self.regs.set(rd, return_addr);
                }
            }
            Instruction::Auipc { rd, imm } => {
                self.regs.set(rd, self.pc.wrapping_add((imm as u64) << 12));
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Lui { rd, imm } => {
                self.regs.set(rd, (imm as u64) << 12);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Ecall => {
                self.handle_syscall()?;
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Ebreak => {
                self.running = false;
            }
            Instruction::Fence { .. } => {
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Sll { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1);
                let b = (self.regs.get(rs2) & 0x3F) as u32;
                self.regs.set(rd, a << b);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Srl { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1);
                let b = (self.regs.get(rs2) & 0x3F) as u32;
                self.regs.set(rd, a >> b);
                self.pc = self.pc.wrapping_add(4);
            }
            Instruction::Sra { rd, rs1, rs2 } => {
                let a = self.regs.get(rs1) as i64;
                let b = (self.regs.get(rs2) & 0x3F) as u32;
                self.regs.set(rd, (a >> b) as u64);
                self.pc = self.pc.wrapping_add(4);
            }
        }

        Ok(())
    }

    fn handle_syscall(&mut self) -> Result<(), String> {
        let a7 = self.regs.get(17);
        let a0 = self.regs.get(10);
        let a1 = self.regs.get(11);
        let a2 = self.regs.get(12);

        match a7 {
            // sys_write
            64 => {
                let buf_addr = a1;
                let count = a2 as usize;
                if a0 == 1 || a0 == 2 {
                    let data = self.memory.borrow().read_slice(buf_addr, count)?;
                    print!("{}", String::from_utf8_lossy(&data));
                }
                self.regs.set(10, count as u64);
            }
            // sys_read
            63 => {
                use std::io::{self, Read};
                let buf_addr = a1;
                let count = a2 as usize;
                if a0 == 0 {
                    // 从 stdin 读取
                    let mut input = String::new();
                    let bytes_read = if io::stdin().read_line(&mut input).is_ok() {
                        let bytes = input.into_bytes();
                        let len = bytes.len().min(count);
                        // 写入内存
                        for (i, &b) in bytes.iter().take(count).enumerate() {
                            self.memory.borrow_mut().write8(buf_addr + i as u64, b)?;
                        }
                        len
                    } else {
                        0
                    };
                    self.regs.set(10, bytes_read as u64);
                } else {
                    self.regs.set(10, 0);
                }
            }
            // sys_exit
            93 => {
                println!("\n[系统] 程序退出，返回值: {}", a0);
                self.running = false;
            }
            _ => {
                println!("[警告] 未知的系统调用: a7={}", a7);
            }
        }

        Ok(())
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}
