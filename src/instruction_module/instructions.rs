use tudelft_nes_ppu::Ppu;

use crate::cpu::GenericCpu;
use crate::error::{CpuError, InstructionError};
use crate::register::StatusFlags;

#[derive(PartialEq, Debug)]
pub enum Mnemonic {
    ADC,
    AND,
    ASL,
    BCC,
    BCS,
    BEQ,
    BIT,
    BMI,
    BNE,
    BPL,
    BRK,
    BVC,
    BVS,
    CLC,
    CLD,
    CLI,
    CLV,
    CMP,
    CPX,
    CPY,
    DEC,
    DEX,
    DEY,
    EOR,
    INC,
    INX,
    INY,
    JMP,
    JSR,
    LDA,
    LDX,
    LDY,
    LSR,
    NOP,
    ORA,
    PHA,
    PHP,
    PLA,
    PLP,
    ROL,
    ROR,
    RTI,
    RTS,
    SBC,
    SEC,
    SED,
    SEI,
    STA,
    STX,
    STY,
    TAX,
    TAY,
    TSX,
    TXA,
    TXS,
    TYA,
}

/* ---------------
-- Instructions --
--------------- */

/* -- Add Memory to Accumulator with Carry -- */
pub fn adc(
    cpu: &mut impl GenericCpu,
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "ADC".to_string(),
            })?
        }
    };

    // Get the carry
    let carry = cpu.get_registers().get_status_flag(StatusFlags::Carry);

    // Read the value from memory and the addresses
    let value_mem = cpu.cpu_read(address, ppu)?;
    let value_acc = cpu.get_registers().fetch_ac();

    // Calculate the sum of the three parts
    let value: u16 = value_mem as u16 + value_acc as u16 + carry as u16;

    // Check for the carry
    let c = value & 0x0100 == 0x0100;
    // Check for overflow (positive + positive = negative or negative + negative = positive)
    let v =
        (value_mem & 0x80) == (value_acc & 0x80) && (value_mem & 0x80) != ((value as u8) & 0x80);

    // Store the result
    cpu.get_registers().set_ac(value as u8);

    // Set the relevant flags
    cpu.get_registers().set_c_status_flag(c);
    cpu.get_registers().set_v_status_flag(v);
    cpu.get_registers().set_zn_status_flags(value as u8);

    Ok(())
}

/* -- AND Memory with Accumulator -- */
pub fn and(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "AND".to_string(),
            })?
        }
    };

    // Read values from memory and the register and do AND operation
    let value = cpu.cpu_read(address, ppu)? & cpu.get_registers().fetch_ac();
    // Store result in the accumulator
    cpu.get_registers().set_ac(value);
    // (Re)set the relevant flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Shift Left One bit (Memory or Accumulator) -- */
pub fn asl(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    match argument {
        Some(address) => {
            // Read the value from memory
            let value = cpu.cpu_read(address, ppu)?;
            // Store the MSB
            let carry = value & 0x80 == 0x80;
            // Shift the value on left and shift the old carry in
            let value = value << 1;

            // Store result
            cpu.cpu_write(address, value, ppu)?;
            // (Re)set the relevant flags
            cpu.get_registers().set_c_status_flag(carry);
            cpu.get_registers().set_zn_status_flags(value);
        }
        None => {
            // Read the value from the accumulator
            let value = cpu.get_registers().fetch_ac();
            // Store the MSB
            let carry = value & 0x80 == 0x80;
            // Shift one left
            let value = value << 1;

            // Store result
            cpu.get_registers().set_ac(value);
            // (Re)set the relevant flags
            cpu.get_registers().set_c_status_flag(carry);
            cpu.get_registers().set_zn_status_flags(value);
        }
    }

    Ok(())
}

