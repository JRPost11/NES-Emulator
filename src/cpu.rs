use tudelft_nes_ppu::{Cpu, Ppu, PpuRegister};
use tudelft_nes_test::TestableCpu;

use crate::controller::StandardController;
use crate::error::{CpuError, MemoryError, MyGetCpuError, MyTickError};
use crate::instruction_module::addressing_modes::{check_page_boundary, get_addressing_mode_fn};
use crate::instruction_module::parsing::{decode, ParsedInstruction};
use crate::memory::{Memory, MemoryInterface, TestMemory};
use crate::register::Register;


// The following crates are only used for printing all the instructions, which might be commented out
#[allow(unused_imports)]
use crate::instruction_module::illegal_instructions::IllegalMnemonic;
#[allow(unused_imports)]
use crate::instruction_module::parsing::InstructionMnemonic;

/// Cpu gets passed as a GenericCpu to the instructions
pub trait GenericCpu {
    fn cpu_read(&self, address: u16, ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError>;
    fn cpu_write(&mut self, address: u16, value: u8, ppu: &mut Option<&mut Ppu>) -> Result<(), MemoryError>;

    fn get_registers(&mut self) -> &mut Register;
    fn push_to_stack(&mut self, data: u8, ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError>;
    fn pull_from_stack(&mut self, ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError>;
}

/// The MyCpu struct also acts as the systems bus. It contains methods to write/read to and from peripherals (controller, memory and cartridge)
/// The PPU is not included in the MyCpu struct because it gets passed into the `tick` function.
pub struct MyCpu<M: MemoryInterface> {
    pub registers: Register,
    pub memory: M,
    controller: StandardController,

    /// Gets set in `fetch_and_decode` and counts down in `tick`
    /// Once cycle counts back to 0 the next instruction can be fetched
    cycle: u8,

    /// `nmi` gets set to true when the Ppu triggers a NMI
    nmi: bool,

    /// `total_cycles` is used for debugging purposes
    total_cycles: usize,
}

impl MyCpu<Memory> {
    /// Creates a new MyCpu struct
    /// Sets the PC to the reset_vector and initializes the registers, memory and controller
    pub fn new(rom: &[u8]) -> Result<Self, CpuError> {
        let mut cpu = MyCpu {
            registers: Register::new(),
            memory: Memory::new(rom)?,
            controller: StandardController::new(),
            cycle: 0,
            nmi: false,
            total_cycles: 7,
        };
        cpu.registers
            .set_pc(((cpu.memory.read(0xFFFD)? as u16) << 8) + (cpu.memory.read(0xFFFC)? as u16));
        Ok(cpu)
    }

    /// Decodes the instruction, sets `MyCpu.cycle` and returns the parsed instruction
    fn fetch_and_decode(&mut self) -> Result<ParsedInstruction, CpuError> {
        let instruction = decode(self)?;

        // let pc = self.registers.fetch_pc();
        // print!("{:04X}  ", pc);
        // for i in 0..3 {
        //     if i < instruction.bytes {
        //         print!("{:02X} ", self.memory.read(pc + i as u16)?);
        //     }
        //     else {
        //         print!("   ");
        //     }
        // }
        // // print!(" ");
        // match instruction.mnemonic {
        //     InstructionMnemonic::Legal(ref mnemonic) => {print!(" {:?}\t\t", mnemonic);}
        //     InstructionMnemonic::Illegal(ref mnemonic) => {match mnemonic {
        //         IllegalMnemonic::USBC => print!("*SBC\t\t"),
        //         IllegalMnemonic::ISC => print!("*ISB\t\t"),
        //         m => print!("*{:?}\t\t", m),
        //     }},
        // }
        // print!("A:{:02X} ", self.registers.fetch_ac());
        // print!("X:{:02X} ", self.registers.fetch_x());
        // print!("Y:{:02X} ", self.registers.fetch_y());
        // print!("P:{:02X} ", self.registers.fetch_sr());
        // print!("SP:{:02X} ", self.registers.fetch_sp());
        // println!("CYC:{}", self.total_cycles);

        self.cycle = instruction.cycles;

        Ok(instruction)
    }

    /// Increments the PC, executes the instruction and checks whether the instruction crosses a page boundary
    /// In case a page boundary gets crossed, `MyCpu.cycle` gets increased by 1
    fn execute(&mut self, instruction: ParsedInstruction, ppu: &mut Option<&mut Ppu>) -> Result<(), CpuError> {
        let argument: Option<u16> = match instruction.argument {
            Some(mode) => Some(get_addressing_mode_fn(mode, self)?),
            None => None,
        };

        // The old pc is needed to calculate how many extra cycles are needed for the instruction,
        // due to crossing page boundaries and taking branches
        let old_pc = self.registers.fetch_pc();

        // Increment of the pc needs to happen after the argument is determined, but before the
        // instruction is executed (jmp related instruction do not have to be increased)
        self.registers.increment_pc(instruction.bytes as u16)?;

        (instruction.instruction_fptr)(self, argument, ppu)?;

        // Calculate how many cycles need to be added to correct for page boundary crossings
        self.cycle += check_page_boundary(self, &instruction, old_pc)?;

        Ok(())
    }

    fn read_ppu_register(&self, address: u16, ppu: &mut Ppu) -> Result<u8, MemoryError> {
        match (address - 0x2000) & 0x0007 {
            0x0000 => Ok(ppu.read_ppu_register(PpuRegister::Controller, self)),
            0x0001 => Ok(ppu.read_ppu_register(PpuRegister::Mask, self)),
            0x0002 => Ok(ppu.read_ppu_register(PpuRegister::Status, self)),
            0x0003 => Ok(ppu.read_ppu_register(PpuRegister::OamAddress, self)),
            0x0004 => Ok(ppu.read_ppu_register(PpuRegister::OamData, self)),
            0x0005 => Ok(ppu.read_ppu_register(PpuRegister::Scroll, self)),
            0x0006 => Ok(ppu.read_ppu_register(PpuRegister::Address, self)),
            0x0007 => Ok(ppu.read_ppu_register(PpuRegister::Data, self)),
            x => Err(MemoryError::InvalidReadAccess(x as usize)),
        }
    }

    fn write_ppu_register(
        &mut self,
        address: u16,
        value: u8,
        ppu: &mut Ppu,
    ) -> Result<(), MemoryError> {
        match (address - 0x2000) & 0x0007 {
            0x0000 => {
                ppu.write_ppu_register(PpuRegister::Controller, value);
                Ok(())
            },
            0x0001 => {
                ppu.write_ppu_register(PpuRegister::Mask, value);
                Ok(())
            },
            0x0002 => {
                ppu.write_ppu_register(PpuRegister::Status, value);
                Ok(())
            },
            0x0003 => {
                ppu.write_ppu_register(PpuRegister::OamAddress, value);
                Ok(())
            },
            0x0004 => {
                ppu.write_ppu_register(PpuRegister::OamData, value);
                Ok(())
            },
            0x0005 => {
                ppu.write_ppu_register(PpuRegister::Scroll, value);
                Ok(())
            }
            0x0006 => {
                ppu.write_ppu_register(PpuRegister::Address, value);
                Ok(())
            },
            0x0007 => {
                if let Some(addr) = ppu.write_ppu_register(PpuRegister::Data, value) {
                    self.memory.ppu_write(addr, value)?;
                };
                Ok(())
            },
            x => Err(MemoryError::InvalidReadAccess(x as usize)),
        }
    }

    /// A write to 0x4014 passes 256 bytes from address 0x<`value`>00 to the Ppu
    fn dma_oam(&self, value: u8, ppu: &mut Option<&mut Ppu>) -> Result<(), MemoryError> {
        let mut data = [0; 256];
        let address = (value as u16) << 8;
        for (i, item) in data.iter_mut().enumerate() {
            *item = self.cpu_read(address + (i as u16), ppu)?;
        }

        ppu.as_deref_mut().unwrap().write_oam_dma(data);
        Ok(())
    }

    /// Pushes the PC and SR (P) to the stack, disables interrupts and sets the PC to the NMI interrupt vector
    pub fn jump_to_nmi(&mut self, ppu: &mut Ppu) -> Result<(), MyTickError> {
        self.nmi = false;

        // Push PCH on the stack
        let pch = (self.registers.fetch_pc() >> 8) as u8;
        self.push_to_stack(pch, &mut Some(ppu))?;
        // Push PCL on the stack
        let pcl = (self.registers.fetch_pc() & 0xFF) as u8;
        self.push_to_stack(pcl, &mut Some(ppu))?;

        // Push the SR (p) register on stack
        // Set the Disable Interrupt flag
        let status_registers = self.registers.fetch_sr() & !0b0000_0100;
        self.push_to_stack(status_registers, &mut Some(ppu))?;

        // Load the NMI vector from memory and load that into PC
        let high: u16 = self.memory.read(0xFFFB)? as u16;
        let low: u16 = self.memory.read(0xFFFA)? as u16;
        self.registers.set_pc((high << 8) | low);

        self.cycle = 7;
        Ok(())
    }
}

impl GenericCpu for MyCpu<Memory> {
    /// Represents a read from the bus
    fn cpu_read(&self, address: u16, ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError> {
        match address {
            0x0000..=0x1FFF | 0x6000..=0x7FFF | 0x8000..=0xFFFF => self.memory.read(address),
            0x2000..=0x3FFF => {
                if ppu.is_none() {
                    return Err(MemoryError::NoPPUAvailable(address));
                }
                let ppu = ppu.as_deref_mut().unwrap();
                self.read_ppu_register(address, ppu)
            },
            0x4000..=0x4015 => Ok(0), //APU is not implemented, just return 0
            0x4016 => Ok(self.controller.read()),
            0x4017 => Ok(0),
            _ => Err(MemoryError::InvalidReadAccess(address as usize)),
        }
    }

    /// Represents a write to the bus
    fn cpu_write(
        &mut self,
        address: u16,
        value: u8,
        ppu: &mut Option<&mut Ppu>,
    ) -> Result<(), MemoryError> {
        match address {
            0x2000..=0x3FFF => {
                if ppu.is_none() {
                    return Err(MemoryError::NoPPUAvailable(address));
                }
                let ppu = ppu.as_deref_mut().unwrap();
                self.write_ppu_register(address, value, ppu)
            },
            0x4000..=0x4013 | 0x4015 => Ok(()),
            0x4014 => self.dma_oam(value, ppu),
            0x4016 => {
                self.controller.write(value);
                Ok(())
            }
            0x4017 => Ok(()),
            _ => {
                self.memory.write(address, value)
            },
        }
    }
    
    fn get_registers(&mut self) -> &mut Register {
        &mut self.registers
    }

    /// Pushes `data` to the stack
    fn push_to_stack(&mut self, data: u8, ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError>{
        let sp = self.get_registers().fetch_sp();
        self.cpu_write(0x0100 + sp as u16, data, ppu)?;
        Ok(self.get_registers().set_sp(sp.wrapping_sub(1)))
    }

    /// Pops from the stack
    fn pull_from_stack(&mut self, ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError> {
        let mut sp = self.get_registers().fetch_sp();
        sp = self.get_registers().set_sp(sp.wrapping_add(1));
        self.cpu_read(0x100 + sp as u16, ppu)
    }
}

/// This implementation of MyCpu with TestMemory is used for testing purposes
/// It does not need a Ppu nor a binary
impl MyCpu<TestMemory> {
    pub fn new(ram: [u8; 8]) -> Self {
        MyCpu {
            registers: Register::new(),
            memory: TestMemory::new(ram),
            controller: StandardController::new(),
            cycle: 0,
            nmi: false,
            total_cycles: 0,
        }
    }
}

impl GenericCpu for MyCpu<TestMemory> {
    /// A simplified cpu_read that only accesses RAM or the controller
    /// The passed ppu is always none
    fn cpu_read(&self, address: u16, _ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError> {
        match address {
            0x0000..=0x1FFF | 0x6000..=0x7FFF | 0x8000..=0xFFFF => self.memory.read(address),
            0x4016 => Ok(self.controller.read()),
            _ => Err(MemoryError::InvalidReadAccess(address as usize)),
        }
    }

    /// A simplified cpu_write that only accesses RAM or the controller
    /// The passed ppu is always none
    fn cpu_write(&mut self, address: u16, value: u8, _ppu: &mut Option<&mut Ppu>) -> Result<(), MemoryError> {
        match address {
            0x4016 => {
                self.controller.write(value);
                Ok(())
            },
            _ => {
                self.memory.write(address, value)
            },
        }
    }

    fn get_registers(&mut self) -> &mut Register {
        &mut self.registers
    }

    fn push_to_stack(&mut self, _data: u8, _ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError> {
        unimplemented!()
    }

    fn pull_from_stack(&mut self, _ppu: &mut Option<&mut Ppu>) -> Result<u8, MemoryError> {
        unimplemented!()
    }
}

/// See docs of `Cpu` for explanations of each function
impl Cpu for MyCpu<Memory> {
    type TickError = MyTickError;

    fn tick(&mut self, ppu: &mut Ppu) -> Result<(), MyTickError> {
        if self.cycle == 0 {
            if self.nmi {
                self.jump_to_nmi(ppu)?;
            }
            else {
                let instruction = self.fetch_and_decode()?;
                self.execute(instruction, &mut Some(ppu))?;
            }

            self.controller.set_inputs(ppu.get_joypad_state());

            if let Some(mirroring) = self.memory.pop_mirroring_mode() {
                ppu.set_mirroring(mirroring)
            }

        }

        self.cycle -= 1;
        self.total_cycles += 1;

        Ok(())
    }

    fn ppu_read_chr_rom(&self, offset: u16) -> u8 {
        self.memory.ppu_read(offset).unwrap()
    }

    fn non_maskable_interrupt(&mut self) {
        self.nmi = true;
    }

    fn scanline(&mut self) -> bool {
        self.memory.scanline()
    }
}

/// Implementing this trait allows automated tests to be run on your cpu.
/// The crate `tudelft-nes-test` contains all kinds of small and large scale
/// tests to find bugs in your cpu.
impl TestableCpu for MyCpu<Memory> {
    type GetCpuError = MyGetCpuError;

    fn get_cpu(rom: &[u8]) -> Result<Self, MyGetCpuError> {
        Ok(MyCpu::<Memory>::new(rom)?)
    }

    fn set_program_counter(&mut self, value: u16) {
        self.registers.set_pc(value);
    }

    fn memory_read(&self, address: u16) -> u8 {
        self.memory.read(address).unwrap()
    }
}


#[cfg(test)]
mod my_cpu_tests {
    use tudelft_nes_ppu::Mirroring;

    use crate::instruction_module::{
        instructions::{self, Mnemonic},
        parsing::InstructionMnemonic,
    };

    use super::*;

    #[test]
    fn test_new() {
        // Arrange
        let rom = include_bytes!("../test_roms/instr_test_many_instructions.nes");

        // Act
        let result = MyCpu::<Memory>::new(rom);

        // Assert
        assert!(result.is_ok());
    }

    #[test]
    fn test_fetch_and_decode() {
        // Arrange
        let rom = include_bytes!("../test_roms/instr_test_many_instructions.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();

        // Act
        let result = cpu.fetch_and_decode();

        // Assert
        assert!(result.is_ok());
        assert_eq!(cpu.cycle, 2);
        assert_eq!(cpu.registers.fetch_pc(), 0xC000);
    }

    #[test]
    fn test_execute() {
        // Arrange
        let rom = include_bytes!("../test_roms/instr_test_many_instructions.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();
        let instruction = ParsedInstruction {
            instruction_fptr: instructions::nop,
            argument: None,
            bytes: 1,
            cycles: 1,
            mnemonic: InstructionMnemonic::Legal(Mnemonic::BRK),
        };

        // Act
        let result = cpu.execute(instruction, &mut None);

        // Assert
        assert!(result.is_ok());
        assert_eq!(cpu.registers.fetch_pc(), 0xC001);
    }

    #[test]
    fn test_push_to_stack() {
        // Arrange
        let rom = include_bytes!("../test_roms/instr_test_many_instructions.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();
        let mut ppu = None;

        // Act
        let result1 = cpu.push_to_stack(0x73, &mut ppu);
        let result2 = cpu.push_to_stack(0xA0, &mut ppu);

        // Assert
        assert!(result1.is_ok());
        assert!(result2.is_ok());
        assert_eq!(cpu.memory.read(0x1FD).unwrap(), 0x73);
        assert_eq!(cpu.memory.read(0x1FC).unwrap(), 0xA0);
        assert_eq!(cpu.registers.fetch_sp(), 0xFB);
    }

    #[test]
    fn test_push_to_stack_sp_underflow() {
        // Arrange
        let rom = include_bytes!("../test_roms/instr_test_many_instructions.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();
        let mut ppu = None;

        cpu.registers.set_sp(0x00);

        // Act
        let result = cpu.push_to_stack(0x73, &mut ppu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(cpu.memory.read(0x100).unwrap(), 0x73);
        assert_eq!(cpu.registers.fetch_sp(), 0xFF);
    }

    #[test]
    fn test_pull_from_stack() {
        // Arrange
        let rom = include_bytes!("../test_roms/instr_test_many_instructions.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();
        let mut ppu = None;

        // Act
        cpu.memory.write(0x1FC, 0x61).unwrap();
        cpu.memory.write(0x1FD, 0x0B).unwrap();
        cpu.registers.set_sp(0xFB);
        let result1 = cpu.pull_from_stack(&mut ppu);
        let result2 = cpu.pull_from_stack(&mut ppu);

        // Assert
        assert!(result1.is_ok());
        assert!(result2.is_ok());
        assert_eq!(result1.unwrap(), 0x61);
        assert_eq!(result2.unwrap(), 0x0B);
        assert_eq!(cpu.registers.fetch_sp(), 0xFD);
    }

    #[test]
    fn test_pull_from_stack_sp_overflow() {
        // Arrange
        let rom = include_bytes!("../test_roms/instr_test_many_instructions.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();
        let mut ppu = None;

        cpu.registers.set_sp(0xFF);
        cpu.memory.write(0x100, 0x1F).unwrap();

        // Act
        let result = cpu.pull_from_stack(&mut ppu);

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0x1F);
        assert_eq!(cpu.registers.fetch_sp(), 0x00);
    }

    #[test]
    fn test_jump_to_nmi() {
        let rom = include_bytes!("../test_roms/instr_test_AND.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();
        let mut ppu = Ppu::new(Mirroring::Horizontal);

        let old_pc = 0xFAFA;
        cpu.registers.set_pc(old_pc);

        let old_sr = cpu.registers.fetch_sr() & !0b0000_0100;

        cpu.jump_to_nmi(&mut ppu).unwrap();
        
        let status_reg = cpu.pull_from_stack(&mut None).unwrap();
        let pc_low = cpu.pull_from_stack(&mut None).unwrap();
        let pc_high = cpu.pull_from_stack(&mut None).unwrap();

        assert_eq!(cpu.registers.fetch_pc(), 0xC033, "PC not correct");
        assert_eq!(old_sr, status_reg, "Status register on stack not correct");
        assert_eq!(old_pc, ((pc_high as u16) << 8) | pc_low as u16, "PC on stack not correct");
    }

    #[test]
    fn test_read_write_ppu_register() {
        let rom = include_bytes!("../test_roms/instr_test_AND.nes");
        let mut cpu = MyCpu::<Memory>::new(rom).unwrap();
        let mut ppu = Ppu::new(Mirroring::Horizontal);

        cpu.write_ppu_register(0x2003, 0x42, &mut ppu).unwrap();
        let result = cpu.read_ppu_register(0x2003, &mut ppu).unwrap();
        assert_eq!(result, 0x42);
    }
}
