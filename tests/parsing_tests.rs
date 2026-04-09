
use tudelft_nes_ppu::Ppu;
use yare::parameterized;

use nes_emulator::instruction_module::addressing_modes::AddressingMode;
use nes_emulator::cpu::MyCpu;
use nes_emulator::error::CpuError;
use nes_emulator::instruction_module::illegal_instructions::{self, IllegalMnemonic};
use nes_emulator::instruction_module::instructions::{self, Mnemonic};
use nes_emulator::instruction_module::parsing::decode;
use nes_emulator::memory::Memory;

mod common;


#[parameterized(
    // ADC instruction
    adc_abs     = {0x6D, instructions::adc, Some(AddressingMode::Abs), 3, 4, Mnemonic::ADC},
    adc_abs_x   = {0x7D, instructions::adc, Some(AddressingMode::AbsX), 3, 4, Mnemonic::ADC},
    adc_abs_y   = {0x79, instructions::adc, Some(AddressingMode::AbsY), 3, 4, Mnemonic::ADC},
    adc_imm     = {0x69, instructions::adc, Some(AddressingMode::Imm), 2, 2, Mnemonic::ADC},
    adc_ind_x   = {0x61, instructions::adc, Some(AddressingMode::IndX), 2, 6, Mnemonic::ADC},
    adc_ind_y   = {0x71, instructions::adc, Some(AddressingMode::IndY), 2, 5, Mnemonic::ADC},
    adc_zpg     = {0x65, instructions::adc, Some(AddressingMode::Zpg), 2, 3, Mnemonic::ADC},
    adc_zpg_x   = {0x75, instructions::adc, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::ADC},
    // AND instruction
    and_abs     = {0x2D, instructions::and, Some(AddressingMode::Abs), 3, 4, Mnemonic::AND},
    and_abs_x   = {0x3D, instructions::and, Some(AddressingMode::AbsX), 3, 4, Mnemonic::AND},
    and_abs_y   = {0x39, instructions::and, Some(AddressingMode::AbsY), 3, 4, Mnemonic::AND},
    and_imm     = {0x29, instructions::and, Some(AddressingMode::Imm), 2, 2, Mnemonic::AND},
    and_ind_x   = {0x21, instructions::and, Some(AddressingMode::IndX), 2, 6, Mnemonic::AND},
    and_ind_y   = {0x31, instructions::and, Some(AddressingMode::IndY), 2, 5, Mnemonic::AND},
    and_zpg     = {0x25, instructions::and, Some(AddressingMode::Zpg), 2, 3, Mnemonic::AND},
    and_zpg_x   = {0x35, instructions::and, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::AND},
    // ASL instruction
    asl_abs     = {0x0E, instructions::asl, Some(AddressingMode::Abs), 3, 6, Mnemonic::ASL},
    asl_abs_x   = {0x1E, instructions::asl, Some(AddressingMode::AbsX), 3, 7, Mnemonic::ASL},
    asl_acc     = {0x0A, instructions::asl, None, 1, 2, Mnemonic::ASL},
    asl_zpg     = {0x06, instructions::asl, Some(AddressingMode::Zpg), 2, 5, Mnemonic::ASL},
    asl_zpg_x   = {0x16, instructions::asl, Some(AddressingMode::ZpgX), 2, 6, Mnemonic::ASL},
    // BCC instruction
    bcc_rel     = {0x90, instructions::bcc, Some(AddressingMode::Rel), 2, 2, Mnemonic::BCC},
    // BCS instruction
    bcs_rel     = {0xB0, instructions::bcs, Some(AddressingMode::Rel), 2, 2, Mnemonic::BCS},
    // BEQ instruction
    beq_rel     = {0xF0, instructions::beq, Some(AddressingMode::Rel), 2, 2, Mnemonic::BEQ},
    // BIT instruction
    bit_abs     = {0x2C, instructions::bit, Some(AddressingMode::Abs), 3, 4, Mnemonic::BIT},
    bit_zpg     = {0x24, instructions::bit, Some(AddressingMode::Zpg), 2, 3, Mnemonic::BIT},
    // BMI instruction
    bmi_rel     = {0x30, instructions::bmi, Some(AddressingMode::Rel), 2, 2, Mnemonic::BMI},
    // BNE instruction
    bne_rel     = {0xD0, instructions::bne, Some(AddressingMode::Rel), 2, 2, Mnemonic::BNE},
    // BPL instruction
    bpl_rel     = {0x10, instructions::bpl, Some(AddressingMode::Rel), 2, 2, Mnemonic::BPL},
    // BRK instruction
    brk_imp     = {0x00, instructions::brk, None, 1, 7, Mnemonic::BRK},
    // BVC instruction
    bvc_rel     = {0x50, instructions::bvc, Some(AddressingMode::Rel), 2, 2, Mnemonic::BVC},
    // BVS instruction
    bvs_rel     = {0x70, instructions::bvs, Some(AddressingMode::Rel), 2, 2, Mnemonic::BVS},
    // CLC instruction
    clc_imp     = {0x18, instructions::clc, None, 1, 2, Mnemonic::CLC},
    // CLD instruction
    cld_imp     = {0xD8, instructions::cld, None, 1, 2, Mnemonic::CLD},
    // CLI instruction
    cli_imp     = {0x58, instructions::cli, None, 1, 2, Mnemonic::CLI},
    // CLV instruction
    clv_imp     = {0xB8, instructions::clv, None, 1, 2, Mnemonic::CLV},
    // CMP instruction
    cmp_abs     = {0xCD, instructions::cmp, Some(AddressingMode::Abs), 3, 4, Mnemonic::CMP},
    cmp_abs_x   = {0xDD, instructions::cmp, Some(AddressingMode::AbsX), 3, 4, Mnemonic::CMP},
    cmp_abs_y   = {0xD9, instructions::cmp, Some(AddressingMode::AbsY), 3, 4, Mnemonic::CMP},
    cmp_imm     = {0xC9, instructions::cmp, Some(AddressingMode::Imm), 2, 2, Mnemonic::CMP},
    cmp_ind_x   = {0xC1, instructions::cmp, Some(AddressingMode::IndX), 2, 6, Mnemonic::CMP},
    cmp_ind_y   = {0xD1, instructions::cmp, Some(AddressingMode::IndY), 2, 5, Mnemonic::CMP},
    cmp_zpg     = {0xC5, instructions::cmp, Some(AddressingMode::Zpg), 2, 3, Mnemonic::CMP},
    cmp_zpg_x   = {0xD5, instructions::cmp, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::CMP},
    // CPX instruction
    cpx_abs     = {0xEC, instructions::cpx, Some(AddressingMode::Abs), 3, 4, Mnemonic::CPX},
    cpx_imm     = {0xE0, instructions::cpx, Some(AddressingMode::Imm), 2, 2, Mnemonic::CPX},
    cpx_zpg     = {0xE4, instructions::cpx, Some(AddressingMode::Zpg), 2, 3, Mnemonic::CPX},
    // CPY instruction
    cpy_abs     = {0xCC, instructions::cpy, Some(AddressingMode::Abs), 3, 4, Mnemonic::CPY},
    cpy_imm     = {0xC0, instructions::cpy, Some(AddressingMode::Imm), 2, 2, Mnemonic::CPY},
    cpy_zpg     = {0xC4, instructions::cpy, Some(AddressingMode::Zpg), 2, 3, Mnemonic::CPY},
    // DEC instruction
    dec_abs     = {0xCE, instructions::dec, Some(AddressingMode::Abs), 3, 6, Mnemonic::DEC},
    dec_abs_x   = {0xDE, instructions::dec, Some(AddressingMode::AbsX), 3, 7, Mnemonic::DEC},
    dec_zpg     = {0xC6, instructions::dec, Some(AddressingMode::Zpg), 2, 5, Mnemonic::DEC},
    dec_zpg_x   = {0xD6, instructions::dec, Some(AddressingMode::ZpgX), 2, 6, Mnemonic::DEC},
    // DEX instruction
    dex_imp     = {0xCA, instructions::dex, None, 1, 2, Mnemonic::DEX},
    // DEY instruction
    dey_imp     = {0x88, instructions::dey, None, 1, 2, Mnemonic::DEY},
    // EOR instruction
    eor_abs     = {0x4D, instructions::eor, Some(AddressingMode::Abs), 3, 4, Mnemonic::EOR},
    eor_abs_x   = {0x5D, instructions::eor, Some(AddressingMode::AbsX), 3, 4, Mnemonic::EOR},
    eor_abs_y   = {0x59, instructions::eor, Some(AddressingMode::AbsY), 3, 4, Mnemonic::EOR},
    eor_imm     = {0x49, instructions::eor, Some(AddressingMode::Imm), 2, 2, Mnemonic::EOR},
    eor_ind_x   = {0x41, instructions::eor, Some(AddressingMode::IndX), 2, 6, Mnemonic::EOR},
    eor_ind_y   = {0x51, instructions::eor, Some(AddressingMode::IndY), 2, 5, Mnemonic::EOR},
    eor_zpg     = {0x45, instructions::eor, Some(AddressingMode::Zpg), 2, 3, Mnemonic::EOR},
    eor_zpg_x   = {0x55, instructions::eor, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::EOR},
    // INC instruction
    inc_abs     = {0xEE, instructions::inc, Some(AddressingMode::Abs), 3, 6, Mnemonic::INC},
    inc_abs_x   = {0xFE, instructions::inc, Some(AddressingMode::AbsX), 3, 7, Mnemonic::INC},
    inc_zpg     = {0xE6, instructions::inc, Some(AddressingMode::Zpg), 2, 5, Mnemonic::INC},
    inc_zpg_x   = {0xF6, instructions::inc, Some(AddressingMode::ZpgX), 2, 6, Mnemonic::INC},
    // INX instruction
    inx_imp     = {0xE8, instructions::inx, None, 1, 2, Mnemonic::INX},
    // INY instruction
    iny_imp     = {0xC8, instructions::iny, None, 1, 2, Mnemonic::INY},
    // JMP instruction
    jmp_abs     = {0x4C, instructions::jmp, Some(AddressingMode::Abs), 3, 3, Mnemonic::JMP},
    jmp_ind     = {0x6C, instructions::jmp, Some(AddressingMode::Ind), 3, 5, Mnemonic::JMP},
    // JSR instruction
    jsr_abs     = {0x20, instructions::jsr, Some(AddressingMode::Abs), 3, 6, Mnemonic::JSR},
    // LDA instruction
    lda_abs     = {0xAD, instructions::lda, Some(AddressingMode::Abs), 3, 4, Mnemonic::LDA},
    lda_abs_x   = {0xBD, instructions::lda, Some(AddressingMode::AbsX), 3, 4, Mnemonic::LDA},
    lda_abs_y   = {0xB9, instructions::lda, Some(AddressingMode::AbsY), 3, 4, Mnemonic::LDA},
    lda_imm     = {0xA9, instructions::lda, Some(AddressingMode::Imm), 2, 2, Mnemonic::LDA},
    lda_ind_x   = {0xA1, instructions::lda, Some(AddressingMode::IndX), 2, 6, Mnemonic::LDA},
    lda_ind_y   = {0xB1, instructions::lda, Some(AddressingMode::IndY), 2, 5, Mnemonic::LDA},
    lda_zpg     = {0xA5, instructions::lda, Some(AddressingMode::Zpg), 2, 3, Mnemonic::LDA},
    lda_zpg_x   = {0xB5, instructions::lda, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::LDA},
    // LDX instruction
    ldx_abs     = {0xAE, instructions::ldx, Some(AddressingMode::Abs), 3, 4, Mnemonic::LDX},
    ldx_abs_y   = {0xBE, instructions::ldx, Some(AddressingMode::AbsY), 3, 4, Mnemonic::LDX},
    ldx_imm     = {0xA2, instructions::ldx, Some(AddressingMode::Imm), 2, 2, Mnemonic::LDX},
    ldx_zpg     = {0xA6, instructions::ldx, Some(AddressingMode::Zpg), 2, 3, Mnemonic::LDX},
    ldx_zpg_y   = {0xB6, instructions::ldx, Some(AddressingMode::ZpgY), 2, 4, Mnemonic::LDX},
    // LDY instruction
    ldy_abs     = {0xAC, instructions::ldy, Some(AddressingMode::Abs), 3, 4, Mnemonic::LDY},
    ldy_abs_x   = {0xBC, instructions::ldy, Some(AddressingMode::AbsX), 3, 4, Mnemonic::LDY},
    ldy_imm     = {0xA0, instructions::ldy, Some(AddressingMode::Imm), 2, 2, Mnemonic::LDY},
    ldy_zpg     = {0xA4, instructions::ldy, Some(AddressingMode::Zpg), 2, 3, Mnemonic::LDY},
    ldy_zpg_x   = {0xB4, instructions::ldy, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::LDY},
    // LSR instruction
    lsr_abs     = {0x4E, instructions::lsr, Some(AddressingMode::Abs), 3, 6, Mnemonic::LSR},
    lsr_abs_x   = {0x5E, instructions::lsr, Some(AddressingMode::AbsX), 3, 7, Mnemonic::LSR},
    lsr_acc     = {0x4A, instructions::lsr, None, 1, 2, Mnemonic::LSR},
    lsr_zpg     = {0x46, instructions::lsr, Some(AddressingMode::Zpg), 2, 5, Mnemonic::LSR},
    lsr_zpg_x   = {0x56, instructions::lsr, Some(AddressingMode::ZpgX), 2, 6, Mnemonic::LSR},
    // NOP
    nop_imp     = {0xEA, instructions::nop, None, 1, 2, Mnemonic::NOP},
    // ORA instruction
    ora_abs     = {0x0D, instructions::ora, Some(AddressingMode::Abs), 3, 4, Mnemonic::ORA},
    ora_abs_x   = {0x1D, instructions::ora, Some(AddressingMode::AbsX), 3, 4, Mnemonic::ORA},
    ora_abs_y   = {0x19, instructions::ora, Some(AddressingMode::AbsY), 3, 4, Mnemonic::ORA},
    ora_imm     = {0x09, instructions::ora, Some(AddressingMode::Imm), 2, 2, Mnemonic::ORA},
    ora_ind_x   = {0x01, instructions::ora, Some(AddressingMode::IndX), 2, 6, Mnemonic::ORA},
    ora_ind_y   = {0x11, instructions::ora, Some(AddressingMode::IndY), 2, 5, Mnemonic::ORA},
    ora_zpg     = {0x05, instructions::ora, Some(AddressingMode::Zpg), 2, 3, Mnemonic::ORA},
    ora_zpg_x   = {0x15, instructions::ora, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::ORA},
    // PHA instruction
    pha_imp     = {0x48, instructions::pha, None, 1, 3, Mnemonic::PHA},
    // PHP instruction
    php_imp     = {0x08, instructions::php, None, 1, 3, Mnemonic::PHP},
    // PLA instruction
    pla_imp     = {0x68, instructions::pla, None, 1, 4, Mnemonic::PLA},
    // PLP instruction
    plp_imp     = {0x28, instructions::plp, None, 1, 4, Mnemonic::PLP},
    // ROL instruction
    rol_abs     = {0x2E, instructions::rol, Some(AddressingMode::Abs), 3, 6, Mnemonic::ROL},
    rol_abs_x   = {0x3E, instructions::rol, Some(AddressingMode::AbsX), 3, 7, Mnemonic::ROL},
    rol_acc     = {0x2A, instructions::rol, None, 1, 2, Mnemonic::ROL},
    rol_zpg     = {0x26, instructions::rol, Some(AddressingMode::Zpg), 2, 5, Mnemonic::ROL},
    rol_zpg_x   = {0x36, instructions::rol, Some(AddressingMode::ZpgX), 2, 6, Mnemonic::ROL},
    // ROR instruction
    ror_abs     = {0x6E, instructions::ror, Some(AddressingMode::Abs), 3, 6, Mnemonic::ROR},
    ror_abs_x   = {0x7E, instructions::ror, Some(AddressingMode::AbsX), 3, 7, Mnemonic::ROR},
    ror_acc     = {0x6A, instructions::ror, None, 1, 2, Mnemonic::ROR},
    ror_zpg     = {0x66, instructions::ror, Some(AddressingMode::Zpg), 2, 5, Mnemonic::ROR},
    ror_zpg_x   = {0x76, instructions::ror, Some(AddressingMode::ZpgX), 2, 6, Mnemonic::ROR},
    // RTI instruction
    rti_imp     = {0x40, instructions::rti, None, 1, 6, Mnemonic::RTI},
    // RTS instruction
    rts_imp     = {0x60, instructions::rts, None, 1, 6, Mnemonic::RTS},
    // SBC instruction
    sbc_abs     = {0xED, instructions::sbc, Some(AddressingMode::Abs), 3, 4, Mnemonic::SBC},
    sbc_abs_x   = {0xFD, instructions::sbc, Some(AddressingMode::AbsX), 3, 4, Mnemonic::SBC},
    sbc_abs_y   = {0xF9, instructions::sbc, Some(AddressingMode::AbsY), 3, 4, Mnemonic::SBC},
    sbc_imm     = {0xE9, instructions::sbc, Some(AddressingMode::Imm), 2, 2, Mnemonic::SBC},
    sbc_ind_x   = {0xE1, instructions::sbc, Some(AddressingMode::IndX), 2, 6, Mnemonic::SBC},
    sbc_ind_y   = {0xF1, instructions::sbc, Some(AddressingMode::IndY), 2, 5, Mnemonic::SBC},
    sbc_zpg     = {0xE5, instructions::sbc, Some(AddressingMode::Zpg), 2, 3, Mnemonic::SBC},
    sbc_zpg_x   = {0xF5, instructions::sbc, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::SBC},
    // SEC instruction
    sec_imp     = {0x38, instructions::sec, None, 1, 2, Mnemonic::SEC},
    // SED instruction
    sed_imp     = {0xF8, instructions::sed, None, 1, 2, Mnemonic::SED},
    // SEI instruction
    sei_imp     = {0x78, instructions::sei, None, 1, 2, Mnemonic::SEI},
    // STA instruction
    sta_abs     = {0x8D, instructions::sta, Some(AddressingMode::Abs), 3, 4, Mnemonic::STA},
    sta_abs_x   = {0x9D, instructions::sta, Some(AddressingMode::AbsX), 3, 5, Mnemonic::STA},
    sta_abs_y   = {0x99, instructions::sta, Some(AddressingMode::AbsY), 3, 5, Mnemonic::STA},
    sta_ind_x   = {0x81, instructions::sta, Some(AddressingMode::IndX), 2, 6, Mnemonic::STA},
    sta_ind_y   = {0x91, instructions::sta, Some(AddressingMode::IndY), 2, 6, Mnemonic::STA},
    sta_zpg     = {0x85, instructions::sta, Some(AddressingMode::Zpg), 2, 3, Mnemonic::STA},
    sta_zpg_x   = {0x95, instructions::sta, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::STA},
    // STX instruction
    stx_abs     = {0x8E, instructions::stx, Some(AddressingMode::Abs), 3, 4, Mnemonic::STX},
    stx_zpg     = {0x86, instructions::stx, Some(AddressingMode::Zpg), 2, 3, Mnemonic::STX},
    stx_zpg_y   = {0x96, instructions::stx, Some(AddressingMode::ZpgY), 2, 4, Mnemonic::STX},
    // STY instruction
    sty_abs     = {0x8C, instructions::sty, Some(AddressingMode::Abs), 3, 4, Mnemonic::STY},
    sty_zpg     = {0x84, instructions::sty, Some(AddressingMode::Zpg), 2, 3, Mnemonic::STY},
    sty_zpg_x   = {0x94, instructions::sty, Some(AddressingMode::ZpgX), 2, 4, Mnemonic::STY},
    // TAX instruction
    tax_imp     = {0xAA, instructions::tax, None, 1, 2, Mnemonic::TAX},
    // TAY instruction
    tay_imp     = {0xA8, instructions::tay, None, 1, 2, Mnemonic::TAY},
    // TSX instruction
    tsx_imp     = {0xBA, instructions::tsx, None, 1, 2, Mnemonic::TSX},
    // TXA instruction
    txa_imp     = {0x8A, instructions::txa, None, 1, 2, Mnemonic::TXA},
    // TXS instruction
    txs_imp     = {0x9A, instructions::txs, None, 1, 2, Mnemonic::TXS},
    // TYA instruction
    tya_imp     = {0x98, instructions::tya, None, 1, 2, Mnemonic::TYA},
)]
fn test_decode_legal_instructions(
    opcode: u8,
    instr_fptr: fn(&mut MyCpu<Memory>, Option<u16>, &mut Option<&mut Ppu>) -> Result<(), CpuError>,
    argument: Option<AddressingMode>,
    bytes: u8,
    cycles: u8,
    mnemonic: Mnemonic,
) {
    // Arrange
    let pc = 0;
    let ram = [opcode, 0, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);

    test_cpu.registers.set_pc(pc);

    // Act
    let result = decode(&test_cpu);

    // Assert
    assert!(result.is_ok());
    let value = result.unwrap();
    assert_eq!(value.instruction_fptr, instr_fptr);
    assert_eq!(value.argument, argument);
    assert_eq!(value.bytes, bytes);
    assert_eq!(value.cycles, cycles);
    assert_eq!(value.mnemonic, mnemonic);
}

