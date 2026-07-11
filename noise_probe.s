    .syntax unified
    .cpu arm7tdmi
    .arm
    .incbin "dev-roms/xniq.gba", 0, 0xc0
start:
    ldr r0, =0x04000000
    mov r1, #0x80
    strb r1, [r0, #0x84]
    ldr r1, =0x8877
    strh r1, [r0, #0x80]
    mov r1, #2
    strh r1, [r0, #0x82]
    ldr r1, =0xf000
    strh r1, [r0, #0x78]
    ldr r1, =0x8041
    strh r1, [r0, #0x7c]
1:  b 1b
    .ltorg
