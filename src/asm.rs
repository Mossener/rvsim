//! RISC-V 汇编解析器
//! 支持基本指令：lui, addi, add, sub, mul, div, sd, ld, beq, bne, jal, jalr, ecall, eb ranch

use std::collections::HashMap;
use std::str::Lines;

/// 寄存器名称到编号的映射
pub fn reg_index(name: &str) -> Option<usize> {
    let name = name.trim_start_matches('x').to_lowercase();
    match name.as_str() {
        "zero" | "0"  => Some(0),
        "ra" | "1"   => Some(1),
        "sp" | "2"   => Some(2),
        "gp" | "3"   => Some(3),
        "tp" | "4"   => Some(4),
        "t0" | "5"   => Some(5),
        "t1" | "6"   => Some(6),
        "t2" | "7"   => Some(7),
        "s0" | "8"   => Some(8),
        "fp" | "8"   => Some(8),
        "s1" | "9"   => Some(9),
        "a0" | "10"  => Some(10),
        "a1" | "11"  => Some(11),
        "a2" | "12"  => Some(12),
        "a3" | "13"  => Some(13),
        "a4" | "14"  => Some(14),
        "a5" | "15"  => Some(15),
        "a6" | "16"  => Some(16),
        "a7" | "17"  => Some(17),
        "s2" | "18"  => Some(18),
        "s3" | "19"  => Some(19),
        "s4" | "20"  => Some(20),
        "s5" | "21"  => Some(21),
        "s6" | "22"  => Some(22),
        "s7" | "23"  => Some(23),
        "s8" | "24"  => Some(24),
        "s9" | "25"  => Some(25),
        "s10" | "26" => Some(26),
        "s11" | "27" => Some(27),
        "t3" | "28"  => Some(28),
        "t4" | "29"  => Some(29),
        "t5" | "30"  => Some(30),
        "t6" | "31"  => Some(31),
        _ => None,
    }
}

/// RISC-V 指令编码
/// LUI: 将 imm 左移 12 位放入 rd
pub fn lui(rd: usize, imm: u32) -> u32 {
    ((imm & 0xFFFFF) << 12) | ((rd as u32 & 0x1F) << 7) | 0x37
}

pub fn auipc(rd: usize, imm: u32) -> u32 {
    ((imm & 0xFFFFF000) >> 12) << 12 | ((rd as u32 & 0x1F) << 7) | 0x17
}

pub fn addi(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | ((rd as u32 & 0x1F) << 7) | 0x13
}

