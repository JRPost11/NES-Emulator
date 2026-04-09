use crate::cpu::MyCpu;
use crate::error::CpuError;
use crate::instruction_module::illegal_instructions::IllegalMnemonic;
use crate::instruction_module::instructions::Mnemonic;
use crate::instruction_module::parsing::{InstructionMnemonic, ParsedInstruction};
use crate::memory::MemoryInterface;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AddressingMode {
    Abs,
    AbsX,
    AbsY,
    Imm,
    Ind,
    IndX,
    IndY,
    Rel,
    Zpg,
    ZpgX,
    ZpgY,
}

pub fn get_addressing_mode_fn<M: MemoryInterface>(mode: AddressingMode, cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    match mode {
        AddressingMode::Abs => abs(cpu),
        AddressingMode::AbsX => abs_x(cpu),
        AddressingMode::AbsY => abs_y(cpu),
        AddressingMode::Imm => imm(cpu),
        AddressingMode::Ind => ind(cpu),
        AddressingMode::IndX => ind_x(cpu),
        AddressingMode::IndY => ind_y(cpu),
        AddressingMode::Rel => rel(cpu),
        AddressingMode::Zpg => zpg(cpu),
        AddressingMode::ZpgX => zpg_x(cpu),
        AddressingMode::ZpgY => zpg_y(cpu),
    }
}

/*
Address Mode: Absolute
- operand is address $HHLL
- LL is located at PC+1
- HH is located at PC+2
*/
pub fn abs<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    let low: u16 = cpu.memory.read(cpu.registers.fetch_pc() + 1)? as u16;
    let high: u16 = cpu.memory.read(cpu.registers.fetch_pc() + 2)? as u16;

    Ok((high << 8) | low)
}

/*
Address Mode: Absolute, X-indexed
- operand is address $HHLL
- LL is located at PC+1
- HH is located at PC+2
- effective address is address incremented by X with carry
*/
pub fn abs_x<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    let low: u16 = cpu.memory.read(cpu.registers.fetch_pc() + 1)? as u16;
    let high: u16 = cpu.memory.read(cpu.registers.fetch_pc() + 2)? as u16;

    Ok(((high << 8) | low).wrapping_add(cpu.registers.fetch_x() as u16))
}

/*
Address Mode: Absolute, Y-indexed
- operand is address $HHLL
- LL is located at PC+1
- HH is located at PC+2
- effective address is address incremented by Y with carry
*/
pub fn abs_y<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    let low: u16 = cpu.memory.read(cpu.registers.fetch_pc() + 1)? as u16;
    let high: u16 = cpu.memory.read(cpu.registers.fetch_pc() + 2)? as u16;

    Ok(((high << 8) | low).wrapping_add(cpu.registers.fetch_y() as u16))
}

/*
Address Mode: Immediate
- operand is byte BB
- BB is located at PC+1
*/
pub fn imm<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    Ok(cpu.registers.fetch_pc() + 1)
}

/*
Address Mode: Indirect
- operand is address
- effective address is contents of word at address $HHLL
*/
pub fn ind<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    let low = cpu.memory.read(cpu.registers.fetch_pc() + 1)?;
    let high = cpu.memory.read(cpu.registers.fetch_pc() + 2)?;

    // Calculate address of word at $HHLL
    let address_l: u16 = ((high as u16) << 8) | (low as u16);
    let address_h: u16 = ((high as u16) << 8) | (low.wrapping_add(1) as u16);

    // Read contents of word at address $HHLL
    let low: u16 = cpu.memory.read(address_l)? as u16;
    let high: u16 = cpu.memory.read(address_h)? as u16;

    Ok((high << 8) | low)
}

/*
Address Mode: Indirect X-indexed
- operand is zeropage address (hi-byte is zero, address = $00LL)
- LL is located at PC+1
- effective address is word in address incremented by X (LL+X, LL+X+1) without carry (memory[$00LL + X])
*/
pub fn ind_x<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    let base = cpu.memory.read(cpu.registers.fetch_pc() + 1)?;

    let low = base.wrapping_add(cpu.registers.fetch_x()) as u16;
    let high = base.wrapping_add(cpu.registers.fetch_x()).wrapping_add(1) as u16;

    Ok(((cpu.memory.read(high)? as u16) << 8) | cpu.memory.read(low)? as u16)
}

