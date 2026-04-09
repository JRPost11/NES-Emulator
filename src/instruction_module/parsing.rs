use tudelft_nes_ppu::Ppu;

use crate::cpu::MyCpu;
use crate::error::CpuError;
use crate::instruction_module::addressing_modes::AddressingMode;
use crate::instruction_module::illegal_instructions::{self, IllegalMnemonic};
use crate::instruction_module::instructions::{self, Mnemonic};
use crate::memory::{Memory, MemoryInterface};

pub type InstructionFunction = fn(&mut MyCpu<Memory>, Option<u16>, &mut Option<&mut Ppu>) -> Result<(), CpuError>;

#[derive(Debug, PartialEq)]
pub enum InstructionMnemonic {
    Legal(Mnemonic),
    Illegal(IllegalMnemonic),
}

impl PartialEq<Mnemonic> for InstructionMnemonic {
    fn eq(&self, other: &Mnemonic) -> bool {
        match self {
            InstructionMnemonic::Legal(mnemonic) => mnemonic == other,
            _ => false,
        }
    }
}

impl PartialEq<IllegalMnemonic> for InstructionMnemonic {
    fn eq(&self, other: &IllegalMnemonic) -> bool {
        match self {
            InstructionMnemonic::Illegal(mnemonic) => mnemonic == other,
            _ => false,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ParsedInstruction {
    /// Function pointer to the instruction
    pub instruction_fptr: InstructionFunction,

    /// Function pointer to the addressing mode function
    pub argument: Option<AddressingMode>,

    /// Store how many bytes the instruction is long
    pub bytes: u8,

    /// Stores how long the instruction takes to execute
    pub cycles: u8,

    /// Stores the mnemonic for debugging and testing purposes
    pub mnemonic: InstructionMnemonic,
}

impl ParsedInstruction {
    /// Parsed instructions get initially initialized to a NOP
    pub fn new() -> ParsedInstruction {
        ParsedInstruction {
            instruction_fptr: instructions::nop,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::NOP),
        }
    }
}

impl Default for ParsedInstruction {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the `ParsedInstruction`
pub fn decode<M: MemoryInterface>(cpu: &MyCpu<M>) -> Result<ParsedInstruction, CpuError> {
    // Do not need to use cpu.cpu_read since instructions cannot be in the controller or ppu registers.
    let opcode = cpu.memory.read(cpu.registers.fetch_pc())?;

    match opcode {
        /* ------------------
        -- ADC instruction --
        ------------------ */
        0x6D => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),
        0x7D => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),
        0x79 => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),
        0x69 => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),
        0x61 => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),
        0x71 => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),
        0x65 => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),
        0x75 => Ok(ParsedInstruction {
            instruction_fptr: instructions::adc,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ADC),
        }),

        /* ------------------
        -- AND instruction --
        ------------------ */
        0x2D => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),
        0x3D => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),
        0x39 => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),
        0x29 => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),
        0x21 => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),
        0x31 => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),
        0x25 => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),
        0x35 => Ok(ParsedInstruction {
            instruction_fptr: instructions::and,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::AND),
        }),

        /* ------------------
        -- ASL instruction --
        ------------------ */
        0x0E => Ok(ParsedInstruction {
            instruction_fptr: instructions::asl,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ASL),
        }),
        0x1E => Ok(ParsedInstruction {
            instruction_fptr: instructions::asl,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ASL),
        }),
        0x0A => Ok(ParsedInstruction {
            instruction_fptr: instructions::asl,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ASL),
        }),
        0x06 => Ok(ParsedInstruction {
            instruction_fptr: instructions::asl,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ASL),
        }),
        0x16 => Ok(ParsedInstruction {
            instruction_fptr: instructions::asl,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ASL),
        }),

        /* ------------------
        -- BCC instruction --
        ------------------ */
        0x90 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bcc,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BCC),
        }),

        /* ------------------
        -- BCS instruction --
        ------------------ */
        0xB0 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bcs,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BCS),
        }),

        /* ------------------
        -- BEQ instruction --
        ------------------ */
        0xF0 => Ok(ParsedInstruction {
            instruction_fptr: instructions::beq,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BEQ),
        }),

        /* ------------------
        -- BIT instruction --
        ------------------ */
        0x2C => Ok(ParsedInstruction {
            instruction_fptr: instructions::bit,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BIT),
        }),
        0x24 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bit,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BIT),
        }),

        /* ------------------
        -- BMI instruction --
        ------------------ */
        0x30 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bmi,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BMI),
        }),

        /* ------------------
        -- BNE instruction --
        ------------------ */
        0xD0 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bne,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BNE),
        }),

        /* ------------------
        -- BPL instruction --
        ------------------ */
        0x10 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bpl,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BPL),
        }),

        /* ------------------
        -- BRK instruction --
        ------------------ */
        0x00 => Ok(ParsedInstruction {
            instruction_fptr: instructions::brk,
            argument: None,
            bytes: 1,
            cycles: 7,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BRK),
        }),

        /* ------------------
        -- BVC instruction --
        ------------------ */
        0x50 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bvc,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BVC),
        }),

        /* ------------------
        -- BVS instruction --
        ------------------ */
        0x70 => Ok(ParsedInstruction {
            instruction_fptr: instructions::bvs,
            argument: Some(AddressingMode::Rel),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BVS),
        }),

        /* ------------------
        -- CLC instruction --
        ------------------ */
        0x18 => Ok(ParsedInstruction {
            instruction_fptr: instructions::clc,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CLC),
        }),

        /* ------------------
        -- CLD instruction --
        ------------------ */
        0xD8 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cld,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CLD),
        }),

        /* ------------------
        -- CLI instruction --
        ------------------ */
        0x58 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cli,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CLI),
        }),

        /* ------------------
        -- CLV instruction --
        ------------------ */
        0xB8 => Ok(ParsedInstruction {
            instruction_fptr: instructions::clv,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CLV),
        }),

        /* ------------------
        -- CMP instruction --
        ------------------ */
        0xCD => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),
        0xDD => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),
        0xD9 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),
        0xC9 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),
        0xC1 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),
        0xD1 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),
        0xC5 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),
        0xD5 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cmp,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CMP),
        }),

        /* ------------------
        -- CPX instruction --
        ------------------ */
        0xEC => Ok(ParsedInstruction {
            instruction_fptr: instructions::cpx,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CPX),
        }),
        0xE0 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cpx,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CPX),
        }),
        0xE4 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cpx,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CPX),
        }),

        /* ------------------
        -- CPY instruction --
        ------------------ */
        0xCC => Ok(ParsedInstruction {
            instruction_fptr: instructions::cpy,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CPY),
        }),
        0xC0 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cpy,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CPY),
        }),
        0xC4 => Ok(ParsedInstruction {
            instruction_fptr: instructions::cpy,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::CPY),
        }),

        /* ------------------
        -- DEC instruction --
        ------------------ */
        0xCE => Ok(ParsedInstruction {
            instruction_fptr: instructions::dec,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::DEC),
        }),
        0xDE => Ok(ParsedInstruction {
            instruction_fptr: instructions::dec,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::DEC),
        }),
        0xC6 => Ok(ParsedInstruction {
            instruction_fptr: instructions::dec,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::DEC),
        }),
        0xD6 => Ok(ParsedInstruction {
            instruction_fptr: instructions::dec,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::DEC),
        }),

        /* ------------------
        -- DEX instruction --
        ------------------ */
        0xCA => Ok(ParsedInstruction {
            instruction_fptr: instructions::dex,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::DEX),
        }),

        /* ------------------
        -- DEY instruction --
        ------------------ */
        0x88 => Ok(ParsedInstruction {
            instruction_fptr: instructions::dey,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::DEY),
        }),

        /* ------------------
        -- EOR instruction --
        ------------------ */
        0x4D => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),
        0x5D => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),
        0x59 => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),
        0x49 => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),
        0x41 => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),
        0x51 => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),
        0x45 => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),
        0x55 => Ok(ParsedInstruction {
            instruction_fptr: instructions::eor,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::EOR),
        }),

        /* ------------------
        -- INC instruction --
        ------------------ */
        0xEE => Ok(ParsedInstruction {
            instruction_fptr: instructions::inc,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::INC),
        }),
        0xFE => Ok(ParsedInstruction {
            instruction_fptr: instructions::inc,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::INC),
        }),
        0xE6 => Ok(ParsedInstruction {
            instruction_fptr: instructions::inc,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::INC),
        }),
        0xF6 => Ok(ParsedInstruction {
            instruction_fptr: instructions::inc,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::INC),
        }),

        /* ------------------
        -- INX instruction --
        ------------------ */
        0xE8 => Ok(ParsedInstruction {
            instruction_fptr: instructions::inx,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::INX),
        }),

        /* ------------------
        -- INY instruction --
        ------------------ */
        0xC8 => Ok(ParsedInstruction {
            instruction_fptr: instructions::iny,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::INY),
        }),

        /* ------------------
        -- JMP instruction --
        ------------------ */
        0x4C => Ok(ParsedInstruction {
            instruction_fptr: instructions::jmp,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::JMP),
        }),
        0x6C => Ok(ParsedInstruction {
            instruction_fptr: instructions::jmp,
            argument: Some(AddressingMode::Ind),
            bytes: 3,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::JMP),
        }),

        /* ------------------
        -- JSR instruction --
        ------------------ */
        0x20 => Ok(ParsedInstruction {
            instruction_fptr: instructions::jsr,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::JSR),
        }),

        /* ------------------
        -- LDA instruction --
        ------------------ */
        0xAD => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),
        0xBD => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),
        0xB9 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),
        0xA9 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),
        0xA1 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),
        0xB1 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),
        0xA5 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),
        0xB5 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lda,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDA),
        }),

        /* ------------------
        -- LDX instruction --
        ------------------ */
        0xAE => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldx,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDX),
        }),
        0xBE => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldx,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDX),
        }),
        0xA2 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldx,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDX),
        }),
        0xA6 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldx,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDX),
        }),
        0xB6 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldx,
            argument: Some(AddressingMode::ZpgY),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDX),
        }),

        /* ------------------
        -- LDY instruction --
        ------------------ */
        0xAC => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldy,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDY),
        }),
        0xBC => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldy,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDY),
        }),
        0xA0 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldy,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDY),
        }),
        0xA4 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldy,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDY),
        }),
        0xB4 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ldy,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LDY),
        }),

        /* ------------------
        -- LSR instruction --
        ------------------ */
        0x4E => Ok(ParsedInstruction {
            instruction_fptr: instructions::lsr,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LSR),
        }),
        0x5E => Ok(ParsedInstruction {
            instruction_fptr: instructions::lsr,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LSR),
        }),
        0x4A => Ok(ParsedInstruction {
            instruction_fptr: instructions::lsr,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LSR),
        }),
        0x46 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lsr,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LSR),
        }),
        0x56 => Ok(ParsedInstruction {
            instruction_fptr: instructions::lsr,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::LSR),
        }),

        /* ------------------
        -- NOP instruction --
        ------------------ */
        0xEA => Ok(ParsedInstruction {
            instruction_fptr: instructions::nop,
            // Implied
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::NOP),
        }),

        /* ------------------
        -- ORA instruction --
        ------------------ */
        0x0D => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),
        0x1D => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),
        0x19 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),
        0x09 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),
        0x01 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),
        0x11 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),
        0x05 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),
        0x15 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ora,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ORA),
        }),

        /* ------------------
        -- PHA instruction --
        ------------------ */
        0x48 => Ok(ParsedInstruction {
            instruction_fptr: instructions::pha,
            argument: None,
            bytes: 1,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::PHA),
        }),

        /* ------------------
        -- PHP instruction --
        ------------------ */
        0x08 => Ok(ParsedInstruction {
            instruction_fptr: instructions::php,
            argument: None,
            bytes: 1,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::PHP),
        }),

        /* ------------------
        -- PLA instruction --
        ------------------ */
        0x68 => Ok(ParsedInstruction {
            instruction_fptr: instructions::pla,
            argument: None,
            bytes: 1,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::PLA),
        }),

        /* ------------------
        -- PLP instruction --
        ------------------ */
        0x28 => Ok(ParsedInstruction {
            instruction_fptr: instructions::plp,
            argument: None,
            bytes: 1,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::PLP),
        }),

        /* ------------------
        -- ROL instruction --
        ------------------ */
        0x2E => Ok(ParsedInstruction {
            instruction_fptr: instructions::rol,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROL),
        }),
        0x3E => Ok(ParsedInstruction {
            instruction_fptr: instructions::rol,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROL),
        }),
        0x2A => Ok(ParsedInstruction {
            instruction_fptr: instructions::rol,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROL),
        }),
        0x26 => Ok(ParsedInstruction {
            instruction_fptr: instructions::rol,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROL),
        }),
        0x36 => Ok(ParsedInstruction {
            instruction_fptr: instructions::rol,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROL),
        }),

        /* ------------------
        -- ROR instruction --
        ------------------ */
        0x6E => Ok(ParsedInstruction {
            instruction_fptr: instructions::ror,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROR),
        }),
        0x7E => Ok(ParsedInstruction {
            instruction_fptr: instructions::ror,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROR),
        }),
        0x6A => Ok(ParsedInstruction {
            instruction_fptr: instructions::ror,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROR),
        }),
        0x66 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ror,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROR),
        }),
        0x76 => Ok(ParsedInstruction {
            instruction_fptr: instructions::ror,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::ROR),
        }),

        /* ------------------
        -- RTI instruction --
        ------------------ */
        0x40 => Ok(ParsedInstruction {
            instruction_fptr: instructions::rti,
            argument: None,
            bytes: 1,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::RTI),
        }),

        /* ------------------
        -- RTS instruction --
        ------------------ */
        0x60 => Ok(ParsedInstruction {
            instruction_fptr: instructions::rts,
            argument: None,
            bytes: 1,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::RTS),
        }),

        /* ------------------
        -- SBC instruction --
        ------------------ */
        0xED => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),
        0xFD => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),
        0xF9 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),
        0xE9 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),
        0xE1 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),
        0xF1 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),
        0xE5 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),
        0xF5 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sbc,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SBC),
        }),

        /* ------------------
        -- SEC instruction --
        ------------------ */
        0x38 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sec,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SEC),
        }),

        /* ------------------
        -- SED instruction --
        ------------------ */
        0xF8 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sed,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SED),
        }),

        /* ------------------
        -- SEI instruction --
        ------------------ */
        0x78 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sei,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::SEI),
        }),

        /* ------------------
        -- STA instruction --
        ------------------ */
        0x8D => Ok(ParsedInstruction {
            instruction_fptr: instructions::sta,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STA),
        }),
        0x9D => Ok(ParsedInstruction {
            instruction_fptr: instructions::sta,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STA),
        }),
        0x99 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sta,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 5,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STA),
        }),
        0x81 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sta,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STA),
        }),
        0x91 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sta,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STA),
        }),
        0x85 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sta,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STA),
        }),
        0x95 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sta,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STA),
        }),

        /* ------------------
        -- STX instruction --
        ------------------ */
        0x8E => Ok(ParsedInstruction {
            instruction_fptr: instructions::stx,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STX),
        }),
        0x86 => Ok(ParsedInstruction {
            instruction_fptr: instructions::stx,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STX),
        }),
        0x96 => Ok(ParsedInstruction {
            instruction_fptr: instructions::stx,
            argument: Some(AddressingMode::ZpgY),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STX),
        }),

        /* ------------------
        -- STY instruction --
        ------------------ */
        0x8C => Ok(ParsedInstruction {
            instruction_fptr: instructions::sty,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STY),
        }),
        0x84 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sty,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STY),
        }),
        0x94 => Ok(ParsedInstruction {
            instruction_fptr: instructions::sty,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::STY),
        }),

        /* ------------------
        -- TAX instruction --
        ------------------ */
        0xAA => Ok(ParsedInstruction {
            instruction_fptr: instructions::tax,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::TAX),
        }),

        /* ------------------
        -- TAY instruction --
        ------------------ */
        0xA8 => Ok(ParsedInstruction {
            instruction_fptr: instructions::tay,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::TAY),
        }),

        /* ------------------
        -- TSX instruction --
        ------------------ */
        0xBA => Ok(ParsedInstruction {
            instruction_fptr: instructions::tsx,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::TSX),
        }),

        /* ------------------
        -- TXA instruction --
        ------------------ */
        0x8A => Ok(ParsedInstruction {
            instruction_fptr: instructions::txa,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::TXA),
        }),

        /* ------------------
        -- TXS instruction --
        ------------------ */
        0x9A => Ok(ParsedInstruction {
            instruction_fptr: instructions::txs,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::TXS),
        }),

        /* ------------------
        -- TYA instruction --
        ------------------ */
        0x98 => Ok(ParsedInstruction {
            instruction_fptr: instructions::tya,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::TYA),
        }),

        /* -----------------------
        -- Illegal Instructions --
        ----------------------- */

        /* ------------------
        -- ALR instruction --
        ------------------ */
        0x4B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::alr,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ALR),
        }),

        /* ------------------
        -- ANC instruction --
        ------------------ */
        0x0B | 0x2B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::anc,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ANC),
        }),

        /* ------------------
        -- ANE instruction --
        ------------------ */
        0x8B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::ane,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ANE),
        }),

        /* ------------------
        -- ARR instruction --
        ------------------ */
        0x6B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::arr,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ARR),
        }),

        /* ------------------
        -- DCP instruction --
        ------------------ */
        0xCF => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::dcp,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        }),
        0xDF => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::dcp,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        }),
        0xDB => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::dcp,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        }),
        0xC3 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::dcp,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        }),
        0xD3 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::dcp,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        }),
        0xC7 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::dcp,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        }),
        0xD7 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::dcp,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::DCP),
        }),

        /* ------------------
        -- ISC instruction --
        ------------------ */
        0xEF => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::isc,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        }),
        0xFF => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::isc,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        }),
        0xFB => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::isc,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        }),
        0xE3 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::isc,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        }),
        0xF3 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::isc,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        }),
        0xE7 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::isc,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        }),
        0xF7 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::isc,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::ISC),
        }),

        /* ------------------
        -- LAS instruction --
        ------------------ */
        0xBB => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::las,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LAS),
        }),

        /* ------------------
        -- LAX instruction --
        ------------------ */
        0xAF => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::lax,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LAX),
        }),
        0xBF => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::lax,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LAX),
        }),
        0xA3 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::lax,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LAX),
        }),
        0xB3 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::lax,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LAX),
        }),
        0xA7 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::lax,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LAX),
        }),
        0xB7 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::lax,
            argument: Some(AddressingMode::ZpgY),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LAX),
        }),

        /* ------------------
        -- LXA instruction --
        ------------------ */
        0xAB => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::lxa,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::LXA),
        }),

        /* ------------------
        -- RLA instruction --
        ------------------ */
        0x2F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rla,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        }),
        0x3F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rla,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        }),
        0x3B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rla,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        }),
        0x23 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rla,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        }),
        0x33 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rla,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        }),
        0x27 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rla,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        }),
        0x37 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rla,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RLA),
        }),

        /* ------------------
        -- RRA instruction --
        ------------------ */
        0x6F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rra,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        }),
        0x7F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rra,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        }),
        0x7B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rra,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        }),
        0x63 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rra,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        }),
        0x73 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rra,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        }),
        0x67 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rra,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        }),
        0x77 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::rra,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::RRA),
        }),

        /* ------------------
        -- SAX instruction --
        ------------------ */
        0x8F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sax,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SAX),
        }),
        0x83 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sax,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SAX),
        }),
        0x87 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sax,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SAX),
        }),
        0x97 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sax,
            argument: Some(AddressingMode::ZpgY),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SAX),
        }),

        /* ------------------
        -- SBX instruction --
        ------------------ */
        0xCB => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sbx,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SBX),
        }),

        /* ------------------
        -- SHA instruction --
        ------------------ */
        0x9F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sha,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SHA),
        }),
        0x93 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sha,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SHA),
        }),

        /* ------------------
        -- SHX instruction --
        ------------------ */
        0x9E => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::shx,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SHX),
        }),

        /* ------------------
        -- SHY instruction --
        ------------------ */
        0x9C => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::shy,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SHY),
        }),

        /* ------------------
        -- SLO instruction --
        ------------------ */
        0x0F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::slo,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        }),
        0x1F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::slo,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        }),
        0x1B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::slo,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        }),
        0x03 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::slo,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        }),
        0x13 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::slo,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        }),
        0x07 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::slo,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        }),
        0x17 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::slo,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SLO),
        }),

        /* ------------------
        -- SRE instruction --
        ------------------ */
        0x4F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sre,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        }),
        0x5F => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sre,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        }),
        0x5B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sre,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 7,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        }),
        0x43 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sre,
            argument: Some(AddressingMode::IndX),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        }),
        0x53 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sre,
            argument: Some(AddressingMode::IndY),
            bytes: 2,
            cycles: 8,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        }),
        0x47 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sre,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        }),
        0x57 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::sre,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 6,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::SRE),
        }),

        /* ------------------
        -- TAS instruction --
        ------------------ */
        0x9B => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::tas,
            argument: Some(AddressingMode::AbsY),
            bytes: 3,
            cycles: 5,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::TAS),
        }),

        /* ------------------
        -- USBC instruction --
        ------------------ */
        0xEB => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::usbc,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::USBC),
        }),

        /* ------------------
        -- NOP instruction --
        ------------------ */
        0x0C => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::nop,
            argument: Some(AddressingMode::Abs),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::NOP),
        }),
        0x1C | 0x3C | 0x5C | 0x7C | 0xDC | 0xFC => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::nop,
            argument: Some(AddressingMode::AbsX),
            bytes: 3,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::NOP),
        }),
        0x80 | 0x82 | 0x89 | 0xC2 | 0xE2 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::nop,
            argument: Some(AddressingMode::Imm),
            bytes: 2,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::NOP),
        }),
        0x1A | 0x3A | 0x5A | 0x7A | 0xDA | 0xFA => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::nop,
            argument: None,
            bytes: 1,
            cycles: 2,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::NOP),
        }),
        0x04 | 0x44 | 0x64 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::nop,
            argument: Some(AddressingMode::Zpg),
            bytes: 2,
            cycles: 3,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::NOP),
        }),
        0x14 | 0x34 | 0x54 | 0x74 | 0xD4 | 0xF4 => Ok(ParsedInstruction {
            instruction_fptr: illegal_instructions::nop,
            argument: Some(AddressingMode::ZpgX),
            bytes: 2,
            cycles: 4,
            mnemonic: InstructionMnemonic::Illegal(IllegalMnemonic::NOP),
        }),

        _ => Err(CpuError::UnknownOpcode {
            pc: cpu.registers.fetch_pc(),
            opcode,
        }),
    }
}