/* -- Branch on Carry Clear -- */
pub fn bcc(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if carry flag is zero
    if cpu.get_registers().get_status_flag(StatusFlags::Carry) == 0 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BCC".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Branch on Carry Set -- */
pub fn bcs(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if carry flag is one
    if cpu.get_registers().get_status_flag(StatusFlags::Carry) == 1 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BCS".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Branch on Result Zero -- */
pub fn beq(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if zero flag is one
    if cpu.get_registers().get_status_flag(StatusFlags::Zero) == 1 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BEQ".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Test Bits in Memory with Accumulator -- */
pub fn bit(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "BIT".to_string(),
            })?
        }
    };

    // Read the value from memory
    let value = cpu.cpu_read(address, ppu)?;
    let result = value & cpu.get_registers().fetch_ac();

    // Set the zero flag the result is equal to zero
    cpu.get_registers().set_z_status_flag(result == 0);
    // Set the overflow flag if bit 6 is one
    cpu.get_registers().set_v_status_flag(value & 0x40 == 0x40);
    // Set the negative flag if bit 7 is one
    cpu.get_registers().set_n_status_flag(value & 0x80 == 0x80);

    Ok(())
}

/* -- Branch on Result Minus -- */
pub fn bmi(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if negative flag is one
    if cpu.get_registers().get_status_flag(StatusFlags::Negative) == 1 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BMI".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Branch on Result not Zero -- */
pub fn bne(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if zero flag is zero
    if cpu.get_registers().get_status_flag(StatusFlags::Zero) == 0 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BNE".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Branch on Result Plus -- */
pub fn bpl(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if negative flag is zero
    if cpu.get_registers().get_status_flag(StatusFlags::Negative) == 0 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BPL".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Force Break -- */
pub fn brk(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "BRK".to_string(),
        })?
    }

    // Fetch and increase the pc
    let new_pc = cpu.get_registers().fetch_pc() + 1; // + 2 in total
    // Split the pc into two bytes
    let pch = (new_pc >> 8) as u8;
    let pcl = (new_pc & 0xFF) as u8;
    // Push the pc unto the stack
    cpu.push_to_stack(pch, ppu)?;
    cpu.push_to_stack(pcl, ppu)?;

    // Push the Status Register (p) unto the stack, with the B flag set
    let status_register = cpu.get_registers().fetch_sr() | 0b0001_0000;
    cpu.push_to_stack(status_register, ppu)?;

    // Disable interrupts
    cpu.get_registers().set_status_flag(StatusFlags::Interrupt);

    // Jump to the IRQ vector
    let high = cpu.cpu_read(0xFFFF, ppu)?;
    let low = cpu.cpu_read(0xFFFE, ppu)?;
    let pc = ((high as u16) << 8) + low as u16;
    cpu.get_registers().set_pc(pc);

    Ok(())
}

/* -- Branch on Overflow Clear -- */
pub fn bvc(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if overflow flag is zero
    if cpu.get_registers().get_status_flag(StatusFlags::Overflow) == 0 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BVC".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Branch on Overflow Set -- */
pub fn bvs(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Check if overflow flag is one
    if cpu.get_registers().get_status_flag(StatusFlags::Overflow) == 1 {
        // Get address from argument
        let address: u16 = match argument {
            Some(val) => val,
            None => {
                return Err(InstructionError::NoArgument {
                    instr: "BVS".to_string(),
                })?
            }
        };
        // Set PC register
        cpu.get_registers().set_pc(address);
    }

    Ok(())
}

/* -- Clear Carry Flag -- */
pub fn clc(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "CLC".to_string(),
        })?
    }

    // Reset the carry flag
    cpu.get_registers().reset_status_flag(StatusFlags::Carry);

    Ok(())
}

/* -- Clear Decimal Mode -- */
pub fn cld(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "CLD".to_string(),
        })?
    }

    // Reset the decimal flag
    cpu.get_registers().reset_status_flag(StatusFlags::Decimal);

    Ok(())
}

/* -- Clear Interrupt Disable Bit -- */
pub fn cli(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "CLI".to_string(),
        })?
    }

    // Reset the interrupt flag
    cpu.get_registers().reset_status_flag(StatusFlags::Interrupt);

    Ok(())
}

/* -- Clear Overflow Flag -- */
pub fn clv(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "CLV".to_string(),
        })?
    }

    // Reset the overflow flag
    cpu.get_registers().reset_status_flag(StatusFlags::Overflow);

    Ok(())
}

