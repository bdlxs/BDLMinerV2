.section .text.bdl_salsa8_xtensa,"ax"
.align 4
.global bdl_salsa8_xtensa
.type bdl_salsa8_xtensa, @function
bdl_salsa8_xtensa:
    entry a1, 64

    # Save original block pointer
    s32i a2, a1, 32
    l32i a3, a2, 4
    l32i a4, a2, 8
    l32i a5, a2, 12
    l32i a6, a2, 16
    l32i a7, a2, 24
    l32i a8, a2, 28
    l32i a9, a2, 32
    l32i a10, a2, 36
    l32i a11, a2, 44
    l32i a12, a2, 48
    l32i a13, a2, 52
    l32i a14, a2, 56
    l32i a15, a2, 0
    s32i a15, a1, 16
    l32i a15, a2, 20
    s32i a15, a1, 20
    l32i a15, a2, 40
    s32i a15, a1, 24
    l32i a15, a2, 60
    s32i a15, a1, 28

    movi a15, 4
    s32i a15, a1, 36
.Lbdl_salsa8_round:
    # V14: keep central diagonals in registers
    s32i a4, a1, 40
    l32i a2, a1, 16
    l32i a15, a1, 20
    ssai 25
    add a4, a2, a12
    src a4, a4, a4
    xor a6, a6, a4
    add a4, a15, a3
    src a4, a4, a4
    xor a10, a10, a4
    ssai 23
    add a4, a6, a2
    src a4, a4, a4
    xor a9, a9, a4
    add a4, a10, a15
    src a4, a4, a4
    xor a13, a13, a4
    ssai 19
    add a4, a9, a6
    src a4, a4, a4
    xor a12, a12, a4
    add a4, a13, a10
    src a4, a4, a4
    xor a3, a3, a4
    ssai 14
    add a4, a12, a9
    src a4, a4, a4
    xor a2, a2, a4
    add a4, a3, a13
    src a4, a4, a4
    xor a15, a15, a4
    s32i a2, a1, 16
    s32i a15, a1, 20
    l32i a4, a1, 40
    s32i a3, a1, 40
    l32i a2, a1, 24
    l32i a15, a1, 28
    ssai 25
    add a3, a2, a7
    src a3, a3, a3
    xor a14, a14, a3
    add a3, a15, a11
    src a3, a3, a3
    xor a5, a5, a3
    ssai 23
    add a3, a14, a2
    src a3, a3, a3
    xor a4, a4, a3
    add a3, a5, a15
    src a3, a3, a3
    xor a8, a8, a3
    ssai 19
    add a3, a4, a14
    src a3, a3, a3
    xor a7, a7, a3
    add a3, a8, a5
    src a3, a3, a3
    xor a11, a11, a3
    ssai 14
    add a3, a7, a4
    src a3, a3, a3
    xor a2, a2, a3
    add a3, a11, a8
    src a3, a3, a3
    xor a15, a15, a3
    ssai 25
    add a3, a2, a10
    src a3, a3, a3
    xor a11, a11, a3
    add a3, a15, a14
    src a3, a3, a3
    xor a12, a12, a3
    ssai 23
    add a3, a11, a2
    src a3, a3, a3
    xor a9, a9, a3
    add a3, a12, a15
    src a3, a3, a3
    xor a13, a13, a3
    ssai 19
    add a3, a9, a11
    src a3, a3, a3
    xor a10, a10, a3
    add a3, a13, a12
    src a3, a3, a3
    xor a14, a14, a3
    ssai 14
    add a3, a10, a9
    src a3, a3, a3
    xor a2, a2, a3
    add a3, a14, a13
    src a3, a3, a3
    xor a15, a15, a3
    s32i a2, a1, 24
    s32i a15, a1, 28
    l32i a3, a1, 40
    s32i a9, a1, 40
    l32i a2, a1, 16
    l32i a15, a1, 20
    ssai 25
    add a9, a2, a5
    src a9, a9, a9
    xor a3, a3, a9
    add a9, a15, a6
    src a9, a9, a9
    xor a7, a7, a9
    ssai 23
    add a9, a3, a2
    src a9, a9, a9
    xor a4, a4, a9
    add a9, a7, a15
    src a9, a9, a9
    xor a8, a8, a9
    ssai 19
    add a9, a4, a3
    src a9, a9, a9
    xor a5, a5, a9
    add a9, a8, a7
    src a9, a9, a9
    xor a6, a6, a9
    ssai 14
    add a9, a5, a4
    src a9, a9, a9
    xor a2, a2, a9
    add a9, a6, a8
    src a9, a9, a9
    xor a15, a15, a9
    s32i a2, a1, 16
    s32i a15, a1, 20
    l32i a9, a1, 40

    l32i a15, a1, 36
    addi a15, a15, -1
    s32i a15, a1, 36
    bnez a15, .Lbdl_salsa8_round

    # Restore original block pointer
    l32i a2, a1, 32

    # Feed-forward resident words
    l32i a15, a2, 4
    add a3, a3, a15
    s32i a3, a2, 4
    l32i a15, a2, 8
    add a4, a4, a15
    s32i a4, a2, 8
    l32i a15, a2, 12
    add a5, a5, a15
    s32i a5, a2, 12
    l32i a15, a2, 16
    add a6, a6, a15
    s32i a6, a2, 16
    l32i a15, a2, 24
    add a7, a7, a15
    s32i a7, a2, 24
    l32i a15, a2, 28
    add a8, a8, a15
    s32i a8, a2, 28
    l32i a15, a2, 32
    add a9, a9, a15
    s32i a9, a2, 32
    l32i a15, a2, 36
    add a10, a10, a15
    s32i a10, a2, 36
    l32i a15, a2, 44
    add a11, a11, a15
    s32i a11, a2, 44
    l32i a15, a2, 48
    add a12, a12, a15
    s32i a12, a2, 48
    l32i a15, a2, 52
    add a13, a13, a15
    s32i a13, a2, 52
    l32i a15, a2, 56
    add a14, a14, a15
    s32i a14, a2, 56
    # Feed-forward diagonal words
    l32i a3, a1, 16
    l32i a15, a2, 0
    add a3, a3, a15
    s32i a3, a2, 0
    l32i a3, a1, 20
    l32i a15, a2, 20
    add a3, a3, a15
    s32i a3, a2, 20
    l32i a3, a1, 24
    l32i a15, a2, 40
    add a3, a3, a15
    s32i a3, a2, 40
    l32i a3, a1, 28
    l32i a15, a2, 60
    add a3, a3, a15
    s32i a3, a2, 60
    retw.n