/*
Address Mode: Indirect Y-indexed
- operand is zeropage address (hi-byte is zero, address = $00LL)
- LL is located at PC+1
- effective address is word in address (LL, LL+1) incremented by Y with carry (memory[$00LL] + Y)
*/
pub fn ind_y<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    let base = cpu.memory.read(cpu.registers.fetch_pc() + 1)?;

    let low: u16 = cpu.memory.read(base as u16)? as u16;
    let high: u16 = (cpu.memory.read(base.wrapping_add(1) as u16)? as u16) << 8;

    let val = (low | high).wrapping_add(cpu.registers.fetch_y() as u16);

    Ok(val)
}

/*
Address Mode: Relative
- branch target is PC + signed offset BB
*/
pub fn rel<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    let pc: u16 = cpu.registers.fetch_pc();
    let relative_address = cpu.memory.read(cpu.registers.fetch_pc() + 1)?;

    match relative_address & 0x80 == 0x80 {
        true => Ok(pc + 2 - (!relative_address + 1) as u16),
        false => Ok(pc + 2 + relative_address as u16),
    }
}

/*
Address Mode: Zeropage
- operand is zeropage address (hi-byte is zero, address = $00LL)
- LL is located at PC+1
*/
pub fn zpg<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    Ok(cpu.memory.read(cpu.registers.fetch_pc() + 1)? as u16)
}

/*
Address Mode: Zeropage X-indexed
- operand is zeropage address (hi-byte is zero, address = $00LL)
- effective address is address incremented by X without carry
*/
pub fn zpg_x<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    Ok(cpu
        .memory
        .read(cpu.registers.fetch_pc() + 1)?
        .wrapping_add(cpu.registers.fetch_x()) as u16)
}

/*
Address Mode: Zeropage Y-indexed
- operand is zeropage address (hi-byte is zero, address = $00LL)
- effective address is address incremented by Y without carry
*/
pub fn zpg_y<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<u16, CpuError> {
    Ok(cpu
        .memory
        .read(cpu.registers.fetch_pc() + 1)?
        .wrapping_add(cpu.registers.fetch_y()) as u16)
}

pub fn check_page_boundary<M: MemoryInterface>(cpu: &MyCpu<M>, instr: &ParsedInstruction, old_pc: u16) -> Result<u8, CpuError> {
    // If the branch occurs on the same page boundary, one cycle is added and if a page boundary
    // is crossed, two cycles are added
    if [InstructionMnemonic::Legal(Mnemonic::BCC),
        InstructionMnemonic::Legal(Mnemonic::BCS),
        InstructionMnemonic::Legal(Mnemonic::BEQ),
        InstructionMnemonic::Legal(Mnemonic::BEQ),
        InstructionMnemonic::Legal(Mnemonic::BMI),
        InstructionMnemonic::Legal(Mnemonic::BNE),
        InstructionMnemonic::Legal(Mnemonic::BPL),
        InstructionMnemonic::Legal(Mnemonic::BVC),
        InstructionMnemonic::Legal(Mnemonic::BVS)].contains(&instr.mnemonic) {
        return if old_pc + instr.cycles as u16 == cpu.registers.fetch_pc() {
            Ok(0)
        } else if (old_pc + instr.cycles as u16) & 0xFF00 == cpu.registers.fetch_pc() & 0xFF00 {
            Ok(1)
        } else {
            Ok(2)
        }
    }

    // For some instructions, page boundary crossings do not have influence on the cycles
    if [InstructionMnemonic::Legal(Mnemonic::STA),
        InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        InstructionMnemonic::Illegal(IllegalMnemonic::SHA),
        InstructionMnemonic::Illegal(IllegalMnemonic::SHX),
        InstructionMnemonic::Illegal(IllegalMnemonic::SHY),
        InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        InstructionMnemonic::Illegal(IllegalMnemonic::TAS)].contains(&instr.mnemonic) {
        return Ok(0);
    }

    // For the other instructions, Absolute X, Absolute Y and Indirect Y may require an additional
    // cycle
    if let Some(func) = instr.argument {
        if func == AddressingMode::AbsX {
            let low: u16 = cpu.memory.read(old_pc + 1)? as u16;
            let high: u16 = (cpu.memory.read(old_pc + 2)? as u16) << 8;

            let address = ((high) | low).wrapping_add(cpu.registers.fetch_x() as u16);

            // If the high byte is different then before the addition, a page boundary has been
            // crossed
            if high != address & 0xFF00 {
                return Ok(1);
            }
        }
        else if func == AddressingMode::AbsY {
            let low: u16 = cpu.memory.read(old_pc + 1)? as u16;
            let high: u16 = (cpu.memory.read(old_pc + 2)? as u16) << 8;

            let address = ((high) | low).wrapping_add(cpu.registers.fetch_y() as u16);

            // If the high byte is different then before the addition, a page boundary has been
            // crossed
            if high != address & 0xFF00 {
                return Ok(1);
            }
        }
        else if func == AddressingMode::IndY {
            let base = cpu.memory.read(old_pc + 1)?;

            let low: u16 = cpu.memory.read(base as u16)? as u16;
            let high: u16 = (cpu.memory.read(base.wrapping_add(1) as u16)? as u16) << 8;

            let val = (low | high).wrapping_add(cpu.registers.fetch_y() as u16);

            // If the high byte is different then before the addition, a page boundary has been
            // crossed
            if high != val & 0xFF00 {
                return Ok(1);
            }
        }
    };

    Ok(0)

}

