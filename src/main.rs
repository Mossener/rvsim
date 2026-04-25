//! RISC-V64 模拟器 + 最小系统
//!
//! 支持加载 .s 汇编文件或 .riscv 机器码文件

mod cpu;
mod asm;

use cpu::Cpu;
use std::env;
use std::fs;
use std::path::Path;

const CODE_START: u64 = 0x8000_0000;
const DATA_START: u64 = 0x8000_2000;

fn main() {
    println!("=================================================");
    println!("           RISC-V64 模拟器 v0.2");
    println!("=================================================\n");

    // 获取命令行参数
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("用法: rvos <文件.s|文件.riscv>");
        eprintln!("  .s     - 汇编源文件");
        eprintln!("  .riscv - 机器码文件");
        std::process::exit(1);
    }

    let filename = &args[1];
    let path = Path::new(filename);

    if !path.exists() {
        eprintln!("错误: 文件 '{}' 不存在", filename);
        std::process::exit(1);
    }

    // 根据文件扩展名决定处理方式
    let program: Vec<u8> = match path.extension().and_then(|s| s.to_str()) {
        Some("s") | Some("asm") => {
            // 汇编文件 -> 编译
            let source = match fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("错误: 无法读取文件: {}", e);
                    std::process::exit(1);
                }
            };
            println!("汇编文件: {}", filename);
            match asm::Assembler::assemble(&source, CODE_START, DATA_START) {
                Ok(code) => code,
                Err(e) => {
                    eprintln!("汇编错误: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("riscv") | Some("bin") => {
            // 机器码文件 -> 直接加载
            println!("机器码文件: {}", filename);
            match fs::read(path) {
                Ok(data) => data,
                Err(e) => {
                    eprintln!("错误: 无法读取文件: {}", e);
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("错误: 不支持的文件类型 '{}'", path.display());
            eprintln!("支持: .s (汇编), .riscv (机器码)");
            std::process::exit(1);
        }
    };

    let mut cpu = Cpu::new();

    println!("初始状态:");
    println!("  PC: 0x{:016x}", cpu.pc);
    println!();

    println!("加载程序到 0x{:016x}", CODE_START);
    println!("程序大小: {} 字节\n", program.len());

    cpu.load_program(&program, CODE_START);

    // 反汇编显示
    println!("程序 (反汇编):");
    let mut addr = CODE_START;
    for chunk in program.chunks(4) {
        if chunk.len() == 4 {
            let opcode = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            if let Ok(inst) = cpu::instructions::Instruction::decode(opcode) {
                println!("  0x{:08x}:  {:08x}  {}", addr, opcode, inst);
            }
        }
        addr += 4;
    }
    println!();

    // 执行程序
    println!("执行中...\n");
    let mut count = 0;
    let max_instructions = 100000;

    while cpu.running && count < max_instructions {
        match cpu.step() {
            Ok(_) => count += 1,
            Err(e) => {
                println!("错误: {}", e);
                break;
            }
        }
    }

    println!("\n执行完成!");
    println!("执行指令数: {}", count);
    println!("\n最终寄存器状态:");
    println!("  x0  (zero): {}", cpu.regs.get(0));
    println!("  x10 (a0):   {}", cpu.regs.get(10));
    println!("  x11 (a1):   {}", cpu.regs.get(11));
    println!("  x12 (a2):   {}", cpu.regs.get(12));
    println!("  x17 (a7):   {}", cpu.regs.get(17));
}
