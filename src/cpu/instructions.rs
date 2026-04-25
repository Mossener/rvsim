//! RISC-V64 指令解码

/// RISC-V64 指令
#[derive(Debug, Clone)]
pub enum Instruction {
    // === 整数运算 ===
    Add { rd: usize, rs1: usize, rs2: usize },
    Addi { rd: usize, rs1: usize, imm: i32 },
    Sub { rd: usize, rs1: usize, rs2: usize },
    
    // === 逻辑运算 ===
    And { rd: usize, rs1: usize, rs2: usize },
    Andi { rd: usize, rs1: usize, imm: i32 },
    Or { rd: usize, rs1: usize, rs2: usize },
    Ori { rd: usize, rs1: usize, imm: i32 },
    Xor { rd: usize, rs1: usize, rs2: usize },
    Xori { rd: usize, rs1: usize, imm: i32 },

    // === 移位 ===
    Sll { rd: usize, rs1: usize, rs2: usize },
    Slli { rd: usize, rs1: usize, shamt: u8 },
    Srl { rd: usize, rs1: usize, rs2: usize },
    Srli { rd: usize, rs1: usize, shamt: u8 },
    Sra { rd: usize, rs1: usize, rs2: usize },

    // === 比较 ===
    Slt { rd: usize, rs1: usize, rs2: usize },
    Slti { rd: usize, rs1: usize, imm: i32 },

    // === 乘法/除法 ===
    Mul { rd: usize, rs1: usize, rs2: usize },
    Div { rd: usize, rs1: usize, rs2: usize },
    Rem { rd: usize, rs1: usize, rs2: usize },

    // === 内存访问 ===
    Ld { rd: usize, rs1: usize, imm: i32 },
    Lw { rd: usize, rs1: usize, imm: i32 },
    Lb { rd: usize, rs1: usize, imm: i32 },
    Lbu { rd: usize, rs1: usize, imm: i32 },
    Sd { rs1: usize, rs2: usize, imm: i32 },
    Sw { rs1: usize, rs2: usize, imm: i32 },
    Sb { rs1: usize, rs2: usize, imm: i32 },

    // === 控制流 ===
    Beq { rs1: usize, rs2: usize, imm: i32 },
    Bne { rs1: usize, rs2: usize, imm: i32 },
    Jal { rd: usize, imm: i32 },
    Jalr { rd: usize, rs1: usize, imm: i32 },

    // === 高位立即数 ===
    Auipc { rd: usize, imm: u32 },
    Lui { rd: usize, imm: u32 },

    // === 系统 ===
    Ecall,
    Ebreak,
    Fence { pred: u8, succ: u8 },
}

