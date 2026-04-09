  .inesprg 1   ; 1x 16KB PRG code
  .ineschr 1   ; 1x  8KB CHR data
  .inesmap 0   ; mapper 0 = NROM, no bank swapping
  .inesmir 1   ; background mirroring
  

;;;;;;;;;;;;;;;

    
  .bank 0
  .org $C000 
RESET:
    ADC #$FF
    AND #$FF
    ASL A
    BCC Skip
    BCS Skip
    BEQ Skip
    BIT Skip
    BMI Skip
    BNE Skip
    BPL Skip
    BRK
    BVC Skip
    BVS Skip
    CLC 
    CLD 
    CLI
    CLV
    CMP #$FF
    CPX #$FF
    CPY #$FF
    DEC $FFFF
    DEX
    DEY
    EOR #$FF
    INC <$FF
    INX
    INY
    JMP Skip
    JSR Skip
    LDA #$FF
    LDX #$FF
    LDY #$FF
    LSR A
    NOP
    ORA  #$FF
    PHA
    PHP
    PLA
    PLP
    ROL A
    ROR A
    RTI
    RTS
    SBC  #$FF
    SEC
    SED
    SEI
    STA $FFFF
    STX $FFFF
    STY $FFFF
    TAX
    TAY
    TSX
    TXA
    TXS
    TYA
  Skip:

vblankwait1:       ; First wait for vblank to make sure PPU is ready
  BIT $2002
  BPL vblankwait1

clrmem:
  LDA #$00
  STA $0000, x
  STA $0100, x
  STA $0200, x
  STA $0400, x
  STA $0500, x
  STA $0600, x
  STA $0700, x
  LDA #$FE
  STA $0300, x
  INX
  BNE clrmem
   
vblankwait2:      ; Second wait for vblank, PPU is ready after this
  BIT $2002
  BPL vblankwait2


  LDA #%10000000   ;intensify blues
  STA $2001

Forever:
  JMP Forever     ;jump back to Forever, infinite loop
  
 

NMI:
  RTI
 
;;;;;;;;;;;;;;  
  
  
  
  .bank 1
  .org $FFFA     ;first of the three vectors starts here
  .dw NMI        ;when an NMI happens (once per frame if enabled) the 
                   ;processor will jump to the label NMI:
  .dw RESET      ;when the processor first turns on or is reset, it will jump
                   ;to the label RESET:
  .dw 0          ;external interrupt IRQ is not used in this tutorial
  
  
;;;;;;;;;;;;;;  
  
  
  .bank 2
  .org $0000