#[parameterized(
    // ALR instruction
    alr_imm     = {0x4B, illegal_instructions::alr, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::ALR},
    // ANC instruction
    anc_imm     = {0x0B, illegal_instructions::anc, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::ANC},
    anc_imm2    = {0x2B, illegal_instructions::anc, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::ANC},
    // ANE instruction
    ane_imm     = {0x8B, illegal_instructions::ane, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::ANE},
    // ARR instruction
    arr_imm     = {0x6B, illegal_instructions::arr, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::ARR},
    // DCP instruction
    dcp_abs     = {0xCF, illegal_instructions::dcp, Some(AddressingMode::Abs), 3, 6, IllegalMnemonic::DCP},
    dcp_abs_x   = {0xDF, illegal_instructions::dcp, Some(AddressingMode::AbsX), 3, 7, IllegalMnemonic::DCP},
    dcp_abs_y   = {0xDB, illegal_instructions::dcp, Some(AddressingMode::AbsY), 3, 7, IllegalMnemonic::DCP},
    dcp_ind_x   = {0xC3, illegal_instructions::dcp, Some(AddressingMode::IndX), 2, 8, IllegalMnemonic::DCP},
    dcp_ind_y   = {0xD3, illegal_instructions::dcp, Some(AddressingMode::IndY), 2, 8, IllegalMnemonic::DCP},
    dcp_zpg     = {0xC7, illegal_instructions::dcp, Some(AddressingMode::Zpg), 2, 5, IllegalMnemonic::DCP},
    dcp_zpg_x   = {0xD7, illegal_instructions::dcp, Some(AddressingMode::ZpgX), 2, 6, IllegalMnemonic::DCP},
    // ISC instruction
    isc_abs     = {0xEF, illegal_instructions::isc, Some(AddressingMode::Abs), 3, 6, IllegalMnemonic::ISC},
    isc_abs_x   = {0xFF, illegal_instructions::isc, Some(AddressingMode::AbsX), 3, 7, IllegalMnemonic::ISC},
    isc_abs_y   = {0xFB, illegal_instructions::isc, Some(AddressingMode::AbsY), 3, 7, IllegalMnemonic::ISC},
    isc_ind_x   = {0xE3, illegal_instructions::isc, Some(AddressingMode::IndX), 2, 8, IllegalMnemonic::ISC},
    isc_ind_y   = {0xF3, illegal_instructions::isc, Some(AddressingMode::IndY), 2, 8, IllegalMnemonic::ISC},
    isc_zpg     = {0xE7, illegal_instructions::isc, Some(AddressingMode::Zpg), 2, 5, IllegalMnemonic::ISC},
    isc_zpg_x   = {0xF7, illegal_instructions::isc, Some(AddressingMode::ZpgX), 2, 6, IllegalMnemonic::ISC},
    // LAS instruction
    las_abs_y   = {0xBB, illegal_instructions::las, Some(AddressingMode::AbsY), 3, 4, IllegalMnemonic::LAS},
    // LAX instruction
    lax_abs     = {0xAF, illegal_instructions::lax, Some(AddressingMode::Abs), 3, 4, IllegalMnemonic::LAX},
    lax_abs_y   = {0xBF, illegal_instructions::lax, Some(AddressingMode::AbsY), 3, 4, IllegalMnemonic::LAX},
    lax_ind_x   = {0xA3, illegal_instructions::lax, Some(AddressingMode::IndX), 2, 6, IllegalMnemonic::LAX},
    lax_ind_y   = {0xB3, illegal_instructions::lax, Some(AddressingMode::IndY), 2, 5, IllegalMnemonic::LAX},
    lax_zpg     = {0xA7, illegal_instructions::lax, Some(AddressingMode::Zpg), 2, 3, IllegalMnemonic::LAX},
    lax_zpg_y   = {0xB7, illegal_instructions::lax, Some(AddressingMode::ZpgY), 2, 4, IllegalMnemonic::LAX},
    // LXA instruction
    lxa_imm     = {0xAB, illegal_instructions::lxa, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::LXA},
    // NOP instruction
    nop_abs     = {0x0C, illegal_instructions::nop, Some(AddressingMode::Abs), 3, 4, IllegalMnemonic::NOP},
    nop_abs_x   = {0x1C, illegal_instructions::nop, Some(AddressingMode::AbsX), 3, 4, IllegalMnemonic::NOP},
    nop_abs_x2  = {0x3C, illegal_instructions::nop, Some(AddressingMode::AbsX), 3, 4, IllegalMnemonic::NOP},
    nop_abs_x3  = {0x5C, illegal_instructions::nop, Some(AddressingMode::AbsX), 3, 4, IllegalMnemonic::NOP},
    nop_abs_x4  = {0x7C, illegal_instructions::nop, Some(AddressingMode::AbsX), 3, 4, IllegalMnemonic::NOP},
    nop_abs_x5  = {0xDC, illegal_instructions::nop, Some(AddressingMode::AbsX), 3, 4, IllegalMnemonic::NOP},
    nop_abs_x6  = {0xFC, illegal_instructions::nop, Some(AddressingMode::AbsX), 3, 4, IllegalMnemonic::NOP},
    nop_imm     = {0x80, illegal_instructions::nop, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::NOP},
    nop_imm2    = {0x82, illegal_instructions::nop, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::NOP},
    nop_imm3    = {0x89, illegal_instructions::nop, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::NOP},
    nop_imm4    = {0xC2, illegal_instructions::nop, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::NOP},
    nop_imm5    = {0xE2, illegal_instructions::nop, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::NOP},
    nop_imp     = {0x1A, illegal_instructions::nop, None, 1, 2, IllegalMnemonic::NOP},
    nop_imp2    = {0x3A, illegal_instructions::nop, None, 1, 2, IllegalMnemonic::NOP},
    nop_imp3    = {0x5A, illegal_instructions::nop, None, 1, 2, IllegalMnemonic::NOP},
    nop_imp4    = {0x7A, illegal_instructions::nop, None, 1, 2, IllegalMnemonic::NOP},
    nop_imp5    = {0xDA, illegal_instructions::nop, None, 1, 2, IllegalMnemonic::NOP},
    nop_imp6    = {0xFA, illegal_instructions::nop, None, 1, 2, IllegalMnemonic::NOP},
    nop_zpg     = {0x04, illegal_instructions::nop, Some(AddressingMode::Zpg), 2, 3, IllegalMnemonic::NOP},
    nop_zpg2    = {0x44, illegal_instructions::nop, Some(AddressingMode::Zpg), 2, 3, IllegalMnemonic::NOP},
    nop_zpg3    = {0x64, illegal_instructions::nop, Some(AddressingMode::Zpg), 2, 3, IllegalMnemonic::NOP},
    nop_zpg_x   = {0x14, illegal_instructions::nop, Some(AddressingMode::ZpgX), 2, 4, IllegalMnemonic::NOP},
    nop_zpg_x2  = {0x34, illegal_instructions::nop, Some(AddressingMode::ZpgX), 2, 4, IllegalMnemonic::NOP},
    nop_zpg_x3  = {0x54, illegal_instructions::nop, Some(AddressingMode::ZpgX), 2, 4, IllegalMnemonic::NOP},
    nop_zpg_x4  = {0x74, illegal_instructions::nop, Some(AddressingMode::ZpgX), 2, 4, IllegalMnemonic::NOP},
    nop_zpg_x5  = {0xD4, illegal_instructions::nop, Some(AddressingMode::ZpgX), 2, 4, IllegalMnemonic::NOP},
    nop_zpg_x6  = {0xF4, illegal_instructions::nop, Some(AddressingMode::ZpgX), 2, 4, IllegalMnemonic::NOP},
    // RLA instruction
    rla_abs     = {0x2F, illegal_instructions::rla, Some(AddressingMode::Abs), 3, 6, IllegalMnemonic::RLA},
    rla_abs_x   = {0x3F, illegal_instructions::rla, Some(AddressingMode::AbsX), 3, 7, IllegalMnemonic::RLA},
    rla_abs_y   = {0x3B, illegal_instructions::rla, Some(AddressingMode::AbsY), 3, 7, IllegalMnemonic::RLA},
    rla_ind_x   = {0x23, illegal_instructions::rla, Some(AddressingMode::IndX), 2, 8, IllegalMnemonic::RLA},
    rla_ind_y   = {0x33, illegal_instructions::rla, Some(AddressingMode::IndY), 2, 8, IllegalMnemonic::RLA},
    rla_zpg     = {0x27, illegal_instructions::rla, Some(AddressingMode::Zpg), 2, 5, IllegalMnemonic::RLA},
    rla_zpg_x   = {0x37, illegal_instructions::rla, Some(AddressingMode::ZpgX), 2, 6, IllegalMnemonic::RLA},
    // RRA instruction
    rra_abs     = {0x6F, illegal_instructions::rra, Some(AddressingMode::Abs), 3, 6, IllegalMnemonic::RRA},
    rra_abs_x   = {0x7F, illegal_instructions::rra, Some(AddressingMode::AbsX), 3, 7, IllegalMnemonic::RRA},
    rra_abs_y   = {0x7B, illegal_instructions::rra, Some(AddressingMode::AbsY), 3, 7, IllegalMnemonic::RRA},
    rra_ind_x   = {0x63, illegal_instructions::rra, Some(AddressingMode::IndX), 2, 8, IllegalMnemonic::RRA},
    rra_ind_y   = {0x73, illegal_instructions::rra, Some(AddressingMode::IndY), 2, 8, IllegalMnemonic::RRA},
    rra_zpg     = {0x67, illegal_instructions::rra, Some(AddressingMode::Zpg), 2, 5, IllegalMnemonic::RRA},
    rra_zpg_x   = {0x77, illegal_instructions::rra, Some(AddressingMode::ZpgX), 2, 6, IllegalMnemonic::RRA},
    // SAX instruction
    sax_abs     = {0x8F, illegal_instructions::sax, Some(AddressingMode::Abs), 3, 4, IllegalMnemonic::SAX},
    sax_ind_x   = {0x83, illegal_instructions::sax, Some(AddressingMode::IndX), 2, 6, IllegalMnemonic::SAX},
    sax_zpg     = {0x87, illegal_instructions::sax, Some(AddressingMode::Zpg), 2, 3, IllegalMnemonic::SAX},
    sax_zpg_y   = {0x97, illegal_instructions::sax, Some(AddressingMode::ZpgY), 2, 4, IllegalMnemonic::SAX},
    // SBX instruction
    sbx_imm     = {0xCB, illegal_instructions::sbx, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::SBX},
    // SHA instruction
    sha_abs_y   = {0x9F, illegal_instructions::sha, Some(AddressingMode::AbsY), 3, 5, IllegalMnemonic::SHA},
    sha_ind_y   = {0x93, illegal_instructions::sha, Some(AddressingMode::IndY), 2, 6, IllegalMnemonic::SHA},
    // SHX instruction
    shx_abs_y   = {0x9E, illegal_instructions::shx, Some(AddressingMode::AbsY), 3, 5, IllegalMnemonic::SHX},
    // SHY instruction
    shy_abs_x   = {0x9C, illegal_instructions::shy, Some(AddressingMode::AbsX), 3, 5, IllegalMnemonic::SHY},
    // SLO instruction
    slo_abs     = {0x0F, illegal_instructions::slo, Some(AddressingMode::Abs), 3, 6, IllegalMnemonic::SLO},
    slo_abs_x   = {0x1F, illegal_instructions::slo, Some(AddressingMode::AbsX), 3, 7, IllegalMnemonic::SLO},
    slo_abs_y   = {0x1B, illegal_instructions::slo, Some(AddressingMode::AbsY), 3, 7, IllegalMnemonic::SLO},
    slo_ind_x   = {0x03, illegal_instructions::slo, Some(AddressingMode::IndX), 2, 8, IllegalMnemonic::SLO},
    slo_ind_y   = {0x13, illegal_instructions::slo, Some(AddressingMode::IndY), 2, 8, IllegalMnemonic::SLO},
    slo_zpg     = {0x07, illegal_instructions::slo, Some(AddressingMode::Zpg), 2, 5, IllegalMnemonic::SLO},
    slo_zpg_x   = {0x17, illegal_instructions::slo, Some(AddressingMode::ZpgX), 2, 6, IllegalMnemonic::SLO},
    // SRE instruction
    sre_abs     = {0x4F, illegal_instructions::sre, Some(AddressingMode::Abs), 3, 6, IllegalMnemonic::SRE},
    sre_abs_x   = {0x5F, illegal_instructions::sre, Some(AddressingMode::AbsX), 3, 7, IllegalMnemonic::SRE},
    sre_abs_y   = {0x5B, illegal_instructions::sre, Some(AddressingMode::AbsY), 3, 7, IllegalMnemonic::SRE},
    sre_ind_x   = {0x43, illegal_instructions::sre, Some(AddressingMode::IndX), 2, 8, IllegalMnemonic::SRE},
    sre_ind_y   = {0x53, illegal_instructions::sre, Some(AddressingMode::IndY), 2, 8, IllegalMnemonic::SRE},
    sre_zpg     = {0x47, illegal_instructions::sre, Some(AddressingMode::Zpg), 2, 5, IllegalMnemonic::SRE},
    sre_zpg_x   = {0x57, illegal_instructions::sre, Some(AddressingMode::ZpgX), 2, 6, IllegalMnemonic::SRE},
    // TAS instruction
    tas_abs_y   = {0x9B, illegal_instructions::tas, Some(AddressingMode::AbsY), 3, 5, IllegalMnemonic::TAS},
    // USBC instruction
    usbc_imm    = {0xEB, illegal_instructions::usbc, Some(AddressingMode::Imm), 2, 2, IllegalMnemonic::USBC},
)]
fn test_decode_illegal_instructions(
    opcode: u8,
    instr_fptr: fn(&mut MyCpu<Memory>, Option<u16>, &mut Option<&mut Ppu>) -> Result<(), CpuError>,
    argument: Option<AddressingMode>,
    bytes: u8,
    cycles: u8,
    mnemonic: IllegalMnemonic,
) {
    // Arrange
    let pc = 0;
    let ram = [opcode, 0, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);

    test_cpu.registers.set_pc(pc);

    // Act
    let result = decode(&test_cpu);

    // Assert
    assert!(result.is_ok());
    let value = result.unwrap();
    assert_eq!(value.instruction_fptr, instr_fptr);
    assert_eq!(value.argument, argument);
    assert_eq!(value.bytes, bytes);
    assert_eq!(value.cycles, cycles);
    assert_eq!(value.mnemonic, mnemonic);
}

#[test]
fn test_decode_error() {
    // Arrange
    let opcode = 0x02;
    let ram = [opcode, 0, 0, 0, 0, 0, 0, 0];
    let test_cpu = common::setup_test_cpu(ram);

    // Act
    let result = decode(&test_cpu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), "Unknown opcode 0x02 at PC: 0x0000");
}