#[cfg(test)]
mod addressing_modes_unit_tests {
    use tudelft_nes_ppu::Ppu;
    use super::*;

    use yare::parameterized;

    use crate::memory::{Memory, TestMemory};

    use crate::instruction_module::instructions::*;
    use crate::instruction_module::illegal_instructions::{self, *};
    use crate::instruction_module::parsing::InstructionFunction;
    use crate::instruction_module::parsing::InstructionMnemonic::{Legal, Illegal};

    fn setup_test_cpu(ram: [u8; 8]) -> MyCpu<TestMemory> {
        MyCpu::<TestMemory>::new(ram)
    }

    #[test]
    fn test_abs() {
        // Arrange
        let ram = [0xFF, 0x12, 0x34, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let test_cpu = setup_test_cpu(ram);

        // Act
        let result = abs(&test_cpu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0x3412);
    }

    #[test]
    fn test_abs_x() {
        // Arrange
        let ram = [0xFF, 0x01, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let mut test_cpu = setup_test_cpu(ram);
        test_cpu.registers.set_x(0xFE);

        // Act
        let result = abs_x(&test_cpu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0xFF);
    }

    #[test]
    fn test_abs_y() {
        // Arrange
        let ram = [0xFF, 0x01, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let mut test_cpu = setup_test_cpu(ram);
        test_cpu.registers.set_y(0xFE);

        // Act
        let result = abs_y(&test_cpu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0xFF);
    }

    #[test]
    fn test_imm() {
        // Arrange
        let ram = [0xFF, 0x01, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let mut test_cpu = setup_test_cpu(ram);
        test_cpu.registers.set_pc(0);

        // Act
        let result = imm(&test_cpu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1);
    }

    #[test]
    fn test_ind() {
        // Arrange
        let ram = [0xFF, 0x03, 0x00, 0xAA, 0xBB, 0xFF, 0xFF, 0xFF];
        let test_cpu = setup_test_cpu(ram);

        // Act
        let result = ind(&test_cpu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0xBBAA);
    }

    #[test]
    fn test_ind_x() {
        // Arrange
        let ram = [0xFF, 0x03, 0x00, 0xAA, 0xBB, 0xFF, 0xFF, 0xFF];
        let mut test_cpu = setup_test_cpu(ram);
        test_cpu.registers.set_x(0x01);

        // Act
        let result = ind_x(&test_cpu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0xFFBB);
    }

    #[test]
    fn test_ind_y() {
        // Arrange
        let ram = [0xFF, 0x03, 0x00, 0xAA, 0xBB, 0xFF, 0xFF, 0xFF];
        let mut test_cpu = setup_test_cpu(ram);
        test_cpu.registers.set_y(0x01);

        // Act
        let result = ind_y(&test_cpu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0xBBAB);
    }

    #[parameterized(
        // Check all addressing modes for ADC (all except indirect and relative are used here)
        adc_imm                 = {adc, 2, 2, AddressingMode::Imm,  Mnemonic::ADC, 0, 0},
        adc_zpg                 = {adc, 2, 3, AddressingMode::Zpg,  Mnemonic::ADC, 0, 0},
        adc_zpg_x               = {adc, 2, 4, AddressingMode::ZpgX, Mnemonic::ADC, 2, 0},
        adc_zpg_y               = {adc, 2, 4, AddressingMode::ZpgY, Mnemonic::ADC, 2, 0},
        adc_abs                 = {adc, 3, 4, AddressingMode::Abs,  Mnemonic::ADC, 0, 0},
        adc_abs_x_no_boundary   = {adc, 3, 4, AddressingMode::AbsX, Mnemonic::ADC, 0, 0},
        adc_abs_x_boundary      = {adc, 3, 4, AddressingMode::AbsX, Mnemonic::ADC, 2, 1},
        adc_abs_y_no_boundary   = {adc, 3, 4, AddressingMode::AbsY, Mnemonic::ADC, 0, 0},
        adc_abs_y_boundary      = {adc, 3, 4, AddressingMode::AbsY, Mnemonic::ADC, 2, 1},
        adc_ind_x               = {adc, 2, 6, AddressingMode::IndX, Mnemonic::ADC, 2, 0},
        adc_ind_y_no_boundary   = {adc, 2, 5, AddressingMode::IndY, Mnemonic::ADC, 5, 0},
        adc_ind_y_boundary      = {adc, 2, 5, AddressingMode::IndY, Mnemonic::ADC, 6, 1},
        // Check AbsX, AbsY and IndY for all the other instructions
        and_abs_x_no_boundary   = {and, 3, 4, AddressingMode::AbsX, Mnemonic::AND, 0, 0},
        and_abs_x_boundary      = {and, 3, 4, AddressingMode::AbsX, Mnemonic::AND, 2, 1},
        and_abs_y_no_boundary   = {and, 3, 4, AddressingMode::AbsY, Mnemonic::AND, 0, 0},
        and_abs_y_boundary      = {and, 3, 4, AddressingMode::AbsY, Mnemonic::AND, 2, 1},
        and_ind_y_no_boundary   = {and, 2, 5, AddressingMode::IndY, Mnemonic::AND, 5, 0},
        and_ind_y_boundary      = {and, 2, 5, AddressingMode::IndY, Mnemonic::AND, 6, 1},
        cmp_abs_x_no_boundary   = {cmp, 3, 4, AddressingMode::AbsX, Mnemonic::CMP, 0, 0},
        cmp_abs_x_boundary      = {cmp, 3, 4, AddressingMode::AbsX, Mnemonic::CMP, 2, 1},
        cmp_abs_y_no_boundary   = {cmp, 3, 4, AddressingMode::AbsY, Mnemonic::CMP, 0, 0},
        cmp_abs_y_boundary      = {cmp, 3, 4, AddressingMode::AbsY, Mnemonic::CMP, 2, 1},
        cmp_ind_y_no_boundary   = {cmp, 2, 5, AddressingMode::IndY, Mnemonic::CMP, 5, 0},
        cmp_ind_y_boundary      = {cmp, 2, 5, AddressingMode::IndY, Mnemonic::CMP, 6, 1},
        eor_abs_x_no_boundary   = {eor, 3, 4, AddressingMode::AbsX, Mnemonic::EOR, 0, 0},
        eor_abs_x_boundary      = {eor, 3, 4, AddressingMode::AbsX, Mnemonic::EOR, 2, 1},
        eor_abs_y_no_boundary   = {eor, 3, 4, AddressingMode::AbsY, Mnemonic::EOR, 0, 0},
        eor_abs_y_boundary      = {eor, 3, 4, AddressingMode::AbsY, Mnemonic::EOR, 2, 1},
        eor_ind_y_no_boundary   = {eor, 2, 5, AddressingMode::IndY, Mnemonic::EOR, 5, 0},
        eor_ind_y_boundary      = {eor, 2, 5, AddressingMode::IndY, Mnemonic::EOR, 6, 1},
        lda_abs_x_no_boundary   = {lda, 3, 4, AddressingMode::AbsX, Mnemonic::LDA, 0, 0},
        lda_abs_x_boundary      = {lda, 3, 4, AddressingMode::AbsX, Mnemonic::LDA, 2, 1},
        lda_abs_y_no_boundary   = {lda, 3, 4, AddressingMode::AbsY, Mnemonic::LDA, 0, 0},
        lda_abs_y_boundary      = {lda, 3, 4, AddressingMode::AbsY, Mnemonic::LDA, 2, 1},
        lda_ind_y_no_boundary   = {lda, 2, 5, AddressingMode::IndY, Mnemonic::LDA, 5, 0},
        lda_ind_y_boundary      = {lda, 2, 5, AddressingMode::IndY, Mnemonic::LDA, 6, 1},
        ldx_abs_y_no_boundary   = {ldx, 3, 4, AddressingMode::AbsY, Mnemonic::LDX, 0, 0},
        ldx_abs_y_boundary      = {ldx, 3, 4, AddressingMode::AbsY, Mnemonic::LDX, 2, 1},
        ldy_abs_x_no_boundary   = {ldy, 3, 4, AddressingMode::AbsX, Mnemonic::LDY, 0, 0},
        ldy_abs_x_boundary      = {ldy, 3, 4, AddressingMode::AbsX, Mnemonic::LDY, 2, 1},
        ora_abs_x_no_boundary   = {ora, 3, 4, AddressingMode::AbsX, Mnemonic::ORA, 0, 0},
        ora_abs_x_boundary      = {ora, 3, 4, AddressingMode::AbsX, Mnemonic::ORA, 2, 1},
        ora_abs_y_no_boundary   = {ora, 3, 4, AddressingMode::AbsY, Mnemonic::ORA, 0, 0},
        ora_abs_y_boundary      = {ora, 3, 4, AddressingMode::AbsY, Mnemonic::ORA, 2, 1},
        ora_ind_y_no_boundary   = {ora, 2, 5, AddressingMode::IndY, Mnemonic::ORA, 5, 0},
        ora_ind_y_boundary      = {ora, 2, 5, AddressingMode::IndY, Mnemonic::ORA, 6, 1},
        sbc_abs_x_no_boundary   = {sbc, 3, 4, AddressingMode::AbsX, Mnemonic::SBC, 0, 0},
        sbc_abs_x_boundary      = {sbc, 3, 4, AddressingMode::AbsX, Mnemonic::SBC, 2, 1},
        sbc_abs_y_no_boundary   = {sbc, 3, 4, AddressingMode::AbsY, Mnemonic::SBC, 0, 0},
        sbc_abs_y_boundary      = {sbc, 3, 4, AddressingMode::AbsY, Mnemonic::SBC, 2, 1},
        sbc_ind_y_no_boundary   = {sbc, 2, 5, AddressingMode::IndY, Mnemonic::SBC, 5, 0},
        sbc_ind_y_boundary      = {sbc, 2, 5, AddressingMode::IndY, Mnemonic::SBC, 6, 1},
        // STA is the only legal instruction where no cycles are added for page boundary crossings
        // in combination with the AbsX, AbsY and IndY addressing modes
        sta_abs_x_no_boundary   = {sta, 3, 4, AddressingMode::AbsX, Mnemonic::STA, 0, 0},
        sta_abs_x_boundary      = {sta, 3, 4, AddressingMode::AbsX, Mnemonic::STA, 2, 0},
        sta_abs_y_no_boundary   = {sta, 3, 4, AddressingMode::AbsY, Mnemonic::STA, 0, 0},
        sta_abs_y_boundary      = {sta, 3, 4, AddressingMode::AbsY, Mnemonic::STA, 2, 0},
        sta_ind_y_no_boundary   = {sta, 2, 5, AddressingMode::IndY, Mnemonic::STA, 5, 0},
        sta_ind_y_boundary      = {sta, 2, 5, AddressingMode::IndY, Mnemonic::STA, 6, 0},
    )]
    fn test_check_page_boundary_legal(fptr: InstructionFunction, instr_bytes: u8, instr_cycles: u8,
                                      argument: AddressingMode, mnemonic: Mnemonic,
                                      old_pc: u16, expected: u8) {
        // Arrange
        let ram = [0x00, 0xFE, 0x03, 0xFF, 0x03, 0xDD, 0x01, 0x03];
        let mut test_cpu = setup_test_cpu(ram);
        test_cpu.registers.set_pc(old_pc);
        test_cpu.registers.set_x(1);
        test_cpu.registers.set_y(1);
        let instruction = ParsedInstruction {
            instruction_fptr: fptr,
            argument: Some(argument),
            bytes: instr_bytes,
            cycles: instr_cycles,
            mnemonic: Legal(mnemonic),
        };

        // Act
        let result = check_page_boundary(&test_cpu, &instruction, old_pc);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }

    #[parameterized(
        bcc_branch_not_taken            = {bcc, Mnemonic::BCC, 0xF0, 0x0E, 0b0000_0001, 0},
        bcc_branch_taken_no_boundary    = {bcc, Mnemonic::BCC, 0xF0, 0x0D, 0b0000_0000, 1},
        bcc_branch_taken_boundary       = {bcc, Mnemonic::BCC, 0xF0, 0x0E, 0b0000_0000, 2},
        bcs_branch_not_taken            = {bcs, Mnemonic::BCS, 0xF0, 0x0E, 0b0000_0000, 0},
        bcs_branch_taken_no_boundary    = {bcs, Mnemonic::BCS, 0xF0, 0x0D, 0b0000_0001, 1},
        bcs_branch_taken_boundary       = {bcs, Mnemonic::BCS, 0xF0, 0x0E, 0b0000_0001, 2},
        beq_branch_not_taken            = {beq, Mnemonic::BEQ, 0xF0, 0x0E, 0b0000_0000, 0},
        beq_branch_taken_no_boundary    = {beq, Mnemonic::BEQ, 0xF0, 0x0D, 0b0000_0010, 1},
        beq_branch_taken_boundary       = {beq, Mnemonic::BEQ, 0xF0, 0x0E, 0b0000_0010, 2},
        bmi_branch_taken_no_boundary    = {bmi, Mnemonic::BMI, 0xF0, 0x0E, 0b0000_0000, 0},
        bmi_branch_taken_boundary       = {bmi, Mnemonic::BMI, 0xF0, 0x0D, 0b1000_0000, 1},
        bmi_branch_not_taken            = {bmi, Mnemonic::BMI, 0xF0, 0x0E, 0b1000_0000, 2},
        bne_branch_not_taken            = {bne, Mnemonic::BEQ, 0xF0, 0x0E, 0b0000_0010, 0},
        bne_branch_taken_no_boundary    = {bne, Mnemonic::BEQ, 0xF0, 0x0D, 0b0000_0000, 1},
        bne_branch_taken_boundary       = {bne, Mnemonic::BEQ, 0xF0, 0x0E, 0b0000_0000, 2},
        bpl_branch_taken_no_boundary    = {bpl, Mnemonic::BPL, 0xF0, 0x0E, 0b1000_0000, 0},
        bpl_branch_taken_boundary       = {bpl, Mnemonic::BPL, 0xF0, 0x0D, 0b0000_0000, 1},
        bpl_branch_not_taken            = {bpl, Mnemonic::BPL, 0xF0, 0x0E, 0b0000_0000, 2},
        bvc_branch_not_taken            = {bvc, Mnemonic::BVC, 0xF0, 0x0E, 0b0100_0000, 0},
        bvc_branch_taken_no_boundary    = {bvc, Mnemonic::BVC, 0xF0, 0x0D, 0b0000_0000, 1},
        bvc_branch_taken_boundary       = {bvc, Mnemonic::BVC, 0xF0, 0x0E, 0b0000_0000, 2},
        bvs_branch_taken_no_boundary    = {bvs, Mnemonic::BVS, 0xF0, 0x0E, 0b0000_0000, 0},
        bvs_branch_taken_boundary       = {bvs, Mnemonic::BVS, 0xF0, 0x0D, 0b0100_0000, 1},
        bvs_branch_not_taken            = {bvs, Mnemonic::BVS, 0xF0, 0x0E, 0b0100_0000, 2},
    )]
    fn test_check_boundary_branch_instructions(fptr: InstructionFunction, mnemonic: Mnemonic,
                                               old_pc: u16, rel_address: u8, sr: u8, expected: u8) {
        // Arrange
        let rom = include_bytes!("../../given_roms/nrom-test.nes");
        let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
        test_cpu.memory.write(old_pc + 1, rel_address).unwrap();
        test_cpu.registers.set_pc(old_pc);
        test_cpu.registers.set_sr(sr);
        // Fetch and decode
        let instruction = ParsedInstruction {
            instruction_fptr: fptr,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: Legal(mnemonic),
        };
        // Execute
        let argument: Option<u16> = match instruction.argument {
            Some(mode) => Some(get_addressing_mode_fn(mode, &test_cpu).unwrap()),
            None => None,
        };
        test_cpu.registers.increment_pc(instruction.bytes as u16).unwrap();
        (instruction.instruction_fptr)(&mut test_cpu, argument, &mut Option::<&mut Ppu>::None).unwrap();

        // Act
        let result = check_page_boundary(&test_cpu, &instruction, old_pc);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }

