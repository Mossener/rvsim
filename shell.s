# 简单循环 Shell

.section .data
msg: .asciz "OK\n"

.section .text
.globl _start
_start:
    la t0, msg
    li a0, 1
    mv a1, t0
    li a2, 3
    li a7, 64
    ecall

    j _start
