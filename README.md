# RISC-V64 模拟器

一个简单的 RISC-V64 指令集模拟器，使用 Rust 编写。

## 功能特性

- 支持加载和执行 RISC-V 汇编文件 (.s)
- 内置汇编器，支持基本指令和伪指令
- 支持系统调用 (sys_write, sys_read, sys_exit)
- 内存视图和寄存器状态输出
- 指令反汇编

## 支持的指令

### 整数运算
`add`, `sub`, `mul`, `div`, `rem`, `addi`

### 逻辑运算
`and`, `or`, `xor`, `andi`, `ori`, `xori`

### 移位
`slli`, `srli`

### 比较
`slt`

### 内存访问
`ld`, `sd`, `lw`, `sw`, `lb`, `lbu`, `sb`

### 控制流
`beq`, `bne`, `jal`, `jalr`

### 高位加载
`lui`, `auipc`

### 系统调用
`ecall`

### 伪指令
`li`, `la`, `mv`, `j`

## 编译运行

```bash
# 编译
cargo build

# 运行示例程序
cargo run hello.s
cargo run shell.s
```

## 汇编程序格式

```asm
.section .data
msg: .asciz "Hello, World!\n"

.section .text
.globl _start
_start:
    la t0, msg
    li a0, 1      # stdout
    mv a1, t0
    li a2, 14     # 字符串长度
    li a7, 64     # sys_write
    ecall

    li a7, 93     # sys_exit
    li a0, 0
    ecall
```

## 系统调用

| a7  | 系统调用 | a0 | a1 | a2 | 返回值 |
|-----|---------|----|----|----|--------|
| 64  | sys_write | fd | buf | count | 写入字节数 |
| 63  | sys_read | fd | buf | count | 读取字节数 |
| 93  | sys_exit | code | - | - | - |

## 项目结构

```
rvos/
├── src/
│   ├── main.rs          # 主程序入口
│   ├── asm.rs           # 汇编器
│   ├── cpu/
│   │   ├── mod.rs       # CPU 实现
│   │   ├── memory.rs    # 内存管理
│   │   ├── registers.rs # 寄存器
│   │   └── instructions.rs # 指令解码
├── hello.s              # Hello World 示例
├── shell.s              # 循环 Shell 示例
├── Cargo.toml
└── README.md
```

## License

MIT