/* -- Compare Memory with Accumulator -- */
pub fn cmp(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "CMP".to_string(),
            })?
        }
    };

    // Read the values from memory and the accumulator and calculate the difference
    let accumulator = cpu.get_registers().fetch_ac();
    let memory = cpu.cpu_read(address, ppu)?;
    // Set the relevant flags
    cpu.get_registers()
        .set_zn_status_flags(accumulator.wrapping_sub(memory));
    cpu.get_registers().set_c_status_flag(accumulator >= memory);

    Ok(())
}

/* -- Compare Memory and Index X -- */
pub fn cpx(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "CPX".to_string(),
            })?
        }
    };

    // Read the values from memory and the accumulator and calculate the difference
    let register = cpu.get_registers().fetch_x();
    let memory = cpu.cpu_read(address, ppu)?;
    // Set the relevant flags
    cpu.get_registers()
        .set_zn_status_flags(register.wrapping_sub(memory));
    cpu.get_registers().set_c_status_flag(register >= memory);

    Ok(())
}

/* -- Compare Memory and Index Y -- */
pub fn cpy(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "CPY".to_string(),
            })?
        }
    };

    // Read the values from memory and the accumulator and calculate the difference
    let register = cpu.get_registers().fetch_y();
    let memory = cpu.cpu_read(address, ppu)?;
    // Set the relevant flags
    cpu.get_registers()
        .set_zn_status_flags(register.wrapping_sub(memory));
    cpu.get_registers().set_c_status_flag(register >= memory);

    Ok(())
}

/* -- Decrement Memory by one -- */
pub fn dec(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "DEC".to_string(),
            })?
        }
    };

    // Read the value from memory and decrement by one
    let value = cpu.cpu_read(address, ppu)?.wrapping_sub(1);
    // Store result in memory again
    cpu.cpu_write(address, value, ppu)?;

    // Set the relevant flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Decrement Index X by one -- */
pub fn dex(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "DEX".to_string(),
        })?
    }

    // Read the value from the register and decrement by one
    let value = cpu.get_registers().fetch_x().wrapping_sub(1);
    // Store result in the register again
    cpu.get_registers().set_x(value);

    // Set the relevant flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Decrement Index Y by One -- */
pub fn dey(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "DEY".to_string(),
        })?
    }

    // Read the value from the register and decrement by one
    let value = cpu.get_registers().fetch_y().wrapping_sub(1);
    // Store result in the register again
    cpu.get_registers().set_y(value);

    // Set the relevant flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Exclusive-Or Memory with Accumulator -- */
pub fn eor(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "EOR".to_string(),
            })?
        }
    };

    // Read the values from memory and the accumulator and do XOR operation
    let value = cpu.cpu_read(address, ppu)? ^ cpu.get_registers().fetch_ac();
    // Store the value in the accumulator register
    cpu.get_registers().set_ac(value);

    // Set the relevant flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Increment Memory by One -- */
pub fn inc(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "INC".to_string(),
            })?
        }
    };

    // Read value at address and increment
    let value: u8 = cpu.cpu_read(address, ppu)?.wrapping_add(1);
    // Write value to address
    cpu.cpu_write(address, value, ppu)?;
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Increment X register by One -- */
pub fn inx(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "INX".to_string(),
        })?
    }

    // Increment X register
    cpu.get_registers().increment_x(1)?;
    // Fetch X register
    let value: u8 = cpu.get_registers().fetch_x();
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Increment Y register by One -- */
pub fn iny(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "INY".to_string(),
        })?
    }

    // Increment Y register
    cpu.get_registers().increment_y(1)?;
    // Fetch Y register
    let value: u8 = cpu.get_registers().fetch_y();
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Jump to New Location -- */
pub fn jmp(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "JMP".to_string(),
            })?
        }
    };
    // Set PC register
    cpu.get_registers().set_pc(address);

    Ok(())
}

