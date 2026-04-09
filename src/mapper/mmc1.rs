use tudelft_nes_ppu::Mirroring;

use super::Mapper;
use crate::error::MemoryError;
use crate::error::MemoryError::InvalidReadAccess;

pub struct MMC1 {
    pro_banks: u8,
    chr_banks: u8,

    shift_reg: u8,
    control_reg: u8,
    chr_bank0_reg: u8,
    chr_bank1_reg: u8,
    prg_bank_reg: u8,
    mirroring_mode: Option<Mirroring>
}

impl Mapper for MMC1 {
    /// Maps `address` to `memory.pro_rom`. Banks will be switched depending on the 3rd and 4th bit of the control register
    /// 
    /// 0 | 1 => switch entire 32kB
    /// 2     => fix first bank, switch second one
    /// 3     => switch first bank, fix second one   
    fn cpu_rom_map(&self, address: usize) -> Result<usize, MemoryError> {
        // PRO ROM mirror map
        if self.pro_banks == 1 {
            return Ok(address & 0x3FFF);
        }

        // PRO ROM normal map
        let mode = (self.control_reg & 0x0C) >> 2;
        match mode {
            // 0, 1: switch 32 KB at $8000, ignoring low bit of bank number;
            0 | 1 => {
                let bank_index = ((self.prg_bank_reg & 0x0E) >> 1) as usize;
                let mapped_addr = (bank_index << 15) + (address & 0x7FFF);
                Ok(mapped_addr)
            }
            // 2: fix first bank at $8000 and switch 16 KB bank at $C000;
            2 => match address {
                0x8000..=0xBFFF => {
                    let mapped_addr = address & 0x3FFF;
                    Ok(mapped_addr)
                }
                0xC000..=0xFFFF => {
                    let bank_index = (self.prg_bank_reg & 0x0F) as usize;
                    let mapped_addr = (bank_index << 14) + (address & 0x3FFF);
                    Ok(mapped_addr)
                }
                _ => Err(InvalidReadAccess(address)),
            },
            // 3: fix last bank at $C000 and switch 16 KB bank at $8000;
            _ => match address {
                0x8000..=0xBFFF => {
                    let bank_index = (self.prg_bank_reg & 0x0F) as usize;
                    let mapped_addr = (bank_index << 14) + (address & 0x3FFF);
                    Ok(mapped_addr)
                }
                0xC000..=0xFFFF => {
                    let bank_index = (self.pro_banks - 1) as usize;
                    let mapped_addr = (bank_index << 14) + (address & 0x3FFF);
                    Ok(mapped_addr)
                }
                _ => Err(InvalidReadAccess(address)),
            },
        }
    }

    /// Maps `address` to `memory.chr_mem` which can either be RAM or ROM. Banks will be switched depending on the 5th bit of the control register
    /// 
    /// 0 => switch 8kB
    /// 1 => switch 2 4kB banks
    fn ppu_rom_map(&self, address: usize) -> Result<usize, MemoryError> {
        // 0: switch 8 KB at a time; low bit ignored
        if self.control_reg & 0x10 == 0 {
            let bank_index = (self.chr_bank0_reg >> 1) as usize;
            match address {
                0x0000..=0x1FFF => Ok((bank_index << 13) + (address & 0x1FFF)),
                _ => Err(InvalidReadAccess(address)),
            }
        }
        // 1: switch two separate 4 KB banks
        else {
            match address {
                0x0000..0x1000 => {
                    let bank_index = self.chr_bank0_reg as usize;
                    let mapped_addr = (address & 0x0FFF) + (bank_index << 12);
                    Ok(mapped_addr)
                }
                0x1000..0x2000 => {
                    let bank_index = self.chr_bank1_reg as usize;
                    let mapped_addr = (address & 0x0FFF) + (bank_index << 12);
                    Ok(mapped_addr)
                }
                _ => Err(InvalidReadAccess(address)),
            }
        }
    }