impl Instruction {
    /// 解码指令
    pub fn decode(opcode: u32) -> Result<Self, String> {
        let funct3 = (opcode >> 12) & 0x7;
        let funct7 = (opcode >> 25) & 0x7F;
        let rd = ((opcode >> 7) & 0x1F) as usize;
        let rs1 = ((opcode >> 15) & 0x1F) as usize;
        let rs2 = ((opcode >> 20) & 0x1F) as usize;
        let imm_i = ((opcode >> 20) as i32);

        Ok(match opcode & 0x7F {
            // R 型
            0x33 => match (funct3, funct7) {
                (0, 0) => Instruction::Add { rd, rs1, rs2 },
                (0, 0x20) => Instruction::Sub { rd, rs1, rs2 },
                (1, 0) => Instruction::Sll { rd, rs1, rs2 },
                (2, 0) => Instruction::Slt { rd, rs1, rs2 },
                (4, 0) => Instruction::Xor { rd, rs1, rs2 },
                (5, 0) => Instruction::Srl { rd, rs1, rs2 },
                (5, 0x20) => Instruction::Sra { rd, rs1, rs2 },
                (6, 0) => Instruction::Or { rd, rs1, rs2 },
                (7, 0) => Instruction::And { rd, rs1, rs2 },
                (0, 1) => Instruction::Mul { rd, rs1, rs2 },
                (4, 1) => Instruction::Div { rd, rs1, rs2 },
                (6, 1) => Instruction::Rem { rd, rs1, rs2 },
                _ => return Err(format!("Unknown R型指令: 0x{:08x}", opcode)),
            }

            // I 型
            0x13 => match funct3 {
                0 => Instruction::Addi { rd, rs1, imm: imm_i },
                1 => Instruction::Slli { rd, rs1, shamt: (imm_i & 0x3F) as u8 },
                2 => Instruction::Slti { rd, rs1, imm: imm_i },
                4 => Instruction::Xori { rd, rs1, imm: imm_i },
                5 => Instruction::Srli { rd, rs1, shamt: (imm_i & 0x3F) as u8 },
                6 => Instruction::Ori { rd, rs1, imm: imm_i },
                7 => Instruction::Andi { rd, rs1, imm: imm_i },
                _ => return Err(format!("Unknown I型指令: 0x{:08x}", opcode)),
            }

            // Load
            0x03 => match funct3 {
                0 => Instruction::Lb { rd, rs1, imm: imm_i },
                1 => Instruction::Lw { rd, rs1, imm: imm_i },
                2 => Instruction::Ld { rd, rs1, imm: imm_i },
                4 => Instruction::Lbu { rd, rs1, imm: imm_i },
                _ => return Err(format!("Unknown Load: 0x{:08x}", opcode)),
            }

            // Store
            0x23 => {
                let imm_s = (((opcode >> 25) as i32) << 4) as i32 
                    | ((opcode >> 7) & 0x1F) as i32;
                match funct3 {
                    0 => Instruction::Sb { rs1, rs2, imm: imm_s },
                    2 => Instruction::Sw { rs1, rs2, imm: imm_s },
                    3 => Instruction::Sd { rs1, rs2, imm: imm_s },
                    _ => return Err(format!("Unknown Store: 0x{:08x}", opcode)),
                }
            }

            // Branch
            0x63 => {
                let imm_b = (((opcode >> 31) as i32) << 12)
                    | (((opcode >> 7) & 1) as i32) << 11
                    | (((opcode >> 25) & 0x3F) as i32) << 5
                    | (((opcode >> 8) & 0xF) as i32) << 1;
                match funct3 {
                    0 => Instruction::Beq { rs1, rs2, imm: imm_b },
                    1 => Instruction::Bne { rs1, rs2, imm: imm_b },
                    _ => return Err(format!("Unknown Branch: 0x{:08x}", opcode)),
                }
            }

            // JAL
            0x6F => {
                let upper = opcode >> 12;
                
                // 解码 JAL 立即数格式: imm[20]|imm[10:1]|imm[11]|imm[19:12]
                // upper = [imm[20]:1][imm[19:12]:8][imm[11]:1][imm[10:1]:10]
                let imm20 = ((upper >> 19) & 1) as u32;
                let imm19_12 = ((upper >> 12) & 0xFF) as u32;
                let imm11 = ((upper >> 11) & 1) as u32;
                let imm10_1 = (upper & 0x3FF) as u32;
                
                // 重建 21 位立即数
                let imm_21 = (imm20 << 20) | (imm19_12 << 12) | (imm11 << 11) | (imm10_1 << 1);
                
                // 符号扩展到 32 位
                let imm_j = if (imm_21 >> 20) & 1 == 1 {
                    (imm_21 as i32) | -2097152 // 0xFFE00000 as i32
                } else {
                    imm_21 as i32
                };
                Instruction::Jal { rd, imm: imm_j }
            }

            // JALR
            0x67 => Instruction::Jalr { rd, rs1, imm: imm_i },

            // AUIPC
            0x17 => {
                let imm = (opcode & 0xFFFFF000) >> 12;
                Instruction::Auipc { rd, imm }
            }

            // LUI
            0x37 => {
                let imm = (opcode & 0xFFFFF000) >> 12;
                Instruction::Lui { rd, imm }
            }

            // 系统
            0x73 => match (funct3, opcode >> 20) {
                (0, 0) => Instruction::Ecall,
                (0, 1) => Instruction::Ebreak,
                (1, 0) => Instruction::Fence { pred: 0, succ: 0 },
                _ => return Err(format!("Unknown System: 0x{:08x}", opcode)),
            }

            _ => return Err(format!("Unknown opcode: 0x{:08x}", opcode)),
        })
    }
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Add { rd, rs1, rs2 } => write!(f, "ADD x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Addi { rd, rs1, imm } => write!(f, "ADDI x{}, x{}, {}", rd, rs1, imm),
            Instruction::Sub { rd, rs1, rs2 } => write!(f, "SUB x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::And { rd, rs1, rs2 } => write!(f, "AND x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Andi { rd, rs1, imm } => write!(f, "ANDI x{}, x{}, {}", rd, rs1, imm),
            Instruction::Or { rd, rs1, rs2 } => write!(f, "OR x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Ori { rd, rs1, imm } => write!(f, "ORI x{}, x{}, {}", rd, rs1, imm),
            Instruction::Xor { rd, rs1, rs2 } => write!(f, "XOR x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Xori { rd, rs1, imm } => write!(f, "XORI x{}, x{}, {}", rd, rs1, imm),
            Instruction::Sll { rd, rs1, rs2 } => write!(f, "SLL x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Slli { rd, rs1, shamt } => write!(f, "SLLI x{}, x{}, {}", rd, rs1, shamt),
            Instruction::Srl { rd, rs1, rs2 } => write!(f, "SRL x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Srli { rd, rs1, shamt } => write!(f, "SRLI x{}, x{}, {}", rd, rs1, shamt),
            Instruction::Sra { rd, rs1, rs2 } => write!(f, "SRA x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Slt { rd, rs1, rs2 } => write!(f, "SLT x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Slti { rd, rs1, imm } => write!(f, "SLTI x{}, x{}, {}", rd, rs1, imm),
            Instruction::Mul { rd, rs1, rs2 } => write!(f, "MUL x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Div { rd, rs1, rs2 } => write!(f, "DIV x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Rem { rd, rs1, rs2 } => write!(f, "REM x{}, x{}, x{}", rd, rs1, rs2),
            Instruction::Ld { rd, rs1, imm } => write!(f, "LD x{}, {}(x{})", rd, imm, rs1),
            Instruction::Lw { rd, rs1, imm } => write!(f, "LW x{}, {}(x{})", rd, imm, rs1),
            Instruction::Lb { rd, rs1, imm } => write!(f, "LB x{}, {}(x{})", rd, imm, rs1),
            Instruction::Lbu { rd, rs1, imm } => write!(f, "LBU x{}, {}(x{})", rd, imm, rs1),
            Instruction::Sd { rs1, rs2, imm } => write!(f, "SD x{}, {}(x{})", rs2, imm, rs1),
            Instruction::Sw { rs1, rs2, imm } => write!(f, "SW x{}, {}(x{})", rs2, imm, rs1),
            Instruction::Sb { rs1, rs2, imm } => write!(f, "SB x{}, {}(x{})", rs2, imm, rs1),
            Instruction::Beq { rs1, rs2, imm } => write!(f, "BEQ x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Bne { rs1, rs2, imm } => write!(f, "BNE x{}, x{}, {}", rs1, rs2, imm),
            Instruction::Jal { rd, imm } => write!(f, "JAL x{}, {}", rd, imm),
            Instruction::Jalr { rd, rs1, imm } => write!(f, "JALR x{}, {}(x{})", rd, imm, rs1),
            Instruction::Auipc { rd, imm } => write!(f, "AUIPC x{}, 0x{:x}", rd, imm),
            Instruction::Lui { rd, imm } => write!(f, "LUI x{}, 0x{:x}", rd, imm),
            Instruction::Ecall => write!(f, "ECALL"),
            Instruction::Ebreak => write!(f, "EBREAK"),
            Instruction::Fence { .. } => write!(f, "FENCE"),
        }
    }
}