/* -- Jump to New Location Saving Return Address -- */
pub fn jsr(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "JSR".to_string(),
            })?
        }
    };

    // Fetch and increase pc
    let pc = cpu.get_registers().fetch_pc() - 1; // + 2;
    let pch = (pc >> 8) as u8;
    let pcl = (pc & 0xFF) as u8;
    // Push pc unto the stack
    cpu.push_to_stack(pch, ppu)?;
    cpu.push_to_stack(pcl, ppu)?;

    // Set PC register
    cpu.get_registers().set_pc(address);

    Ok(())
}

/* -- Load Accumulator with Memory -- */
pub fn lda(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "LDA".to_string(),
            })?
        }
    };

    // Read value at address
    let value: u8 = cpu.cpu_read(address, ppu)?;
    // Store in accumulator register
    cpu.get_registers().set_ac(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Load X with Memory -- */
pub fn ldx(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "LDX".to_string(),
            })?
        }
    };

    // Read value at address
    let value: u8 = cpu.cpu_read(address, ppu)?;
    // Store in accumulator register
    cpu.get_registers().set_x(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Load Y with Memory -- */
pub fn ldy(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "LDY".to_string(),
            })?
        }
    };

    // Read value at address
    let value: u8 = cpu.cpu_read(address, ppu)?;
    // Store in accumulator register
    cpu.get_registers().set_y(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Shift One Bit Right -- */
pub fn lsr(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    match argument {
        Some(address) => {
            // Read value at address
            let mut value: u8 = cpu.cpu_read(address, ppu)?;
            // Set carry status flag
            cpu.get_registers().set_c_status_flag(value & 0x01 == 0x01);
            // Shift the value
            value >>= 1;
            // Write value to address
            cpu.cpu_write(address, value, ppu)?;
            // Set zero and negative status flags
            cpu.get_registers().set_zn_status_flags(value);
        }
        // Accumulator addressing mode
        None => {
            // Fetch accumulator value
            let mut value: u8 = cpu.get_registers().fetch_ac();
            // Set carry status flag
            cpu.get_registers().set_c_status_flag(value & 0x01 == 0x01);
            // Shift the value
            value >>=  1;
            // Write value to accumulator
            cpu.get_registers().set_ac(value);
            // Set zero and negative status flags
            cpu.get_registers().set_zn_status_flags(value);
        }
    };

    Ok(())
}

/* -- No Operation -- */
pub fn nop(
    _cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "NOP".to_string(),
        })?
    }
    Ok(())
}

/* -- OR Memory with Accumulator -- */
pub fn ora(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "ORA".to_string(),
            })?
        }
    };

    // Read value at address and OR with accumulator
    let value: u8 = cpu.cpu_read(address, ppu)? | cpu.get_registers().fetch_ac();
    // Store in accumulator register
    cpu.get_registers().set_ac(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Push Accumulator on Stack -- */
pub fn pha(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "PHA".to_string(),
        })?
    }

    // Read the value from the accumulator
    let value = cpu.get_registers().fetch_ac();

    // Push the value unto the stack
    cpu.push_to_stack(value, ppu)?;

    Ok(())
}

/* -- Push Processor Status on Stack -- */
pub fn php(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "PHP".to_string(),
        })?
    }

    // Read the value from the status register and set bit 5 and the break flag (bit 4)
    let value = cpu.get_registers().fetch_sr() | 0b0011_0000;

    // Push the value unto the stack
    cpu.push_to_stack(value, ppu)?;

    Ok(())
}

/* -- Pull Accumulator from Stack -- */
pub fn pla(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "PLA".to_string(),
        })?
    }

    // Pull the value from the stack
    let value = cpu.pull_from_stack(ppu)?;

    // Write the value to the accumulator
    cpu.get_registers().set_ac(value);
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Pull Processor Status from Stack -- */
pub fn plp(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "PLP".to_string(),
        })?
    }

    // Pull the value from the stack and the break flag (bit 4 being reset)
    let value = (cpu.pull_from_stack(ppu)? & !0b0001_0000)
        | 0b0010_0000;

    // Write the value to the accumulator
    cpu.get_registers().set_sr(value);

    Ok(())
}

