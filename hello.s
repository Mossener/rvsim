# Hello World 程序
.section .data
msg: .asciz "Hello, World!\n"

.section .text
.globl _start
_start:
    la t0, msg      # t0 = 消息地址
    li a0, 1        # stdout
    mv a1, t0       # a1 = 消息地址
    li a2, 14       # 长度
    li a7, 64       # sys_write
    ecall

    li a7, 93       # sys_exit
    li a0, 0        # 返回值
    ecall