    #[parameterized(
        dcp_abs_x_no_boundary   = {dcp, 3, 7, AddressingMode::AbsX, IllegalMnemonic::DCP, 0, 0},
        dcp_abs_x_boundary      = {dcp, 3, 7, AddressingMode::AbsX, IllegalMnemonic::DCP, 2, 0},
        dcp_abs_y_no_boundary   = {dcp, 3, 7, AddressingMode::AbsY, IllegalMnemonic::DCP, 0, 0},
        dcp_abs_y_boundary      = {dcp, 3, 7, AddressingMode::AbsY, IllegalMnemonic::DCP, 2, 0},
        dcp_ind_y_no_boundary   = {dcp, 2, 8, AddressingMode::IndY, IllegalMnemonic::DCP, 5, 0},
        dcp_ind_y_boundary      = {dcp, 2, 8, AddressingMode::IndY, IllegalMnemonic::DCP, 6, 0},
        isc_abs_x_no_boundary   = {isc, 3, 7, AddressingMode::AbsX, IllegalMnemonic::ISC, 0, 0},
        isc_abs_x_boundary      = {isc, 3, 7, AddressingMode::AbsX, IllegalMnemonic::ISC, 2, 0},
        isc_abs_y_no_boundary   = {isc, 3, 7, AddressingMode::AbsY, IllegalMnemonic::ISC, 0, 0},
        isc_abs_y_boundary      = {isc, 3, 7, AddressingMode::AbsY, IllegalMnemonic::ISC, 2, 0},
        isc_ind_y_no_boundary   = {isc, 2, 8, AddressingMode::IndY, IllegalMnemonic::ISC, 5, 0},
        isc_ind_y_boundary      = {isc, 2, 8, AddressingMode::IndY, IllegalMnemonic::ISC, 6, 0},
        las_abs_y_no_boundary   = {las, 3, 4, AddressingMode::AbsY, IllegalMnemonic::LAS, 0, 0},
        las_abs_y_boundary      = {las, 3, 4, AddressingMode::AbsY, IllegalMnemonic::LAS, 2, 1},
        lax_abs_y_no_boundary   = {lax, 3, 4, AddressingMode::AbsY, IllegalMnemonic::LAX, 0, 0},
        lax_abs_y_boundary      = {lax, 3, 4, AddressingMode::AbsY, IllegalMnemonic::LAX, 2, 1},
        lax_ind_y_no_boundary   = {lax, 2, 5, AddressingMode::IndY, IllegalMnemonic::LAX, 5, 0},
        lax_ind_y_boundary      = {lax, 2, 5, AddressingMode::IndY, IllegalMnemonic::LAX, 6, 1},
        rla_abs_x_no_boundary   = {rla, 3, 7, AddressingMode::AbsX, IllegalMnemonic::RLA, 0, 0},
        rla_abs_x_boundary      = {rla, 3, 7, AddressingMode::AbsX, IllegalMnemonic::RLA, 2, 0},
        rla_abs_y_no_boundary   = {rla, 3, 7, AddressingMode::AbsY, IllegalMnemonic::RLA, 0, 0},
        rla_abs_y_boundary      = {rla, 3, 7, AddressingMode::AbsY, IllegalMnemonic::RLA, 2, 0},
        rla_ind_y_no_boundary   = {rla, 2, 8, AddressingMode::IndY, IllegalMnemonic::RLA, 5, 0},
        rla_ind_y_boundary      = {rla, 2, 8, AddressingMode::IndY, IllegalMnemonic::RLA, 6, 0},
        rra_abs_x_no_boundary   = {rra, 3, 7, AddressingMode::AbsX, IllegalMnemonic::RRA, 0, 0},
        rra_abs_x_boundary      = {rra, 3, 7, AddressingMode::AbsX, IllegalMnemonic::RRA, 2, 0},
        rra_abs_y_no_boundary   = {rra, 3, 7, AddressingMode::AbsY, IllegalMnemonic::RRA, 0, 0},
        rra_abs_y_boundary      = {rra, 3, 7, AddressingMode::AbsY, IllegalMnemonic::RRA, 2, 0},
        rra_ind_y_no_boundary   = {rra, 2, 8, AddressingMode::IndY, IllegalMnemonic::RRA, 5, 0},
        rra_ind_y_boundary      = {rra, 2, 8, AddressingMode::IndY, IllegalMnemonic::RRA, 6, 0},
        sha_ind_y_no_boundary   = {sha, 2, 6, AddressingMode::IndY, IllegalMnemonic::SHA, 5, 0},
        sha_ind_y_boundary      = {sha, 2, 6, AddressingMode::IndY, IllegalMnemonic::SHA, 6, 0},
        shx_abs_y_no_boundary   = {shx, 2, 5, AddressingMode::AbsY, IllegalMnemonic::SHX, 5, 0},
        shx_abs_y_boundary      = {shx, 2, 5, AddressingMode::AbsY, IllegalMnemonic::SHX, 6, 0},
        shy_abs_y_no_boundary   = {shy, 2, 5, AddressingMode::AbsX, IllegalMnemonic::SHY, 5, 0},
        shy_abs_y_boundary      = {shy, 2, 5, AddressingMode::AbsX, IllegalMnemonic::SHY, 6, 0},
        slo_abs_x_no_boundary   = {slo, 3, 7, AddressingMode::AbsX, IllegalMnemonic::SLO, 0, 0},
        slo_abs_x_boundary      = {slo, 3, 7, AddressingMode::AbsX, IllegalMnemonic::SLO, 2, 0},
        slo_abs_y_no_boundary   = {slo, 3, 7, AddressingMode::AbsY, IllegalMnemonic::SLO, 0, 0},
        slo_abs_y_boundary      = {slo, 3, 7, AddressingMode::AbsY, IllegalMnemonic::SLO, 2, 0},
        slo_ind_y_no_boundary   = {slo, 2, 8, AddressingMode::IndY, IllegalMnemonic::SLO, 5, 0},
        slo_ind_y_boundary      = {slo, 2, 8, AddressingMode::IndY, IllegalMnemonic::SLO, 6, 0},
        sre_abs_x_no_boundary   = {sre, 3, 7, AddressingMode::AbsX, IllegalMnemonic::SRE, 0, 0},
        sre_abs_x_boundary      = {sre, 3, 7, AddressingMode::AbsX, IllegalMnemonic::SRE, 2, 0},
        sre_abs_y_no_boundary   = {sre, 3, 7, AddressingMode::AbsY, IllegalMnemonic::SRE, 0, 0},
        sre_abs_y_boundary      = {sre, 3, 7, AddressingMode::AbsY, IllegalMnemonic::SRE, 2, 0},
        sre_ind_y_no_boundary   = {sre, 2, 8, AddressingMode::IndY, IllegalMnemonic::SRE, 5, 0},
        sre_ind_y_boundary      = {sre, 2, 8, AddressingMode::IndY, IllegalMnemonic::SRE, 6, 0},
        tas_abs_y_no_boundary   = {tas, 3, 5, AddressingMode::AbsY, IllegalMnemonic::TAS, 0, 0},
        tas_abs_y_boundary      = {tas, 3, 5, AddressingMode::AbsY, IllegalMnemonic::TAS, 2, 0},
        nop_no_boundary         = {illegal_instructions::nop, 3, 4, AddressingMode::AbsX, IllegalMnemonic::NOP, 0, 0},
        nop_boundary            = {illegal_instructions::nop, 3, 4, AddressingMode::AbsX, IllegalMnemonic::NOP, 2, 1},
    )]
    fn test_check_page_boundary_illegal(fptr: InstructionFunction, instr_bytes: u8, instr_cycles: u8,
                                      argument: AddressingMode, mnemonic: IllegalMnemonic,
                                      old_pc: u16, expected: u8) {
        // Arrange
        let ram = [0x00, 0xFE, 0x03, 0xFF, 0x03, 0xDD, 0x01, 0x03];
        let mut test_cpu = setup_test_cpu(ram);
        test_cpu.registers.set_pc(old_pc);
        test_cpu.registers.set_x(1);
        test_cpu.registers.set_y(1);
        let instruction = ParsedInstruction {
            instruction_fptr: fptr,
            argument: Some(argument),
            bytes: instr_bytes,
            cycles: instr_cycles,
            mnemonic: Illegal(mnemonic),
        };

        // Act
        let result = check_page_boundary(&test_cpu, &instruction, old_pc);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }
}