/* -- Rotate One Bit Left -- */
pub fn rol(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    match argument {
        Some(address) => {
            // Read value at address
            let mut value: u8 = cpu.cpu_read(address, ppu)?;
            // Get the carry
            let carry = value & 0x80 == 0x80;
            // Rotate value to the left
            value = (value << 1) | cpu.get_registers().get_status_flag(StatusFlags::Carry);
            // Write value to address
            cpu.cpu_write(address, value, ppu)?;
            // Set carry status flag
            cpu.get_registers().set_c_status_flag(carry);
            // Set zero and negative status flags
            cpu.get_registers().set_zn_status_flags(value);
        }
        // Accumulator addressing mode
        None => {
            // Fetch accumulator value
            let mut value: u8 = cpu.get_registers().fetch_ac();
            // Get the carry
            let carry = value & 0x80 == 0x80;
            // Rotate value to the left
            value = (value << 1) | cpu.get_registers().get_status_flag(StatusFlags::Carry);
            // Write value to accumulator
            cpu.get_registers().set_ac(value);
            // Set carry status flag
            cpu.get_registers().set_c_status_flag(carry);
            // Set zero and negative status flags
            cpu.get_registers().set_zn_status_flags(value);
        }
    };

    Ok(())
}

/* -- Rotate One Bit Right -- */
pub fn ror(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    match argument {
        Some(address) => {
            // Read value at address
            let mut value: u8 = cpu.cpu_read(address, ppu)?;
            // Get the carry
            let carry = value & 0x01 == 0x01;
            // Rotate value to the right
            value = (value >> 1) | (cpu.get_registers().get_status_flag(StatusFlags::Carry) << 7);
            // Write value to address
            cpu.cpu_write(address, value, ppu)?;
            // Set carry status flag
            cpu.get_registers().set_c_status_flag(carry);
            // Set zero and negative status flags
            cpu.get_registers().set_zn_status_flags(value);
        }
        None => {
            // Fetch accumulator value
            let mut value: u8 = cpu.get_registers().fetch_ac();
            // Get teh carry
            let carry = value & 0x01 == 0x01;
            // Rotate value to the right
            value = (value >> 1) | (cpu.get_registers().get_status_flag(StatusFlags::Carry) << 7);
            // Write value to accumulator
            cpu.get_registers().set_ac(value);
            // Set carry status flag
            cpu.get_registers().set_c_status_flag(carry);
            // Set zero and negative status flags
            cpu.get_registers().set_zn_status_flags(value);
        }
    }

    Ok(())
}

/* -- Return from Interrupt -- */
pub fn rti(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "RTI".to_string(),
        })?
    }

    // Pull the status register form the stack
    let status_register = cpu.pull_from_stack(ppu)?;
    // Pull the pc from the stack
    let pcl = cpu.pull_from_stack(ppu)?;
    let pch = cpu.pull_from_stack(ppu)?;

    // Reset the B-flag in the status register and store the data into the register
    let status_register = (status_register & !0b0001_0000) | 0b0010_0000;
    cpu.get_registers().set_sr(status_register);

    // Recombine pc and update the pc register
    let pc = ((pch as u16) << 8) | pcl as u16;
    cpu.get_registers().set_pc(pc);

    Ok(())
}

/* -- Return from Subroutine -- */
pub fn rts(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "RTS".to_string(),
        })?
    }

    // Pull the pc from the stack
    let pcl = cpu.pull_from_stack(ppu)?;
    let pch = cpu.pull_from_stack(ppu)?;

    // Recombine pc add 1 and update the pc register
    let pc = (((pch as u16) << 8) | pcl as u16) + 1;
    cpu.get_registers().set_pc(pc);

    Ok(())
}

