use tudelft_nes_ppu::Mirroring;
use crate::controller::StandardController;
use tudelft_nes_ppu::Buttons;
use crate::error::MemoryError;
use crate::error::MemoryError::{
    InvalidMapper, InvalidReadAccess, InvalidWriteAccess, RomSizeMismatch,
};
use crate::mapper::{Mapper, MMC1, MMC3, NROM};

pub trait MemoryInterface {
    /// Reads from memory
    fn read(&self, address: u16) -> Result<u8, MemoryError>;

    /// Writes to memory
    fn write(&mut self, address: u16, value: u8) -> Result<(), MemoryError>;
}

#[derive(Debug, PartialEq)]
enum ChrMemory {
    Rom(Vec<u8>),
    Ram(Box<[u8; 8192]>),
}

pub struct Memory {
    cpu_ram: [u8; 2048],
    pro_ram_present: bool,
    pro_ram: [u8; 8192],
    pro_rom: Vec<u8>,
    chr_mem: ChrMemory,
    mapper: Box<dyn Mapper>,
    pro_ram_read_enable: bool,
    pro_ram_write_enable: bool,
    mirroring_mode: Mirroring,
    controller: StandardController,
}

/* ------------------------------------
-- Memory with binary implementation --
------------------------------------ */

/*
The fifth byte (index 4) records how large the program ROM is in 16KiB (16384 byte) units.
The sixth byte (index 5) records how large the character ROM is in 8KiB (8192 byte) units.
If the sixth byte is zero, the cartridge uses character RAM instead of character ROM.
The amount of character RAM is specified in a messy way that you do not need to implement,
you can simply assume it's 8KiB large and most games will work fine.
*/
impl Memory {
    /// Parses the .nes binary and creates a Memory struct with the correct parameters.
    pub fn new(rom: &[u8]) -> Result<Self, MemoryError> {
        if rom.len() <= 16 {
            return Err(RomSizeMismatch);
        }
        let header = rom[..16].to_vec();
        let pro_banks = header[4];
        let chr_banks = header[5];
        let mirroring_mode = header[6] & 0b0000_0001;
        // The official_only.nes and all_instrs.nes do not indicate that the program RAM should be
        // present by setting this bit in the NES file. However, both ROMs do use program RAM.
        // According to Filipe, it is fine to just set it to true
        let pro_ram_present = true; //header[6] & 0b0000_0010 == 0b0000_0010;
        // This one is not that relevant according to the CESE site
        let _four_screen_vram_present = header[6] & 0b0000_1000 == 0b0000_1000;
        let mapper_number = (header[6] >> 4) + (header[7] & 0xF0);

        let pro_rom_end = 16 + ((pro_banks as usize) << 14);
        let chr_rom_end = pro_rom_end + ((chr_banks as usize) << 13);
        if chr_rom_end != rom.len() {
            return Err(RomSizeMismatch);
        }

        let pro_rom = rom[16..pro_rom_end].to_vec();
        let chr_rom = rom[pro_rom_end..chr_rom_end].to_vec();

        Ok(Memory {
            cpu_ram: [0; 2048],
            pro_ram_present,
            pro_ram: [0; 8192],
            pro_rom,
            chr_mem: if chr_banks == 0 {
                ChrMemory::Ram(Box::new([0; 8192]))
            } else {
                ChrMemory::Rom(chr_rom)
            },
            mapper: match mapper_number {
                0x00 => Box::new(NROM::new(pro_banks, chr_banks)?),
                0x01 => Box::new(MMC1::new(pro_banks, chr_banks)?),
                0x04 => Box::new(MMC3::new(pro_banks, chr_banks)?),
                _ => return Err(InvalidMapper),
            },
            pro_ram_read_enable: true,
            pro_ram_write_enable: true,
            mirroring_mode: match mirroring_mode == 0 {
                true => Mirroring::Horizontal,
                false => Mirroring::Vertical,
            },
            controller: StandardController::new(),
        })
    }

