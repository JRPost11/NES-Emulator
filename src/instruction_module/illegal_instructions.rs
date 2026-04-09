use tudelft_nes_ppu::Ppu;

use crate::cpu::GenericCpu;
use crate::error::{CpuError, InstructionError};
use crate::register::StatusFlags;

#[derive(PartialEq, Debug)]
pub enum IllegalMnemonic {
    ALR,
    ANC,
    ANE,
    ARR,
    DCP,
    ISC,
    LAS,
    LAX,
    LXA,
    RLA,
    RRA,
    SAX,
    SBX,
    SHA,
    SHX,
    SHY,
    SLO,
    SRE,
    TAS,
    USBC,
    NOP,
}

/* ------------------------
-- Illegal Instructions --
------------------------ */

/* -- AND Memory with Accumulator and Shift Result Right */
pub fn alr(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "ALR".to_string(),
        })?,
    };

    // Read values from memory and the register and do AND operation
    let mut value = cpu.cpu_read(address, ppu)? & cpu.get_registers().fetch_ac();
    // Set carry status flag
    cpu.get_registers().set_c_status_flag(value & 0x01 == 0x01);
    // Shift the value
    value >>= 1;
    // Write value to accumulator
    cpu.get_registers().set_ac(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- AND Memory with Accumulator and Set Carry Flag -- */
pub fn anc(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "ANC".to_string(),
        })?,
    };

    // Read values from memory and the register and do AND operation
    let value = cpu.cpu_read(address, ppu)? & cpu.get_registers().fetch_ac();
    // Set carry status flag
    cpu.get_registers().set_c_status_flag(value & 0x80 == 0x80);
    // Write value to accumulator
    cpu.get_registers().set_ac(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- AND Accumulator or Const with X register and Memory -- */
pub fn ane(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Highly unstable
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "ARR".to_string(),
        })?,
    };

    // Use 0xFF for the Accumulator to ignore the 'magical constant'
    // let acc = 0xFF;
    // Fetch the x register
    let x_val = cpu.get_registers().fetch_x();
    // Read the operant from memory
    let mem_val = cpu.cpu_read(address, ppu)?;

    // Calculate the result and store it in the accumulator
    let result = x_val & mem_val;
    cpu.get_registers().set_ac(result);

    // Update the relevant flags
    cpu.get_registers().set_zn_status_flags(result);

    Ok(())
}

/* -- AND Accumulator with Memory and Rotate Result One Bit Right -- */
pub fn arr(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    /*
    Sources: http://www.ffd2.com/fridge/docs/6502-NMOS.extra.opcodes,
    http://6502.org/users/andre/petindex/local/64doc.txt,
    https://user.xmission.com/~trevin/atari/6502_insn_set.html
    The V flag is set to the result of exclusive ORing bit 7 with bit 6 after the AND operation.
    Unlike ROR, bit 0 does not go into the carry flag. The state of bit 7 is exchanged with the
    carry flag. Bit 0 is lost.
    */

    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "ARR".to_string(),
        })?,
    };

    // Read values from memory and the register and do AND operation
    let value = cpu.cpu_read(address, ppu)? & cpu.get_registers().fetch_ac();
    // Get carry bit
    let carry = value >> 7 == 0x01;

    // Rotate value to the right and add carry
    let result = (value >> 1) | (cpu.get_registers().get_status_flag(StatusFlags::Carry) << 7);

    // Write the result to accumulator
    cpu.get_registers().set_ac(result);

    // Set the relevant flags
    cpu.get_registers().set_zn_status_flags(result);
    cpu.get_registers().set_c_status_flag(carry);
    cpu.get_registers().set_v_status_flag(((value >> 7) ^ ((value >> 6) & 0x01)) == 0x01);

    Ok(())
}