/* -- Subtract Memory from Accumulator with Borrow -- */
pub fn sbc(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "SBC".to_string(),
            })?
        }
    };

    // Read value at address and accumulator
    let acc_value = cpu.get_registers().fetch_ac();
    let mem_value = cpu.cpu_read(address, ppu)?;

    // Retrieve borrow
    let borrow = if cpu.get_registers().get_status_flag(StatusFlags::Carry) == 0x01 {
        0
    } else {
        1
    };
    // Subtract memory value and borrow from accumulator
    let result = acc_value.wrapping_sub(mem_value).wrapping_sub(borrow);

    // Write value to accumulator
    cpu.get_registers().set_ac(result);

    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(result);

    // Determine carry status flag
    cpu.get_registers().set_c_status_flag(acc_value as u16 >= mem_value as u16 + borrow as u16);

    // Set overflow status flag
    cpu.get_registers().set_v_status_flag(((acc_value ^ mem_value) & 0x80 != 0) && ((acc_value ^ result) & 0x80 != 0));
    /*
    The above expression works as follows:
    The first part is true if the sign of the accumulator value and memory value are different.
    The second part is true if the sign of the accumulator value and the resulting value are different.

    Overflow during subtraction can only occur if the operands have different signs.
    If the resulting value has a different sign than the starting value, overflow has occurred.
    Example:
    -9 - 5      => both operands have a different sign so overflow may occur
    = -14       => the resulting value (-14) has the same sign as the starting value (-9), so no overflow
    */

    Ok(())
}

/* -- Set Carry Flag -- */
pub fn sec(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "SEC".to_string(),
        })?
    }
    cpu.get_registers().set_status_flag(StatusFlags::Carry);
    Ok(())
}

/* -- Set Decimal Flag -- */
pub fn sed(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "SED".to_string(),
        })?
    }

    cpu.get_registers().set_status_flag(StatusFlags::Decimal);
    Ok(())
}

/* -- Set Interrupt Disable Status -- */
pub fn sei(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "SEI".to_string(),
        })?
    }

    cpu.get_registers().set_status_flag(StatusFlags::Interrupt);
    Ok(())
}

/* -- Store Accumulator in Memory -- */
pub fn sta(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "STA".to_string(),
            })?
        }
    };

    // Write the accumulator to memory
    let ac = cpu.get_registers().fetch_ac();
    cpu.cpu_write(address, ac,  ppu)?;
    Ok(())
}

/* -- Store X in Memory -- */
pub fn stx(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "STX".to_string(),
            })?
        }
    };

    // Write X to memory
    let x = cpu.get_registers().fetch_x();
    cpu.cpu_write(address, x, ppu)?;
    Ok(())
}

/* -- Store Y in Memory -- */
pub fn sty(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "STY".to_string(),
            })?
        }
    };

    // Write Y to memory
    let y = cpu.get_registers().fetch_y();
    cpu.cpu_write(address, y, ppu)?;
    Ok(())
}

/* -- Transfer Accumulator to X -- */
pub fn tax(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "TAX".to_string(),
        })?
    }

    // Fetch value in accumulator
    let value: u8 = cpu.get_registers().fetch_ac();
    // Store value in X
    cpu.get_registers().set_x(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Transfer Accumulator to Y -- */
pub fn tay(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "TAY".to_string(),
        })?
    }

    // Fetch value in accumulator
    let value: u8 = cpu.get_registers().fetch_ac();
    // Store value in Y
    cpu.get_registers().set_y(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Transfer Stack Pointer to Index X -- */
pub fn tsx(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "TSX".to_string(),
        })?
    }

    // Fetch value in stack pointer
    let value: u8 = cpu.get_registers().fetch_sp();
    // Store value in X
    cpu.get_registers().set_x(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Transfer Index X to Accumulator -- */
pub fn txa(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "TXA".to_string(),
        })?
    }

    // Fetch value in X
    let value: u8 = cpu.get_registers().fetch_x();
    // Store value in accumulator
    cpu.get_registers().set_ac(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Transfer Index X to Stack Register -- */
pub fn txs(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "TXS".to_string(),
        })?
    }

    // Read the value from the register
    let value = cpu.get_registers().fetch_x();

    // Push the value unto the stack
    cpu.get_registers().set_sp(value);

    Ok(())
}

/* -- Transfer Index Y to Accumulator -- */
pub fn tya(
    cpu: &mut impl GenericCpu, 
    argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    if argument.is_some() {
        Err(InstructionError::UnnecessaryArgument {
            instr: "TYA".to_string(),
        })?
    }

    // Fetch value in Y
    let value: u8 = cpu.get_registers().fetch_y();
    // Store value in accumulator
    cpu.get_registers().set_ac(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}