.size bdl_salsa8_xtensa, .-bdl_salsa8_xtensa

.section .text.bdl_blockmix_xtensa,"ax"
.align 4
.global bdl_blockmix_xtensa
.type bdl_blockmix_xtensa, @function
bdl_blockmix_xtensa:
    entry a1, 64

    s32i a2, a1, 16

    # Y0 = Salsa8(B0 XOR B1)
    mov a10, a2
    addi a11, a2, 64
    call8 bdl_salsa8_xor_xtensa

    # Y1 = Salsa8(B1 XOR Y0)
    l32i a2, a1, 16
    addi a10, a2, 64
    mov a11, a2
    call8 bdl_salsa8_xor_xtensa

    retw.n
.size bdl_blockmix_xtensa, .-bdl_blockmix_xtensa

.section .text.bdl_salsa8_xor_xtensa,"ax"
.align 4
.global bdl_salsa8_xor_xtensa
.type bdl_salsa8_xor_xtensa, @function
bdl_salsa8_xor_xtensa:
    entry a1, 64

    # Preserve destination pointer
    s32i a2, a1, 32

    # Keep source pointer in a14
    mov a14, a3

    # Initialize diagonal words first
    l32i a3, a2, 0
    l32i a15, a14, 0
    xor a3, a3, a15
    s32i a3, a2, 0
    s32i a3, a1, 16
    l32i a3, a2, 20
    l32i a15, a14, 20
    xor a3, a3, a15
    s32i a3, a2, 20
    s32i a3, a1, 20
    l32i a3, a2, 40
    l32i a15, a14, 40
    xor a3, a3, a15
    s32i a3, a2, 40
    s32i a3, a1, 24
    l32i a3, a2, 60
    l32i a15, a14, 60
    xor a3, a3, a15
    s32i a3, a2, 60
    s32i a3, a1, 28

    # Initialize resident registers
    l32i a15, a14, 4
    l32i a3, a2, 4
    xor a3, a3, a15
    s32i a3, a2, 4
    l32i a15, a14, 8
    l32i a4, a2, 8
    xor a4, a4, a15
    s32i a4, a2, 8
    l32i a15, a14, 12
    l32i a5, a2, 12
    xor a5, a5, a15
    s32i a5, a2, 12
    l32i a15, a14, 16
    l32i a6, a2, 16
    xor a6, a6, a15
    s32i a6, a2, 16
    l32i a15, a14, 24
    l32i a7, a2, 24
    xor a7, a7, a15
    s32i a7, a2, 24
    l32i a15, a14, 28
    l32i a8, a2, 28
    xor a8, a8, a15
    s32i a8, a2, 28
    l32i a15, a14, 32
    l32i a9, a2, 32
    xor a9, a9, a15
    s32i a9, a2, 32
    l32i a15, a14, 36
    l32i a10, a2, 36
    xor a10, a10, a15
    s32i a10, a2, 36
    l32i a15, a14, 44
    l32i a11, a2, 44
    xor a11, a11, a15
    s32i a11, a2, 44
    l32i a15, a14, 48
    l32i a12, a2, 48
    xor a12, a12, a15
    s32i a12, a2, 48
    l32i a15, a14, 52
    l32i a13, a2, 52
    xor a13, a13, a15
    s32i a13, a2, 52

    # Load a14 last
    l32i a15, a14, 56
    l32i a14, a2, 56
    xor a14, a14, a15
    s32i a14, a2, 56

    movi a15, 4
    s32i a15, a1, 36