/* -- Decrement Memory by One and Compare with Accumulator -- */
pub fn dcp(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "DCP".to_string(),
        })?,
    };

    // Read value from memory and decrement
    let value = cpu.cpu_read(address, ppu)?.wrapping_sub(1);
    // Store result in memory again
    cpu.cpu_write(address, value, ppu)?;

    // Get accumulator value
    let accumulator = cpu.get_registers().fetch_ac();

    // Set carry status flag
    cpu.get_registers().set_c_status_flag(accumulator >= value);
    // Set zero and negative status flags
    cpu.get_registers()
        .set_zn_status_flags(accumulator.wrapping_sub(value));

    Ok(())
}

/* -- Increment Memory by One and Subtract Result from Accumulator with Borrow -- */
pub fn isc(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "ISC".to_string(),
        })?,
    };

    // Read value from memory and increment
    let mem_value = cpu.cpu_read(address, ppu)?.wrapping_add(1);
    // Store result again in memory
    cpu.cpu_write(address, mem_value, ppu)?;

    // Get accumulator value
    let acc_value = cpu.get_registers().fetch_ac();

    // Retrieve borrow
    let borrow = !cpu.get_registers().get_status_flag(StatusFlags::Carry) & 0x01;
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
    If the resulting value has a different sign than the starting value, overflow has occured.
    Example:
    -9 - 5      => both operands have a different sign so overflow may occur
    = -14       => the resulting value (-14) has the same sign as the starting value (-9), so no overflow
    */

    Ok(())
}

/* -- AND Memory and Stack Pointer and Store Result in Accumulator, X Register and Stack Pointer -- */
pub fn las(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "LAS".to_string(),
        })?,
    };

    // Read values from memory and the stack pointer register and AND them
    let value = cpu.cpu_read(address, ppu)? & cpu.get_registers().fetch_sp();
    // Store result in accumulator register
    cpu.get_registers().set_ac(value);
    // Store result in X register
    cpu.get_registers().set_x(value);
    // Store result in stack pointer register
    cpu.get_registers().set_sp(value);

    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Load Accumulator and X register with Memory -- */
pub fn lax(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "LAX".to_string(),
        })?,
    };

    // Read value from memory
    let value = cpu.cpu_read(address, ppu)?;
    // Store value in accumulator register
    cpu.get_registers().set_ac(value);
    // Store value in X register
    cpu.get_registers().set_x(value);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- AND Accumulator with Const and Store Result in Accumulator and X Register -- */
pub fn lxa(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Highly unstable
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "ARR".to_string(),
        })?,
    };

    // Use 0xFF for the Accumulator to ignore the 'magical constant'
    // let acc = 0xFF;
    // Read the operant from memory
    let mem_val = cpu.cpu_read(address, ppu)?;

    // Calculate the result and store it in the accumulator, since magical constant equals 0xFF,
    // the result is just the operant
    let result = mem_val;
    cpu.get_registers().set_ac(result);
    cpu.get_registers().set_x(result);

    // Update the relevant flags
    cpu.get_registers().set_zn_status_flags(result);

    Ok(())
}

/* -- Rotate Memory One Bit Left and AND Accumulator and Memory -- */
pub fn rla(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "RLA".to_string(),
        })?,
    };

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

    // Get accumulator value and do AND operation
    let accumulator = cpu.get_registers().fetch_ac();
    value &= accumulator;
    // Store result in the accumulator
    cpu.get_registers().set_ac(value);
    // Set the zero and negative status flags
    cpu.get_registers().set_zn_status_flags(value);

    Ok(())
}

/* -- Rotate Memory One Bit Right and Add Memory to Accumulator with Carry -- */
pub fn rra(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "RRA".to_string(),
        })?,
    };

    // Read value at address
    let mut value: u8 = cpu.cpu_read(address, ppu)?;
    // Get the carry
    let mut carry = value & 0x01 == 0x01;
    // Rotate value to the right
    value = (value >> 1) | (cpu.get_registers().get_status_flag(StatusFlags::Carry) << 7);
    // Write value to address
    cpu.cpu_write(address, value, ppu)?;
    // Set carry status flag
    cpu.get_registers().set_c_status_flag(carry);

    // Get accumulator value
    let accumulator = cpu.get_registers().fetch_ac();
    // Calculate the sum of the three parts
    let result: u16 = value as u16 + accumulator as u16 + carry as u16;
    // Check for the carry
    carry = result & 0x0100 == 0x0100;
    // Check for overflow (positive + positive = negative or negative + negative = positive)
    let v = (value & 0x80) == (accumulator & 0x80) && (value & 0x80) != ((result as u8) & 0x80);

    // Store the result
    cpu.get_registers().set_ac(result as u8);

    // Set the relevant status flags
    cpu.get_registers().set_c_status_flag(carry);
    cpu.get_registers().set_v_status_flag(v);
    cpu.get_registers().set_zn_status_flags(result as u8);

    Ok(())
}