pub fn andi(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (1_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x13
}

pub fn ori(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (6_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x13
}

pub fn xori(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (4_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x13
}

pub fn slli(rd: usize, rs1: usize, shamt: u32) -> u32 {
    (1_u32 << 26) | ((shamt & 0x3F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (1_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x13
}

pub fn srli(rd: usize, rs1: usize, shamt: u32) -> u32 {
    (0_u32 << 26) | ((shamt & 0x3F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (5_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x13
}

pub fn srai(rd: usize, rs1: usize, shamt: u32) -> u32 {
    (0x20_u32 << 26) | ((shamt & 0x3F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (5_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x13
}

pub fn slti(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (2_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x13
}

// R 型指令
pub fn r_type(opcode: u32, rd: usize, funct3: u32, rs1: usize, rs2: usize, funct7: u32) -> u32 {
    (funct7 << 25) | ((rs2 as u32 & 0x1F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (funct3 << 12) | ((rd as u32 & 0x1F) << 7) | opcode
}

pub fn add(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 0, rs1, rs2, 0)
}

pub fn sub(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 0, rs1, rs2, 0x20)
}

pub fn mul(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 0, rs1, rs2, 1)
}

pub fn div(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 4, rs1, rs2, 1)
}

pub fn rem(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 6, rs1, rs2, 1)
}

pub fn and(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 7, rs1, rs2, 0)
}

pub fn or(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 6, rs1, rs2, 0)
}

pub fn xor(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 4, rs1, rs2, 0)
}

pub fn sll(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 1, rs1, rs2, 0)
}

pub fn srl(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 5, rs1, rs2, 0)
}

pub fn slt(rd: usize, rs1: usize, rs2: usize) -> u32 {
    r_type(0x33, rd, 2, rs1, rs2, 0)
}

// 加载存储指令
pub fn ld(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (3_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x03
}

pub fn lw(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (2_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x03
}

pub fn lb(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (0_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x03
}

pub fn lbu(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (4_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x03
}

pub fn sd(rs1: usize, rs2: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    let bits_11_5 = (imm >> 5) & 0x7F;
    let bits_4_0 = imm & 0x1F;
    (bits_11_5 << 25) | ((rs2 as u32 & 0x1F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (3_u32 << 12) | (bits_4_0 << 7) | 0x23
}

pub fn sw(rs1: usize, rs2: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    let bits_11_5 = (imm >> 5) & 0x7F;
    let bits_4_0 = imm & 0x1F;
    (bits_11_5 << 25) | ((rs2 as u32 & 0x1F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (2_u32 << 12) | (bits_4_0 << 7) | 0x23
}

pub fn sb(rs2: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    let bits_11_5 = (imm >> 5) & 0x7F;
    let bits_4_0 = imm & 0x1F;
    (bits_11_5 << 25) | ((rs2 as u32 & 0x1F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (0_u32 << 12) | (bits_4_0 << 7) | 0x23
}

// 分支指令
pub fn beq(rs1: usize, rs2: usize, imm: i32) -> u32 {
    // B-type: imm[12]|imm[10:5]|imm[11]|imm[4:1]
    let imm = ((imm as u32) << 19) >> 19;  // 符号扩展到 13 位
    let imm_12 = (imm >> 12) & 1;
    let imm_11 = (imm >> 11) & 1;
    let imm_10_5 = (imm >> 5) & 0x3F;
    let imm_4_1 = imm & 0x1E;
    let imm_11_5 = ((imm_12 as u32) << 6) | (imm_10_5 as u32);
    let imm_4_0 = ((imm_11 as u32) << 4) | (imm_4_1 as u32);
    (imm_11_5 << 25) | ((rs2 as u32 & 0x1F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (0_u32 << 12) | (imm_4_0 << 7) | 0x63
}

pub fn bne(rs1: usize, rs2: usize, imm: i32) -> u32 {
    let imm = ((imm as u32) << 19) >> 19;
    let imm_12 = (imm >> 12) & 1;
    let imm_11 = (imm >> 11) & 1;
    let imm_10_5 = (imm >> 5) & 0x3F;
    let imm_4_1 = imm & 0x1E;
    let imm_11_5 = ((imm_12 as u32) << 6) | (imm_10_5 as u32);
    let imm_4_0 = ((imm_11 as u32) << 4) | (imm_4_1 as u32);
    (imm_11_5 << 25) | ((rs2 as u32 & 0x1F) << 20) | ((rs1 as u32 & 0x1F) << 15) | (1_u32 << 12) | (imm_4_0 << 7) | 0x63
}

// 跳转指令
pub fn jal(rd: usize, imm: i32) -> u32 {
    // JAL 立即数编码: imm[20]|imm[10:1]|imm[11]|imm[19:12]
    let imm = imm as u32;
    
    let imm20 = (imm >> 20) & 1;
    let imm19_12 = (imm >> 12) & 0xFF;  // 直接取 bits[19:12]
    let imm11 = (imm >> 11) & 1;
    let imm10_1 = (imm >> 1) & 0x3FF;
    
    // upper = imm[20]|imm[19:12]|imm[11]|imm[10:1]
    let upper = (imm20 << 19) | (imm19_12 << 12) | (imm11 << 11) | imm10_1;
    
    // JAL 指令格式: [upper:20bits][rd:5bits][opcode:7bits]
    (upper << 12) | ((rd as u32 & 0x1F) << 7) | 0x6F
}

pub fn jalr(rd: usize, rs1: usize, imm: i32) -> u32 {
    let imm = (imm as u32) & 0xFFF;
    (imm << 20) | ((rs1 as u32 & 0x1F) << 15) | (0_u32 << 12) | ((rd as u32 & 0x1F) << 7) | 0x67
}

pub fn ecall() -> u32 {
    0x73
}

pub fn ebreak() -> u32 {
    0x100073
}

pub fn fence() -> u32 {
    0x0000000F
}

/// 解析立即数
fn parse_imm(s: &str) -> Option<i32> {
    let s = s.trim();
    // 字符常量，如 'e' 或 '\n'
    if s.starts_with('\'') && s.ends_with('\'') && s.len() >= 3 {
        let ch = s[1..s.len()-1].chars().next()?;
        return Some(ch as i32);
    }
    if s.starts_with("0x") || s.starts_with("0X") {
        i32::from_str_radix(&s[2..], 16).ok()
    } else if s.starts_with("-0x") || s.starts_with("-0X") {
        i32::from_str_radix(&s[3..], 16).ok().map(|v| -v)
    } else {
        s.parse::<i32>().ok()
    }
}

/// 解析寄存器
fn parse_reg(s: &str) -> Option<usize> {
    reg_index(s.trim())
}

/// 移除注释和多余空白，保留逗号和引号内的空格
fn clean_line(line: &str) -> String {
    // 移除注释
    let line = line.split('#').next().unwrap_or(line);
    // 移除多余空白但保留逗号和引号内的空格
    let mut result = String::new();
    let mut last_was_space = false;
    let mut in_string = false;
    for c in line.chars() {
        if c == '"' || c == '\'' {
            in_string = !in_string;
            result.push(c);
            last_was_space = false;
        } else if c.is_whitespace() {
            if in_string {
                result.push(c); // 引号内保留空格
                last_was_space = false;
            } else if !last_was_space && !result.is_empty() {
                let last = result.chars().last().unwrap_or(' ');
                if last != ',' && last != ':' {
                    result.push(' ');
                }
                last_was_space = true;
            }
        } else {
            result.push(c);
            last_was_space = false;
        }
    }
    result.trim().to_string()
}

/// 汇编解析错误
#[derive(Debug)]
pub enum ParseError {
    UnknownInstruction(String),
    InvalidOperand(String),
    UndefinedLabel(String),
    InvalidSyntax(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownInstruction(s) => write!(f, "未知指令: {}", s),
            Self::InvalidOperand(s) => write!(f, "无效操作数: {}", s),
            Self::UndefinedLabel(s) => write!(f, "未定义的标签: {}", s),
            Self::InvalidSyntax(s) => write!(f, "无效语法: {}", s),
        }
    }
}

/// 汇编器
pub struct Assembler {
    code: Vec<u8>,
    labels: HashMap<String, u64>,
    data: HashMap<String, Vec<u8>>,
    pc: u64,
    code_start: u64,
    data_start: u64,
}

impl Assembler {
    pub fn new(code_start: u64, data_start: u64) -> Self {
        Self {
            code: Vec::new(),
            labels: HashMap::new(),
            data: HashMap::new(),
            pc: code_start,
            code_start,
            data_start,
        }
    }

    /// 添加指令字节 (小端)
    fn add_inst(&mut self, inst: u32) {
        self.code.extend_from_slice(&inst.to_le_bytes());
        self.pc += 4;
    }

    /// 解析 .data 段
    fn parse_data_section(&mut self, lines: &mut Lines) {
        for line in lines {
            let line = clean_line(line);
            if line.is_empty() { continue; }

            if line.starts_with(".section") || line.starts_with(".text") {
                break;
            }

            if line.starts_with(".asciz") || line.starts_with(".ascii") {
                // label: .asciz "string"
                let parts: Vec<&str> = line.splitn(2, ':').collect();
                if parts.len() != 2 { continue; }
                let label = parts[0].trim();
                let content = parts[1].trim_start_matches(".asciz").trim_start_matches(".ascii");
                let content = content.trim_matches('"').trim_matches('\'');
                let mut bytes = content.as_bytes().to_vec();
                if line.contains(".asciz") {
                    bytes.push(0); // null terminated
                }
                self.data.insert(label.to_string(), bytes);
            } else if line.starts_with(".byte") {
                let parts: Vec<&str> = line.splitn(2, ':').collect();
                if parts.len() != 2 { continue; }
                let label = parts[0].trim();
                let values = parts[1].trim_start_matches(".byte");
                let bytes: Vec<u8> = values.split(',')
                    .filter_map(|s| s.trim().parse::<u8>().ok())
                    .collect();
                self.data.insert(label.to_string(), bytes);
            } else if line.starts_with(".word") {
                let parts: Vec<&str> = line.splitn(2, ':').collect();
                if parts.len() != 2 { continue; }
                let label = parts[0].trim();
                let values = parts[1].trim_start_matches(".word");
                let mut bytes = Vec::new();
                for v in values.split(',') {
                    if let Ok(val) = v.trim().parse::<u32>() {
                        bytes.extend_from_slice(&val.to_le_bytes());
                    }
                }
                self.data.insert(label.to_string(), bytes);
            }
        }
    }

    /// 第一遍：收集标签
    fn pass1(&mut self, source: &str) {
        let mut addr = self.code_start;
        let mut data_addr = self.data_start;
        let mut in_code = true;
        let mut in_data = false;

        for line in source.lines() {
            let line = clean_line(line);
            if line.is_empty() { continue; }

            // 检查节指令
            if line.starts_with(".section") {
                if line.contains(".data") || line.starts_with(".data") {
                    in_code = false;
                    in_data = true;
                    addr = data_addr;
                } else if line.contains(".text") || line.starts_with(".text") {
                    in_code = true;
                    in_data = false;
                    addr = self.code_start;
                }
                continue;
            }

            if in_data {
                // 处理数据段标签
                if let Some(pos) = line.find(':') {
                    let label = line[..pos].trim().to_string();
                    let rest = line[pos+1..].trim();
                    if rest.starts_with(".asciz") || rest.starts_with(".ascii") {
                        self.labels.insert(label.clone(), data_addr);
                        let content = rest.trim_start_matches(".asciz").trim_start_matches(".ascii");
                        let content = content.trim_matches('"').trim_matches('\'');
                        let mut size = content.len();
                        if rest.starts_with(".asciz") { size += 1; }
                        data_addr += size as u64;
                        continue;
                    } else if rest.starts_with(".byte") {
                        self.labels.insert(label.clone(), data_addr);
                        let values = rest.trim_start_matches(".byte");
                        let count = values.split(',').count();
                        data_addr += count as u64;
                        continue;
                    } else if rest.starts_with(".word") {
                        self.labels.insert(label.clone(), data_addr);
                        let values = rest.trim_start_matches(".word");
                        let count = values.split(',').count();
                        data_addr += (count * 4) as u64;
                        continue;
                    } else if rest.starts_with(".zero") {
                        self.labels.insert(label.clone(), data_addr);
                        let size = rest.trim_start_matches(".zero").trim().parse::<u64>().unwrap_or(0);
                        data_addr += size;
                        continue;
                    } else if rest.starts_with(".space") || rest.starts_with(".skip") {
                        self.labels.insert(label.clone(), data_addr);
                        let size = rest.trim_start_matches(".space").trim_start_matches(".skip").trim().parse::<u64>().unwrap_or(0);
                        data_addr += size;
                        continue;
                    }
                }
                continue;
            }

            if in_code {
                if let Some(pos) = line.find(':') {
                    let label = line[..pos].trim().to_string();
                    if !line[pos+1..].trim().is_empty() {
                        self.labels.insert(label.clone(), addr);
                        addr += 4;
                    } else {
                        self.labels.insert(label.clone(), addr);
                    }
                } else if !line.starts_with('.') {
                    addr += 4;
                }
            }
        }
    }

    /// 第二遍：生成代码
    fn pass2(&mut self, source: &str) -> Result<(), ParseError> {
        let mut pc = self.code_start;
        let mut in_code = true;

        for line in source.lines() {
            let line = clean_line(line);
            if line.is_empty() { continue; }

            // 检查节指令
            if line.starts_with(".section") {
                if line.contains(".data") || line.contains(".bss") || line.starts_with(".data") || line.starts_with(".bss") {
                    in_code = false;
                } else if line.contains(".text") || line.starts_with(".text") {
                    in_code = true;
                    pc = self.code_start;
                }
                continue;
            }

            // 处理 .data 和 .bss 直接出现的情况
            if line == ".data" || line == ".bss" {
                in_code = false;
                continue;
            }

            // 跳过数据段
            if !in_code {
                continue;
            }

            // 跳过伪指令
            if line.starts_with(".globl") || line.starts_with(".type") {
                continue;
            }

            // 跳过数据段指令
            if line.starts_with(".asciz") || line.starts_with(".ascii") || 
               line.starts_with(".byte") || line.starts_with(".word") ||
               line.starts_with(".zero") || line.starts_with(".space") || line.starts_with(".skip") {
                continue;
            }

            // 标签定义
            if let Some(pos) = line.find(':') {
                let rest = line[pos+1..].trim();
                if rest.is_empty() { continue; }
                // 跳过数据指令
                if rest.starts_with(".asciz") || rest.starts_with(".ascii") || 
                   rest.starts_with(".byte") || rest.starts_with(".word") ||
                   rest.starts_with(".zero") || rest.starts_with(".space") || rest.starts_with(".skip") {
                    continue;
                }
                self.parse_instruction(rest, &mut pc)?;
                continue;
            }

            self.parse_instruction(&line, &mut pc)?;
        }

        Ok(())
    }

    /// 第三遍：收集数据并添加到代码
    fn pass3(&mut self, source: &str) {
        let mut in_data = false;
        let mut has_data = false;
        let mut data_bytes: Vec<u8> = Vec::new();  // 先收集数据

        eprintln!("[pass3] 开始, code.len()={}", self.code.len());
        for line in source.lines() {
            let line = clean_line(line);
            eprintln!("[pass3] 处理行: '{}'", line);
            if line.is_empty() { continue; }

            // 处理 .section 指令
            if line.starts_with(".section") {
                if line.contains(".data") || line.contains(".bss") || line.starts_with(".data") || line.starts_with(".bss") {
                    in_data = true;
                    has_data = true;
                    eprintln!("[pass3] 进入数据段");
                } else if line.contains(".text") || line.starts_with(".text") {
                    eprintln!("[pass3] 退出数据段");
                    break;
                }
                continue;
            }

            // 处理 .data 和 .bss 直接出现的情况
            if line == ".data" || line == ".bss" {
                in_data = true;
                has_data = true;
                eprintln!("[pass3] 进入数据段");
                continue;
            }

            if in_data {
                // 检查是否有标签
                if let Some(pos) = line.find(':') {
                    let rest = line[pos+1..].trim();
                    eprintln!("[pass3] 数据: rest='{}'", rest);
                    self.process_data_directive(rest, &mut data_bytes);
                } else if line.starts_with(".zero") || line.starts_with(".space") || line.starts_with(".skip") {
                    // 无标签的 .zero 指令
                    self.process_data_directive(&line, &mut data_bytes);
                }
            }
        }

        eprintln!("[pass3] 收集到 {} 字节数据", data_bytes.len());

        // 如果没有数据段，不填充任何东西
        if !has_data {
            return;
        }

        // 计算需要填充到的总大小（至少容纳到 data_start + data_size）
        let _total_size = (self.data_start - self.code_start) as usize + data_bytes.len();
        
        // 填充到数据起始位置
        let data_start_offset = (self.data_start - self.code_start) as usize;
        eprintln!("[pass3] 填充到 offset {}", data_start_offset);
        while self.code.len() < data_start_offset {
            self.code.push(0);
        }
        eprintln!("[pass3] 填充后, code.len()={}", self.code.len());
        
        // 追加数据到正确位置
        eprintln!("[pass3] 添加数据 {} 字节到 offset {}", data_bytes.len(), data_start_offset);
        self.code.extend_from_slice(&data_bytes);
        eprintln!("[pass3] 添加后, code.len()={}", self.code.len());
    }

    /// 处理数据指令
    fn process_data_directive(&self, directive: &str, data_bytes: &mut Vec<u8>) {
        if directive.starts_with(".asciz") || directive.starts_with(".ascii") {
            let content = directive.trim_start_matches(".asciz").trim_start_matches(".ascii").trim();
            let content = content.trim_matches('"').trim_matches('\'');
            // 处理转义序列
            let chars: Vec<char> = content.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    match chars[i + 1] {
                        'n' => data_bytes.push(b'\n'),
                        'r' => data_bytes.push(b'\r'),
                        't' => data_bytes.push(b'\t'),
                        '\\' => data_bytes.push(b'\\'),
                        '0' => data_bytes.push(0),
                        _ => {
                            data_bytes.push(chars[i] as u8);
                            data_bytes.push(chars[i + 1] as u8);
                        }
                    }
                    i += 2;
                } else {
                    data_bytes.push(chars[i] as u8);
                    i += 1;
                }
            }
            if directive.starts_with(".asciz") {
                data_bytes.push(0);
            }
        } else if directive.starts_with(".byte") {
            let values = directive.trim_start_matches(".byte");
            for v in values.split(',') {
                if let Ok(b) = v.trim().parse::<u8>() {
                    data_bytes.push(b);
                }
            }
        } else if directive.starts_with(".word") {
            let values = directive.trim_start_matches(".word");
            for v in values.split(',') {
                if let Ok(w) = v.trim().parse::<u32>() {
                    data_bytes.extend_from_slice(&w.to_le_bytes());
                }
            }
        } else if directive.starts_with(".zero") || directive.starts_with(".space") || directive.starts_with(".skip") {
            let size_str = directive.trim_start_matches(".zero").trim_start_matches(".space").trim_start_matches(".skip").trim();
            if let Ok(size) = size_str.parse::<usize>() {
                for _ in 0..size {
                    data_bytes.push(0);
                }
            }
        }
    }

    fn parse_instruction(&mut self, line: &str, pc: &mut u64) -> Result<(), ParseError> {
        // 先按空格分割获取操作码
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.is_empty() { return Ok(()); }

        let op = words[0].to_lowercase();

        // 操作数部分（如果有逗号的话）
        let operands: Vec<String> = if words.len() > 1 {
            let rest = words[1..].join(" ");
            // 按逗号分割操作数
            rest.split(',').map(|s| s.trim().to_string()).collect()
        } else {
            vec![]
        };

        match op.as_str() {
            // 加载立即数
            "li" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let imm = parse_imm(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;

                // 展开为 lui + addi
                self.add_inst(lui(rd, (imm as u32) >> 12));
                self.add_inst(addi(rd, rd, imm & 0xFFF));
            }

            // LUI
            "lui" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let imm = parse_imm(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                self.add_inst(lui(rd, imm as u32));
            }

            // AUIPC
            "auipc" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let imm = parse_imm(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                self.add_inst(auipc(rd, imm as u32));
            }

            // LA (伪指令)
            "la" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let label = operands[1].to_string();

                if let Some(&addr) = self.labels.get(&label) {
                    self.add_inst(lui(rd, (addr >> 12) as u32));
                    self.add_inst(addi(rd, rd, (addr & 0xFFF) as i32));
                } else {
                    return Err(ParseError::UndefinedLabel(label));
                }
            }

            // LD
            "ld" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let addr_part = &operands[1];
                let (offset, base_reg) = Self::parse_mem_operand(addr_part)?;
                self.add_inst(ld(rd, base_reg, offset));
            }

            // LB
            "lb" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let addr_part = &operands[1];
                let (offset, base_reg) = Self::parse_mem_operand(addr_part)?;
                self.add_inst(lb(rd, base_reg, offset));
            }

            // LBU
            "lbu" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let addr_part = &operands[1];
                let (offset, base_reg) = Self::parse_mem_operand(addr_part)?;
                self.add_inst(lbu(rd, base_reg, offset));
            }

            // LW
            "lw" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let addr_part = &operands[1];
                let (offset, base_reg) = Self::parse_mem_operand(addr_part)?;
                self.add_inst(lw(rd, base_reg, offset));
            }

            // SD
            "sd" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rs2 = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let addr_part = &operands[1];
                let (offset, base_reg) = Self::parse_mem_operand(addr_part)?;
                self.add_inst(sd(base_reg, rs2, offset));
            }

            // ADDI
            "addi" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let imm = parse_imm(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(addi(rd, rs1, imm));
            }

            // ANDI, ORI, XORI
            "andi" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let imm = parse_imm(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(andi(rd, rs1, imm));
            }

            "ori" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let imm = parse_imm(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(ori(rd, rs1, imm));
            }

            // SLLI, SRLI
            "slli" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let shamt = operands[2].parse::<u32>().map_err(|_| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(slli(rd, rs1, shamt));
            }

            "srli" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let shamt = operands[2].parse::<u32>().map_err(|_| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(srli(rd, rs1, shamt));
            }

            // R 型指令
            "add" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(add(rd, rs1, rs2));
            }

            "sub" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(sub(rd, rs1, rs2));
            }

            "mul" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(mul(rd, rs1, rs2));
            }

            "div" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(div(rd, rs1, rs2));
            }

            "rem" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(rem(rd, rs1, rs2));
            }

            "and" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(and(rd, rs1, rs2));
            }

            "or" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(or(rd, rs1, rs2));
            }

            "xor" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(xor(rd, rs1, rs2));
            }

            "slt" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let rs2 = parse_reg(&operands[2]).ok_or_else(|| ParseError::InvalidOperand(operands[2].to_string()))?;
                self.add_inst(slt(rd, rs1, rs2));
            }

            // 分支指令
            "beq" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rs1 = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs2 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let label = operands[2].to_string();
                if let Some(&target) = self.labels.get(&label) {
                    let offset = target as i32 - *pc as i32;
                    self.add_inst(beq(rs1, rs2, offset));
                } else {
                    return Err(ParseError::UndefinedLabel(label));
                }
            }

            "bne" => {
                if operands.len() < 3 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rs1 = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs2 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                let label = operands[2].to_string();
                if let Some(&target) = self.labels.get(&label) {
                    let offset = target as i32 - *pc as i32;
                    self.add_inst(bne(rs1, rs2, offset));
                } else {
                    return Err(ParseError::UndefinedLabel(label));
                }
            }

            "beqz" => {
                // beqz rs, label -> beq rs, x0, label
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rs1 = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let label = operands[1].to_string();
                if let Some(&target) = self.labels.get(&label) {
                    let offset = target as i32 - *pc as i32;
                    self.add_inst(beq(rs1, 0, offset));
                } else {
                    return Err(ParseError::UndefinedLabel(label));
                }
            }

            // 跳转指令
            "j" => {
                // j label -> jal x0, label
                if operands.is_empty() {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let label = operands[0].to_string();
                if let Some(&target) = self.labels.get(&label) {
                    let offset = target as i32 - *pc as i32;
                    self.add_inst(jal(0, offset));
                } else {
                    return Err(ParseError::UndefinedLabel(label));
                }
            }

            "jal" => {
                if operands.is_empty() {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                if operands.len() == 1 {
                    // jal label -> jal ra, label
                    let target = operands[0].to_string();
                    if let Some(&addr) = self.labels.get(&target) {
                        let offset = addr as i32 - *pc as i32;
                        self.add_inst(jal(1, offset));
                    } else if let Ok(imm) = target.parse::<i32>() {
                        self.add_inst(jal(1, imm));
                    } else {
                        return Err(ParseError::UndefinedLabel(target));
                    }
                } else {
                    // jal rd, label
                    let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                    let target = operands[1].to_string();
                    if let Some(&addr) = self.labels.get(&target) {
                        let offset = addr as i32 - *pc as i32;
                        self.add_inst(jal(rd, offset));
                    } else if let Ok(imm) = target.parse::<i32>() {
                        self.add_inst(jal(rd, imm));
                    } else {
                        return Err(ParseError::UndefinedLabel(target));
                    }
                }
            }

            "jalr" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let addr_part = &operands[1];
                let (offset, base_reg) = Self::parse_mem_operand(addr_part)?;
                self.add_inst(jalr(rd, base_reg, offset));
            }

            "jr" => {
                // jr rs -> jalr x0, rs, 0
                let rs1 = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                self.add_inst(jalr(0, rs1, 0));
            }

            "ret" => {
                // ret -> jalr x0, ra, 0
                self.add_inst(jalr(0, 1, 0));
            }

            "call" => {
                // call label -> jal ra, label
                if operands.is_empty() {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let label = operands[0].to_string();
                if let Some(&target) = self.labels.get(&label) {
                    let offset = target as i32 - *pc as i32;
                    self.add_inst(jal(1, offset));
                } else {
                    return Err(ParseError::UndefinedLabel(label));
                }
            }

            // MV (伪指令)
            "mv" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs1 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                self.add_inst(addi(rd, rs1, 0));
            }

            "neg" => {
                // neg rd, rs -> sub rd, x0, rs
                let rd = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let rs2 = parse_reg(&operands[1]).ok_or_else(|| ParseError::InvalidOperand(operands[1].to_string()))?;
                self.add_inst(sub(rd, 0, rs2));
            }

            // 存储指令
            "sb" => {
                if operands.len() < 2 {
                    return Err(ParseError::InvalidOperand(line.to_string()));
                }
                let rs2 = parse_reg(&operands[0]).ok_or_else(|| ParseError::InvalidOperand(operands[0].to_string()))?;
                let addr_part = &operands[1];
                let (offset, base_reg) = Self::parse_mem_operand(addr_part)?;
                self.add_inst(sb(rs2, base_reg, offset));
            }

            // 系统调用
            "ecall" => {
                self.add_inst(ecall());
            }

            "ebreak" => {
                self.add_inst(ebreak());
            }

            // 注释或空行
            "" | "nop" => {
                self.add_inst(0x13); // addi x0, x0, 0
            }

            _ => {
                return Err(ParseError::UnknownInstruction(op));
            }
        }

        *pc += 4;
        Ok(())
    }

    /// 解析内存操作数 offset(base)
    fn parse_mem_operand(s: &str) -> Result<(i32, usize), ParseError> {
        let s = s.trim();
        if let Some(paren_pos) = s.find('(') {
            let offset_str = &s[..paren_pos];
            let base_str = &s[paren_pos + 1..];
            let base_str = base_str.trim_end_matches(')');
            let offset = if offset_str.is_empty() {
                0
            } else {
                parse_imm(offset_str).ok_or_else(|| ParseError::InvalidOperand(s.to_string()))?
            };
            let base = parse_reg(base_str).ok_or_else(|| ParseError::InvalidOperand(base_str.to_string()))?;
            Ok((offset, base))
        } else {
            // 只有偏移量，没有基址寄存器
            Err(ParseError::InvalidOperand(s.to_string()))
        }
    }

    /// 添加数据到代码末尾
    fn add_data(&mut self) {
        // 计算代码结束地址
        let code_end = self.code_start + self.code.len() as u64;
        // 对齐到 8 字节
        let data_offset = ((code_end + 7) & !7) - self.code_start;

        // 填充对齐
        while self.code.len() < data_offset as usize {
            self.code.push(0);
        }

        // 添加所有数据
        for (_, data) in &self.data {
            self.code.extend_from_slice(data);
            // 对齐到 8 字节
            while self.code.len() % 8 != 0 {
                self.code.push(0);
            }
        }
    }

    /// 汇编源文件
    pub fn assemble(source: &str, code_start: u64, data_start: u64) -> Result<Vec<u8>, ParseError> {
        let mut asm = Self::new(code_start, data_start);

        // 第一遍：收集标签
        asm.pass1(source);

        // 第二遍：生成代码
        asm.pass2(source)?;

        // 第三遍：添加数据
        asm.pass3(source);

        // 调试：打印程序内容
        eprintln!("[assemble] 程序大小: {} 字节", asm.code.len());
        eprintln!("[assemble] 前 32 字节: {:02x?}", &asm.code[..32.min(asm.code.len())]);
        if asm.code.len() > 0x2000 {
            eprintln!("[assemble] 0x2000 处 (offset {}): {:02x?}", 0x2000, &asm.code[0x2000..0x2000+20.min(asm.code.len()-0x2000)]);
        } else {
            eprintln!("[assemble] 程序小于 0x2000 字节，数据在末尾");
        }

        Ok(asm.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lui() {
        let inst = lui(5, 0x80000);
        assert_eq!(inst, 0x800002b7);
    }

    #[test]
    fn test_addi() {
        let inst = addi(10, 0, 1);
        assert_eq!(inst, 0x00100513);
    }

    #[test]
    fn test_ecall() {
        assert_eq!(ecall(), 0x73);
    }
}