.Lbdl_salsa8_xor_round:
    # V14: keep central diagonals in registers
    s32i a4, a1, 40
    l32i a2, a1, 16
    l32i a15, a1, 20
    ssai 25
    add a4, a2, a12
    src a4, a4, a4
    xor a6, a6, a4
    add a4, a15, a3
    src a4, a4, a4
    xor a10, a10, a4
    ssai 23
    add a4, a6, a2
    src a4, a4, a4
    xor a9, a9, a4
    add a4, a10, a15
    src a4, a4, a4
    xor a13, a13, a4
    ssai 19
    add a4, a9, a6
    src a4, a4, a4
    xor a12, a12, a4
    add a4, a13, a10
    src a4, a4, a4
    xor a3, a3, a4
    ssai 14
    add a4, a12, a9
    src a4, a4, a4
    xor a2, a2, a4
    add a4, a3, a13
    src a4, a4, a4
    xor a15, a15, a4
    s32i a2, a1, 16
    s32i a15, a1, 20
    l32i a4, a1, 40
    s32i a3, a1, 40
    l32i a2, a1, 24
    l32i a15, a1, 28
    ssai 25
    add a3, a2, a7
    src a3, a3, a3
    xor a14, a14, a3
    add a3, a15, a11
    src a3, a3, a3
    xor a5, a5, a3
    ssai 23
    add a3, a14, a2
    src a3, a3, a3
    xor a4, a4, a3
    add a3, a5, a15
    src a3, a3, a3
    xor a8, a8, a3
    ssai 19
    add a3, a4, a14
    src a3, a3, a3
    xor a7, a7, a3
    add a3, a8, a5
    src a3, a3, a3
    xor a11, a11, a3
    ssai 14
    add a3, a7, a4
    src a3, a3, a3
    xor a2, a2, a3
    add a3, a11, a8
    src a3, a3, a3
    xor a15, a15, a3
    ssai 25
    add a3, a2, a10
    src a3, a3, a3
    xor a11, a11, a3
    add a3, a15, a14
    src a3, a3, a3
    xor a12, a12, a3
    ssai 23
    add a3, a11, a2
    src a3, a3, a3
    xor a9, a9, a3
    add a3, a12, a15
    src a3, a3, a3
    xor a13, a13, a3
    ssai 19
    add a3, a9, a11
    src a3, a3, a3
    xor a10, a10, a3
    add a3, a13, a12
    src a3, a3, a3
    xor a14, a14, a3
    ssai 14
    add a3, a10, a9
    src a3, a3, a3
    xor a2, a2, a3
    add a3, a14, a13
    src a3, a3, a3
    xor a15, a15, a3
    s32i a2, a1, 24
    s32i a15, a1, 28
    l32i a3, a1, 40
    s32i a9, a1, 40
    l32i a2, a1, 16
    l32i a15, a1, 20
    ssai 25
    add a9, a2, a5
    src a9, a9, a9
    xor a3, a3, a9
    add a9, a15, a6
    src a9, a9, a9
    xor a7, a7, a9
    ssai 23
    add a9, a3, a2
    src a9, a9, a9
    xor a4, a4, a9
    add a9, a7, a15
    src a9, a9, a9
    xor a8, a8, a9
    ssai 19
    add a9, a4, a3
    src a9, a9, a9
    xor a5, a5, a9
    add a9, a8, a7
    src a9, a9, a9
    xor a6, a6, a9
    ssai 14
    add a9, a5, a4
    src a9, a9, a9
    xor a2, a2, a9
    add a9, a6, a8
    src a9, a9, a9
    xor a15, a15, a9
    s32i a2, a1, 16
    s32i a15, a1, 20
    l32i a9, a1, 40

    l32i a15, a1, 36
    addi a15, a15, -1
    s32i a15, a1, 36
    bnez a15, .Lbdl_salsa8_xor_round

    # Restore original block pointer
    l32i a2, a1, 32

    # Feed-forward resident words
    l32i a15, a2, 4
    add a3, a3, a15
    s32i a3, a2, 4
    l32i a15, a2, 8
    add a4, a4, a15
    s32i a4, a2, 8
    l32i a15, a2, 12
    add a5, a5, a15
    s32i a5, a2, 12
    l32i a15, a2, 16
    add a6, a6, a15
    s32i a6, a2, 16
    l32i a15, a2, 24
    add a7, a7, a15
    s32i a7, a2, 24
    l32i a15, a2, 28
    add a8, a8, a15
    s32i a8, a2, 28
    l32i a15, a2, 32
    add a9, a9, a15
    s32i a9, a2, 32
    l32i a15, a2, 36
    add a10, a10, a15
    s32i a10, a2, 36
    l32i a15, a2, 44
    add a11, a11, a15
    s32i a11, a2, 44
    l32i a15, a2, 48
    add a12, a12, a15
    s32i a12, a2, 48
    l32i a15, a2, 52
    add a13, a13, a15
    s32i a13, a2, 52
    l32i a15, a2, 56
    add a14, a14, a15
    s32i a14, a2, 56
    # Feed-forward diagonal words
    l32i a3, a1, 16
    l32i a15, a2, 0
    add a3, a3, a15
    s32i a3, a2, 0
    l32i a3, a1, 20
    l32i a15, a2, 20
    add a3, a3, a15
    s32i a3, a2, 20
    l32i a3, a1, 24
    l32i a15, a2, 40
    add a3, a3, a15
    s32i a3, a2, 40
    l32i a3, a1, 28
    l32i a15, a2, 60
    add a3, a3, a15
    s32i a3, a2, 60
    retw.n