/* -- AND Accumulator and X Register -- */
pub fn sax(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "SAX".to_string(),
            })?
        }
    };

    // Get accumulator and X register
    let acc_value = cpu.get_registers().fetch_ac();
    let x_value = cpu.get_registers().fetch_x();
    // Perform AND operation and store in memory
    cpu.cpu_write(address, acc_value & x_value, ppu)?;

    Ok(())
}

/* -- AND Accumulator and X Register and Subtract Immediate Value  -- */
pub fn sbx(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "SBX".to_string(),
            })?
        }
    };

    // Read value at address
    let value: u8 = cpu.cpu_read(address, ppu)?;
    // Get accumulator and X register
    let acc_value = cpu.get_registers().fetch_ac();
    let x_value = cpu.get_registers().fetch_x();
    // Perform AND operation and subtract value
    let result = (acc_value & x_value).wrapping_sub(value);

    // Write value to X register
    cpu.get_registers().set_x(result);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(result);
    // Determine carry status flag
    cpu.get_registers().set_c_status_flag(acc_value & x_value >= value);

    Ok(())
}

/* -- AND Accumulator and X Register and High Byte of Memory + 1 -- */
pub fn sha(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    /*
    Source: https://forums.nesdev.org/viewtopic.php?t=8107
    Only write the result to the memory if there is no page boundary
     */

    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => return Err(InstructionError::NoArgument {instr: "SHA".to_string()})?
    };

    // Extract the high byte of the non-indexed address
    let pc = cpu.get_registers().fetch_pc();
    let high_byte: u8 = cpu.cpu_read(pc - 1, ppu)?;

    // Get the accumulator and the X register
    let ac_value = cpu.get_registers().fetch_ac();
    let x_value = cpu.get_registers().fetch_x();

    // AND X register and high byte + 1
    let value = ac_value & x_value & high_byte.wrapping_add(1);

    // Store the result if there is no page boundary crossing
    if (address >> 8) as u8 == high_byte {
        cpu.cpu_write(address, value, ppu)?;
    }

    Ok(())
}

/* -- AND X Register and High Byte of Memory + 1 -- */
pub fn shx(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    /*
    Source: https://forums.nesdev.org/viewtopic.php?t=8107
    Only write the result to the memory if there is no page boundary
     */

    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => return Err(InstructionError::NoArgument {instr: "SHX".to_string()})?
    };

    // Extract the high byte of the non-indexed address
    let pc = cpu.get_registers().fetch_pc();
    let high_byte: u8 = cpu.cpu_read(pc - 1, ppu)?;

    // Get X register
    let x_value = cpu.get_registers().fetch_x();

    // AND X register and high byte + 1
    let value = x_value & high_byte.wrapping_add(1);

    // Store the result if there is no page boundary crossing
    if (address >> 8) as u8 == high_byte {
        cpu.cpu_write(address, value, ppu)?;
    }

    Ok(())
}

/* -- AND Y Register and High Byte of Memory + 1 -- */
pub fn shy(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    /*
    Source: https://forums.nesdev.org/viewtopic.php?t=8107
    Only write the result to the memory if there is no page boundary
     */

    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => return Err(InstructionError::NoArgument {instr: "SHY".to_string()})?
    };

    // Extract the high byte of the non-indexed address
    let pc = cpu.get_registers().fetch_pc();
    let high_byte: u8 = cpu.cpu_read(pc - 1, ppu)?;

    // Get y register
    let y_value = cpu.get_registers().fetch_y();

    // AND X register and high byte + 1
    let value = y_value & high_byte.wrapping_add(1);

    // Store the result if there is no page boundary crossing
    if (address >> 8) as u8 == high_byte {
        cpu.cpu_write(address, value, ppu)?;
    }

    Ok(())
}

