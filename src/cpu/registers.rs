//! RISC-V64 寄存器定义

/// 寄存器名称
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reg {
    Zero, // x0 - 永远为 0
    Ra,   // x1 - 返回地址
    Sp,   // x2 - 栈指针
    Gp,   // x3 - 全局指针
    Tp,   // x4 - 线程指针
    T0, T1, T2,     // x5-x7 - 临时寄存器
    S0,   // x8 - 保存寄存器 / 帧指针
    S1,   // x9
    A0, A1, A2, A3, A4, A5, A6, A7,  // x10-x17 - 函数参数
    S2, S3, S4, S5, S6, S7, S8, S9, S10, S11, // x18-x27
    T3, T4, T5, T6, // x28-x31 - 临时寄存器
}

impl Reg {
    pub fn index(&self) -> usize {
        *self as usize
    }
}

impl From<usize> for Reg {
    fn from(i: usize) -> Self {
        match i {
            0 => Reg::Zero,
            1 => Reg::Ra,
            2 => Reg::Sp,
            3 => Reg::Gp,
            4 => Reg::Tp,
            5 => Reg::T0,
            6 => Reg::T1,
            7 => Reg::T2,
            8 => Reg::S0,
            9 => Reg::S1,
            10 => Reg::A0,
            11 => Reg::A1,
            12 => Reg::A2,
            13 => Reg::A3,
            14 => Reg::A4,
            15 => Reg::A5,
            16 => Reg::A6,
            17 => Reg::A7,
            18 => Reg::S2,
            19 => Reg::S3,
            20 => Reg::S4,
            21 => Reg::S5,
            22 => Reg::S6,
            23 => Reg::S7,
            24 => Reg::S8,
            25 => Reg::S9,
            26 => Reg::S10,
            27 => Reg::S11,
            28 => Reg::T3,
            29 => Reg::T4,
            30 => Reg::T5,
            31 => Reg::T6,
            _ => panic!("Invalid register index: {}", i),
        }
    }
}

/// 寄存器文件
#[derive(Debug, Clone)]
pub struct Registers {
    /// 32 个通用寄存器
    regs: [u64; 32],
}

impl Registers {
    pub fn new() -> Self {
        Self {
            regs: [0; 32],
        }
    }

    /// 获取寄存器值
    pub fn get(&self, idx: usize) -> u64 {
        self.regs[idx]
    }

    /// 设置寄存器值 (x0 永远为 0)
    pub fn set(&mut self, idx: usize, value: u64) {
        if idx != 0 {
            self.regs[idx] = value;
        }
    }

    /// 获取寄存器名称
    pub fn name(idx: usize) -> &'static str {
        match idx {
            0 => "zero",
            1 => "ra",
            2 => "sp",
            3 => "gp",
            4 => "tp",
            5 => "t0",
            6 => "t1",
            7 => "t2",
            8 => "s0/fp",
            9 => "s1",
            10 => "a0",
            11 => "a1",
            12 => "a2",
            13 => "a3",
            14 => "a4",
            15 => "a5",
            16 => "a6",
            17 => "a7",
            18 => "s2",
            19 => "s3",
            20 => "s4",
            21 => "s5",
            22 => "s6",
            23 => "s7",
            24 => "s8",
            25 => "s9",
            26 => "s10",
            27 => "s11",
            28 => "t3",
            29 => "t4",
            30 => "t5",
            31 => "t6",
            _ => "???",
        }
    }
}

impl Default for Registers {
    fn default() -> Self {
        Self::new()
    }
}