.size bdl_salsa8_xor_xtensa, .-bdl_salsa8_xor_xtensa

.section .text.bdl_romix_random_xtensa,"ax"
.align 4
.global bdl_romix_random_xtensa
.type bdl_romix_random_xtensa, @function
bdl_romix_random_xtensa:
    entry a1, 64

    # a2 = internal working block
    # a3 = read-only scratchpad block
    l32i a4, a3, 0
    l32i a5, a3, 4
    l32i a6, a3, 8
    l32i a7, a3, 12
    l32i a8, a2, 0
    l32i a9, a2, 4
    l32i a10, a2, 8
    l32i a11, a2, 12
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 0
    s32i a9, a2, 4
    s32i a10, a2, 8
    s32i a11, a2, 12

    l32i a4, a3, 16
    l32i a5, a3, 20
    l32i a6, a3, 24
    l32i a7, a3, 28
    l32i a8, a2, 16
    l32i a9, a2, 20
    l32i a10, a2, 24
    l32i a11, a2, 28
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 16
    s32i a9, a2, 20
    s32i a10, a2, 24
    s32i a11, a2, 28

    l32i a4, a3, 32
    l32i a5, a3, 36
    l32i a6, a3, 40
    l32i a7, a3, 44
    l32i a8, a2, 32
    l32i a9, a2, 36
    l32i a10, a2, 40
    l32i a11, a2, 44
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 32
    s32i a9, a2, 36
    s32i a10, a2, 40
    s32i a11, a2, 44

    l32i a4, a3, 48
    l32i a5, a3, 52
    l32i a6, a3, 56
    l32i a7, a3, 60
    l32i a8, a2, 48
    l32i a9, a2, 52
    l32i a10, a2, 56
    l32i a11, a2, 60
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 48
    s32i a9, a2, 52
    s32i a10, a2, 56
    s32i a11, a2, 60

    l32i a4, a3, 64
    l32i a5, a3, 68
    l32i a6, a3, 72
    l32i a7, a3, 76
    l32i a8, a2, 64
    l32i a9, a2, 68
    l32i a10, a2, 72
    l32i a11, a2, 76
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 64
    s32i a9, a2, 68
    s32i a10, a2, 72
    s32i a11, a2, 76

    l32i a4, a3, 80
    l32i a5, a3, 84
    l32i a6, a3, 88
    l32i a7, a3, 92
    l32i a8, a2, 80
    l32i a9, a2, 84
    l32i a10, a2, 88
    l32i a11, a2, 92
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 80
    s32i a9, a2, 84
    s32i a10, a2, 88
    s32i a11, a2, 92

    l32i a4, a3, 96
    l32i a5, a3, 100
    l32i a6, a3, 104
    l32i a7, a3, 108
    l32i a8, a2, 96
    l32i a9, a2, 100
    l32i a10, a2, 104
    l32i a11, a2, 108
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 96
    s32i a9, a2, 100
    s32i a10, a2, 104
    s32i a11, a2, 108

    l32i a4, a3, 112
    l32i a5, a3, 116
    l32i a6, a3, 120
    l32i a7, a3, 124
    l32i a8, a2, 112
    l32i a9, a2, 116
    l32i a10, a2, 120
    l32i a11, a2, 124
    xor a8, a8, a4
    xor a9, a9, a5
    xor a10, a10, a6
    xor a11, a11, a7
    s32i a8, a2, 112
    s32i a9, a2, 116
    s32i a10, a2, 120
    s32i a11, a2, 124

    # Apply existing V14 BlockMix
    mov a10, a2
    call8 bdl_blockmix_xtensa
    retw.n