    /// Used by the PPU to read CHR ROM or RAM
    pub fn ppu_read(&self, address: u16) -> Result<u8, MemoryError> {
        let address = self.mapper.ppu_rom_map(address as usize)?;
        Ok(match self.chr_mem {
            ChrMemory::Rom(ref rom) => {
                if address >= rom.len() {
                    return Err(InvalidReadAccess(address));
                }
                rom[address]
            }
            ChrMemory::Ram(ref ram) => match address {
                0x0000..=0x1FFF => ram[address],
                _ => return Err(InvalidReadAccess(address)),
            },
        })
    }

    pub fn ppu_write(&mut self, address: u16, value: u8) -> Result<(), MemoryError> {
        let address = address as usize;
        match self.chr_mem {
            ChrMemory::Rom(ref _rom) => {
                return Err(InvalidWriteAccess(address));
            }
            ChrMemory::Ram(ref mut ram) => match address {
                0x0000..=0x1FFF => ram[address] = value,
                _ => return Err(InvalidWriteAccess(address)),
            }
        };
        Ok(())
    }
    
    pub fn update_controller_inputs(&mut self, buttons: Buttons) {
        self.controller.set_inputs(buttons);
    }

    /// Returns the mirroring mode. Used in main to start the CPU with the correct mirroring mode.
    pub fn get_mirroring_mode(&self) -> Mirroring {
        self.mirroring_mode
    }

    pub fn pop_mirroring_mode(&mut self) -> Option<Mirroring> {
        if let Some(mirroring) = self.mapper.pop_mirroring_mode() {
            self.mirroring_mode = mirroring;
            Some(mirroring)
        } else {
            None
        }
    }

    pub fn scanline(&mut self) -> bool {
        self.mapper.scanline()
    }
}

/// The implementation of Memory that's used by a run of the emulator using a real binary and a real PPU.
impl MemoryInterface for Memory {
    fn read(&self, address: u16) -> Result<u8, MemoryError> {
        let address = address as usize;
        match address {
            0x0000..=0x1FFF => Ok(self.cpu_ram[address & 0x07FF]),
            0x4016 => Ok(self.controller.read()),
            0x6000..=0x7FFF => 
            if self.pro_ram_present {
                Ok(self.pro_ram[address - 0x6000])
                // if self.pro_ram_write_enable {
                //     Ok(self.pro_ram[address - 0x6000])
                // } else {
                //     Err(InvalidReadAccess(address))
                // }
            }
            else {
                Err(InvalidReadAccess(address))
            },
            0x8000..=0xFFFF => Ok(self.pro_rom[self.mapper.cpu_rom_map(address)?]),
            _ => Err(InvalidReadAccess(address)),
        }
    }

    fn write(&mut self, address: u16, value: u8) -> Result<(), MemoryError> {
        let address = address as usize;
        match address {
            0x0000..=0x1FFF => {
                self.cpu_ram[address & 0x07FF] = value;
                Ok(())
            }
            0x4016 => {
                self.controller.write(value);
                Ok(())
            }
            0x6000..=0x7FFF => {
                if self.pro_ram_present {
                    if self.pro_ram_write_enable {
                        self.pro_ram[address - 0x6000] = value;
                    }
                    Ok(())
                }
                else {
                    Err(InvalidWriteAccess(address))
                }
            },
            0x8000..=0xFFFF => {
                let result = self.mapper.cpu_write(address, value);
                self.pro_ram_read_enable = self.mapper.is_pro_ram_read_enable();
                self.pro_ram_write_enable = self.mapper.is_pro_ram_write_enable();
                result
            },
            _ => Err(InvalidWriteAccess(address))
            // _ => Err(InvalidWriteAccess(address))
        }
    }
}

/* -------------------------------
-- Memory for testing purposes  --
--------------------------------*/

/// Memory struct used for unit testing. This memory implementation allows tests to be run without a cartridge/binary and ppu. 
pub struct TestMemory {
    pub ram: [u8; 8],
}