/* -- Shift Memory Left One Bit and OR Result with Accumulator -- */
pub fn slo(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "SLO".to_string(),
            })?
        }
    };

    // Read the value from memory
    let mem_value = cpu.cpu_read(address, ppu)?;
    // Store the MSB
    let carry = mem_value & 0x80 == 0x80;
    // Shift the value to the left
    let value = mem_value << 1;
    // Store the result in memory again
    cpu.cpu_write(address, value, ppu)?;

    // Get accumulator value
    let acc_value = cpu.get_registers().fetch_ac();
    // OR shifted memory and accumulator
    let result = value | acc_value;
    // Store result in accumulator
    cpu.get_registers().set_ac(result);

    // Set carry status flag
    cpu.get_registers().set_c_status_flag(carry);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(result);

    Ok(())
}

/* -- Shift Memory One Bit Right and XOR Result with Accumulator -- */
pub fn sre(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => {
            return Err(InstructionError::NoArgument {
                instr: "SRE".to_string(),
            })?
        }
    };

    // Read the value from memory
    let mem_value = cpu.cpu_read(address, ppu)?;
    // Store the LSB
    let carry = mem_value & 0x01 == 0x01;
    // Shift the value to the right
    let value = mem_value >> 1;
    // Store the value in memory again
    cpu.cpu_write(address, value, ppu)?;

    // Get accumulator value
    let acc_value = cpu.get_registers().fetch_ac();
    // XOR shifted memory and accumulator
    let result = value ^ acc_value;
    // Store result in accumulator
    cpu.get_registers().set_ac(result);

    // Set carry status flag
    cpu.get_registers().set_c_status_flag(carry);
    // Set zero and negative status flags
    cpu.get_registers().set_zn_status_flags(result);

    Ok(())
}

/* --  -- */
pub fn tas(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    /*
    Source: https://forums.nesdev.org/viewtopic.php?t=8107
    Only write the result to the memory if there is no page boundary
     */

    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "TAS".to_string(),
        })?,
    };

    // Extract the high byte of the non-indexed address
    let pc = cpu.get_registers().fetch_pc();
    let high_byte: u8 = cpu.cpu_read(pc - 1, ppu)?;

    // Get the accumulator and the X register
    let ac_value = cpu.get_registers().fetch_ac();
    let x_value = cpu.get_registers().fetch_x();

    // AND the accumulator and X and store it in the stack pointer
    let value = ac_value & x_value;
    cpu.get_registers().set_sp(value);

    // AND X register and high byte + 1
    let value = value & high_byte.wrapping_add(1);

    // Store the result if there is no page boundary crossing
    if (address >> 8) as u8 == high_byte {
        cpu.cpu_write(address, value, ppu)?;
    }

    Ok(())
}

/* -- Subtract Memory from Accumulator with Borrow and NOP -- */
pub fn usbc(
    cpu: &mut impl GenericCpu, /*<M>*/
    argument: Option<u16>,
    ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    // Get address from argument
    let address: u16 = match argument {
        Some(val) => val,
        None => Err(InstructionError::NoArgument {
            instr: "USBC".to_string(),
        })?,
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
    If the resulting value has a different sign than the starting value, overflow has occured.
    Example:
    -9 - 5      => both operands have a different sign so overflow may occur
    = -14       => the resulting value (-14) has the same sign as the starting value (-9), so no overflow
    */

    Ok(())
}

pub fn nop(
    _cpu: &mut impl GenericCpu, /*<M>*/
    _argument: Option<u16>,
    _ppu: &mut Option<&mut Ppu>,
) -> Result<(), CpuError> {
    Ok(())
}