.size bdl_romix_random_xtensa, .-bdl_romix_random_xtensa

.section .text.bdl_romix_fill_xtensa,"ax"
.align 4
.global bdl_romix_fill_xtensa
.type bdl_romix_fill_xtensa, @function
bdl_romix_fill_xtensa:
    entry a1, 64

    # a2 = working block
    # a3 = PSRAM destination
    l32i a4, a2, 0
    l32i a5, a2, 4
    l32i a6, a2, 8
    l32i a7, a2, 12
    l32i a8, a2, 16
    l32i a9, a2, 20
    l32i a10, a2, 24
    l32i a11, a2, 28
    s32i a4, a3, 0
    s32i a5, a3, 4
    s32i a6, a3, 8
    s32i a7, a3, 12
    s32i a8, a3, 16
    s32i a9, a3, 20
    s32i a10, a3, 24
    s32i a11, a3, 28

    l32i a4, a2, 32
    l32i a5, a2, 36
    l32i a6, a2, 40
    l32i a7, a2, 44
    l32i a8, a2, 48
    l32i a9, a2, 52
    l32i a10, a2, 56
    l32i a11, a2, 60
    s32i a4, a3, 32
    s32i a5, a3, 36
    s32i a6, a3, 40
    s32i a7, a3, 44
    s32i a8, a3, 48
    s32i a9, a3, 52
    s32i a10, a3, 56
    s32i a11, a3, 60

    l32i a4, a2, 64
    l32i a5, a2, 68
    l32i a6, a2, 72
    l32i a7, a2, 76
    l32i a8, a2, 80
    l32i a9, a2, 84
    l32i a10, a2, 88
    l32i a11, a2, 92
    s32i a4, a3, 64
    s32i a5, a3, 68
    s32i a6, a3, 72
    s32i a7, a3, 76
    s32i a8, a3, 80
    s32i a9, a3, 84
    s32i a10, a3, 88
    s32i a11, a3, 92

    l32i a4, a2, 96
    l32i a5, a2, 100
    l32i a6, a2, 104
    l32i a7, a2, 108
    l32i a8, a2, 112
    l32i a9, a2, 116
    l32i a10, a2, 120
    l32i a11, a2, 124
    s32i a4, a3, 96
    s32i a5, a3, 100
    s32i a6, a3, 104
    s32i a7, a3, 108
    s32i a8, a3, 112
    s32i a9, a3, 116
    s32i a10, a3, 120
    s32i a11, a3, 124

    # Apply existing V14 BlockMix
    mov a10, a2
    call8 bdl_blockmix_xtensa
    retw.n
.size bdl_romix_fill_xtensa, .-bdl_romix_fill_xtensa