    /// A write to the ROM controls the MMC1 shift register. After 5 writes with the 7 bit 0 the value of the shift
    /// register gets copied to a register depending on the 13 and 14 bit of the address.  
    /// Writing with a value with the 7 bit set resets MMC1
    fn cpu_write(&mut self, address: usize, data: u8) -> Result<(), MemoryError> {
        if (data & 0x80) != 0 {
            self.reset();
        } else {
            let populated = self.shift_reg & 0x1 == 0x1;
            self.shift_reg >>= 1;
            self.shift_reg |= (data & 0x1) << 4;
            if populated {
                match address {
                    0x8000..=0x9FFF => {
                        self.control_reg = self.shift_reg;
                        let nametable_arrangement = self.control_reg & 0x3;
                        self.mirroring_mode = match nametable_arrangement {
                            0 => Some(Mirroring::SingleScreenLower),
                            1 => Some(Mirroring::SingleScreenUpper),
                            2 => Some(Mirroring::Vertical),
                            3 => Some(Mirroring::Horizontal),
                            _ => unreachable!()
                        }
                    }
                    0xA000..=0xBFFF => {
                        if self.shift_reg >= self.chr_banks {
                            self.chr_bank0_reg = self.chr_banks - 1;
                        } else {
                            self.chr_bank0_reg = self.shift_reg;
                        }
                    }
                    0xC000..=0xDFFF => {
                        if self.shift_reg >= self.chr_banks {
                            self.chr_bank1_reg = self.chr_banks - 1;
                        } else {
                            self.chr_bank1_reg = self.shift_reg;
                        }
                    }
                    _ => {
                        if (self.shift_reg & 0xF) >= self.pro_banks {
                            return Err(MemoryError::InvalidMapperWrite(address));
                        }
                        self.prg_bank_reg = self.shift_reg;
                    }
                }
                self.shift_reg = 0x10;
            }
        }
        Ok(())
    }

    fn is_pro_ram_read_enable(&self) -> bool {
        true
    }

    fn is_pro_ram_write_enable(&self) -> bool {
        true
    }
    
    fn pop_mirroring_mode(&mut self) -> Option<tudelft_nes_ppu::Mirroring> {
        let result = self.mirroring_mode;
        self.mirroring_mode = None;
        result
    }

    fn scanline(&mut self) -> bool {
        false
    }

}

impl MMC1 {
    /// Returns a new MMC1 struct
    /// 
    /// `pro_banks` must be <= 16
    /// 
    /// `chr_banks` must be <= 32
    pub fn new(pro_banks: u8, chr_banks: u8) -> Result<Self, MemoryError> {
        if pro_banks > 16 || chr_banks > 32 {
            Err(MemoryError::InvalidMapper)
        } else {
            Ok(MMC1 {
                pro_banks,
                chr_banks: if chr_banks == 0 {
                    2
                } else {
                    2 * chr_banks
                },
                shift_reg: 0x10,
                control_reg: 0x0C,
                chr_bank0_reg: 0x00,
                chr_bank1_reg: 0x00,
                prg_bank_reg: 0x00,
                mirroring_mode: None,
            })
        }
    }

    /// Reset the MMC1 registers. Called when writing a value with bit 7 (0x80 to 0xFF) set to 0x8000 - 0xFFFF. 
    fn reset(&mut self) {
        self.shift_reg = 0x10;
        self.control_reg |= 0x0C;
        self.mirroring_mode = Some(Mirroring::Horizontal);
    }
}