impl TestMemory {
    pub fn new(ram: [u8; 8]) -> Self {
        TestMemory { ram }
    }
}

impl MemoryInterface for TestMemory {
    fn read(&self, address: u16) -> Result<u8, MemoryError> {
        Ok(self.ram[address as usize])
    }

    fn write(&mut self, address: u16, value: u8) -> Result<(), MemoryError> {
        self.ram[address as usize] = value;
        Ok(())
    }
}

#[cfg(test)]
mod test_memory {
    use super::*;
    use yare::parameterized;

    #[test]
    fn test_load_nrom_test() {
        // Arrange
        let rom = include_bytes!("../given_roms/nrom-test.nes");

        // Act
        let memory = Memory::new(rom).unwrap();

        // Assert
        assert_eq!(memory.cpu_ram, [0; 2048]);
        assert_eq!(memory.pro_rom.len(), 16384);
        assert_eq!(memory.chr_mem, ChrMemory::Rom([255; 8192].to_vec()));
    }

    #[parameterized(
        nrom_0x8000     = {0x8000, 0xA2},
        nrom_0xffff     = {0xFFFF, 0xC0},
        nrom_0xbffa     = {0xBFFA, 0x0D}
    )]
    fn test_read_data_rom_nrom(address: u16, expected: u8) {
        // Arrange
        let rom = include_bytes!("../given_roms/nrom-test.nes");

        // Act
        let memory = Memory::new(rom).unwrap();

        // Assert
        assert_eq!(memory.read(address).unwrap(), expected);
    }

    #[parameterized(
        ram_0x0000  = {0x0000, 0x00},
        ram_0x07ff  = {0x07FF, 0x50},
        ram_0x0fff  = {0x0FFF, 0x50},
        ram_0x17ff  = {0x17FF, 0x50},
        ram_0x1fff  = {0x1FFF, 0x50},
    )]
    fn test_read_write_ram(address: u16, expected: u8) {
        // Arrange
        let rom = include_bytes!("../given_roms/nrom-test.nes");

        // Act
        let mut memory = Memory::new(rom).unwrap();
        memory.write(0x0FFF, 0x50).unwrap();

        // Assert
        assert_eq!(memory.read(address).unwrap(), expected);
    }

    #[parameterized(
        invalid_0x4000  = {0x4000},
        invalid_0x5fff  = {0x5FFF},
    )]
    fn test_read_invalid_addresses(address: u16) {
        // Arrange
        let rom = include_bytes!("../given_roms/nrom-test.nes");

        // Act
        let memory = Memory::new(rom).unwrap();

        // Assert
        assert!(matches!(memory.read(address), Err(InvalidReadAccess(_))));
    }

    #[parameterized(
        invalid_0x2000  = {0x2000},
        invalid_0x4000  = {0x4000},
        invalid_0x5fff  = {0x5FFF},
        // invalid_0x6fff  = {0x6FFF},
    )]
    fn test_write_invalid_addresses(address: u16) {
        // Arrange
        let rom = include_bytes!("../given_roms/nrom-test.nes");

        // Act
        let mut memory = Memory::new(rom).unwrap();

        // Assert
        assert!(matches!(
            memory.write(address, 0x50),
            Err(InvalidWriteAccess(_))
        ));
    }

    #[test]
    fn test_read_horizontal_mirroring_mode() {
        // Arrange
        let rom = include_bytes!("../given_roms/nrom-test.nes");

        // Act
        let memory = Memory::new(rom).unwrap();

        // Assert
        assert_eq!(memory.get_mirroring_mode(), Mirroring::Horizontal);
    }

    #[test]
    fn test_read_vertical_mirroring_mode() {
        // Arrange
        let rom = include_bytes!("../given_roms/nrom-test.nes");

        // Act
        let mut memory = Memory::new(rom).unwrap();
        memory.mirroring_mode = Mirroring::Vertical;

        // Assert
        assert_eq!(memory.get_mirroring_mode(), Mirroring::Vertical);
    }
}
