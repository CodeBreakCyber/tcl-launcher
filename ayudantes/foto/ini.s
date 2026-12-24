.set noreorder
.globl __start
__start: move $31,$0
 bal 1f
 nop
1: .cpload $31
 move $16,$29
 li $8,-8
 and $29,$29,$8
 addiu $29,$29,-32
 sw $16,24($29)
 sw $2,20($29)
 sw $0,16($29)
 la $4,main
 lw $5,0($16)
 addiu $6,$16,4
 move $7,$0
 la $25,__libc_start_main
 jalr $25
 nop
 break