#[cfg(test)]
mod test_mmc1 {
    use super::*;
    #[test]
    fn test_mmc1_map() {
        let pro_banks = 16;
        let chr_banks = 30;
        let mut mapper = MMC1::new(pro_banks, chr_banks).unwrap();

        let addr = 0xFFFE;
        let mapped_addr = ((pro_banks as usize - 1) * 0x4000) + (addr & 0x3FFF);
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        assert_eq!(mapper.shift_reg, 0b10000);
        // shift test
        mapper.cpu_write(0x8000, 0b0000_0000).unwrap();
        assert_eq!(mapper.shift_reg, 0b01000);
        // reset test
        mapper.cpu_write(0xF000, 0b1000_0001).unwrap();
        assert_eq!(mapper.shift_reg, 0b10000);
        assert_eq!(mapper.control_reg, 0b01100);
        // write test
        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 1).unwrap();
        mapper.cpu_write(0x8000, 1).unwrap();
        assert_eq!(mapper.shift_reg, 0b10000);
        assert_eq!(mapper.control_reg, 0b11000);

        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 1).unwrap();
        mapper.cpu_write(0xA000, 1).unwrap();
        assert_eq!(mapper.chr_bank0_reg, 0b11000);

        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 1).unwrap();
        mapper.cpu_write(0x8000, 1).unwrap();
        mapper.cpu_write(0xC000, 1).unwrap();
        assert_eq!(mapper.chr_bank1_reg, 0b11100);

        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 0).unwrap();
        mapper.cpu_write(0x8000, 1).unwrap();
        mapper.cpu_write(0x8000, 1).unwrap();
        mapper.cpu_write(0xE000, 0).unwrap();
        assert_eq!(mapper.prg_bank_reg, 0b01100);

        /* CHR ROM bank mode 1 test
        chr_bank0_reg = 0b11000, bank_index = 24
        chr_bank1_reg = 0b11100, bank_index = 28
        */
        let addr = 0x0FFE;
        let mapped_addr = 0x0FFE + 24 * 4 * 1024;
        assert_eq!(mapper.ppu_rom_map(addr).unwrap(), mapped_addr);

        let addr = 0x1FEE;
        let mapped_addr = 0x0FEE + 28 * 4 * 1024;
        assert_eq!(mapper.ppu_rom_map(addr).unwrap(), mapped_addr);

        /* PRO ROM bank mode 2 test
        prg_bank_reg = 0b01100, bank_index = 12
        */
        let addr = 0xBFFF;
        let mapped_addr = 0x3FFF;
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        let addr = 0xCFFF;
        let mapped_addr = 0x0FFF + 12 * 16 * 1024;
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        /* PRO ROM bank mode 3 test
        prg_bank_reg = 0b01100, bank_index = 12
        */
        mapper.control_reg = 0b11100;
        let addr = 0xBFFF;
        let mapped_addr = 0x3FFF + 12 * 16 * 1024;
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        let addr = 0xCFFF;
        let mapped_addr = 0x0FFF + (pro_banks as usize - 1) * 16 * 1024;
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        /* CHR ROM bank mode 1 test
        chr_bank0_reg = 0b11000, bank_index = 12
        */
        mapper.control_reg = 0b00100;
        let addr = 0x1FEE;
        let mapped_addr = 0x1FEE + 12 * 8 * 1024;
        assert_eq!(mapper.ppu_rom_map(addr).unwrap(), mapped_addr);

        /* PRO ROM bank mode 0 | 1 test
        prg_bank_reg = 0b01100, bank_index = 6
        */
        let addr = 0xCFFF;
        let mapped_addr = 0x4FFF + 6 * 32 * 1024;
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        // PRO ROM mirror map test
        let mapper = MMC1::new(1, 32).unwrap();
        let addr = 0xFEFF;
        let mapped_addr = 0x3EFF;
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);
    }

    #[test]
    fn test_mmc1_error() {
        // let mut mapper = MMC1::new(3, 2).unwrap();
        // assert_eq!(mapper.shift_reg, 0b10000);
        // mapper.shift_reg = 0b11111;
        // let result = mapper.cpu_write(0xC000, 1);
        // let result = match result {
        //     Ok(_) => false,
        //     _ => true,
        // };
        // assert!(result);

        // mapper.shift_reg = 0b11111;
        // let result = mapper.cpu_write(0xA000, 1);
        // let result = match result {
        //     Ok(_) => false,
        //     _ => true,
        // };
        // assert!(result);

        let mapper = MMC1::new(17, 2);
        let result = match mapper {
            Ok(_) => false,
            _ => true,
        };
        assert!(result);

        let mapper = MMC1::new(11, 42);
        let result = match mapper {
            Ok(_) => false,
            _ => true,
        };
        assert!(result);

        let mapper = MMC1::new(16, 32).unwrap();
        let addr = 0x3000;
        let result = mapper.ppu_rom_map(addr);
        let result = match result {
            Ok(_) => false,
            _ => true,
        };
        assert!(result)
    }
}
