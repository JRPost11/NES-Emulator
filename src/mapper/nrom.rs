use super::Mapper;
use crate::error::MemoryError;
use crate::error::MemoryError::InvalidReadAccess;

#[derive(Debug)]
pub struct NROM {
    /// NROM uses up to two memory banks
    /// The first 16kB are in 0x8000 - 0xBFFF
    /// 0xC000 - 0xFFFF are either a mirror of 0x8000 - 0xBFFF (NROM-128) or store the second half of the ROM (NROM-256)
    pro_banks: u8,
}

impl Mapper for NROM {
    /// Maps `address` to `memory.pro_rom`
    fn cpu_rom_map(&self, address: usize) -> Result<usize, MemoryError> {
        match address {
            0x8000..=0xFFFF => match self.pro_banks {
                1 => Ok(address & 0x3FFF),
                2 => Ok(address & 0x7FFF),
                _ => Err(InvalidReadAccess(address)),
            },
            _ => Err(InvalidReadAccess(address)),
        }
    }

    /// Maps `address` to `memory.chr_mem` which can either be RAM or ROM
    /// NROM supports only one CHR bank
    fn ppu_rom_map(&self, address: usize) -> Result<usize, MemoryError> {
        match address {
            0x0000..=0x1FFF => Ok(address),
            _ => Err(InvalidReadAccess(address)),
        }
    }

    /// NROM has no write functionality
    fn cpu_write(&mut self, _address: usize, _data: u8) -> Result<(), MemoryError> {
        Ok(())
    }

    fn is_pro_ram_read_enable(&self) -> bool {
        true
    }

    fn is_pro_ram_write_enable(&self) -> bool {
        true
    }
    
    fn pop_mirroring_mode(&mut self) -> Option<tudelft_nes_ppu::Mirroring> {
        None
    }

    fn scanline(&mut self) -> bool {
        false
    }
}

impl NROM {
    /// Returns a new NROM struct
    /// 
    /// `pro_banks` must be 0 or 1
    /// 
    /// `chr_banks` must be 1
    pub fn new(pro_banks: u8, chr_banks: u8) -> Result<Self, MemoryError> {
        let valid = pro_banks == 1 || pro_banks == 2;
        let valid = valid && (chr_banks == 1);
        if valid {
            Ok(NROM { pro_banks })
        } else {
            Err(MemoryError::InvalidMapper)
        }
    }
}
#[cfg(test)]
mod test_nrom {
    use super::*;
    #[test]
    fn test_nrom_map() {
        let mapper = NROM::new(1, 1).unwrap();
        let address = 0;
        assert_eq!(mapper.ppu_rom_map(address).unwrap(), 0);

        let address = 0x1FFF;
        assert_eq!(mapper.ppu_rom_map(address).unwrap(), 0x1FFF);

        let address = 0x8000;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x0000);

        let address = 0xBFFF;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x3FFF);

        let address = 0xC000;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x0000);

        let address = 0xFFFF;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x3FFF);

        let mapper = NROM::new(2, 1).unwrap();
        let address = 0;
        assert_eq!(mapper.ppu_rom_map(address).unwrap(), 0);

        let address = 0x1FFF;
        assert_eq!(mapper.ppu_rom_map(address).unwrap(), 0x1FFF);

        let address = 0x8000;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x0000);

        let address = 0xBFFF;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x3FFF);

        let address = 0xC000;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x4000);

        let address = 0xFFFF;
        assert_eq!(mapper.cpu_rom_map(address).unwrap(), 0x7FFF);
    }

    #[test]
    fn test_nrom_error() {
        let mapper = NROM::new(0, 1);
        let mapper = match mapper {
            Err(MemoryError::InvalidMapper) => true,
            _ => false,
        };
        assert!(mapper);

        let mapper = NROM::new(3, 1);
        let mapper = match mapper {
            Err(MemoryError::InvalidMapper) => true,
            _ => false,
        };
        assert!(mapper);

        let mapper = NROM::new(3, 0);
        let mapper = match mapper {
            Err(MemoryError::InvalidMapper) => true,
            _ => false,
        };
        assert!(mapper);

        let mapper = NROM::new(2, 2);
        let mapper = match mapper {
            Err(MemoryError::InvalidMapper) => true,
            _ => false,
        };
        assert!(mapper);

        let mapper = NROM::new(2, 1).unwrap();
        let address = 0x3FFF;
        let address = mapper.cpu_rom_map(address);
        let mapper = match address {
            Err(MemoryError::InvalidReadAccess(addr)) => addr == 0x3FFF,
            _ => false,
        };
        assert!(mapper);

        let mapper = NROM::new(1, 1).unwrap();
        let address = 0x2000;
        let address = mapper.cpu_rom_map(address);
        let mapper = match address {
            Err(MemoryError::InvalidReadAccess(addr)) => addr == 0x2000,
            _ => false,
        };
        assert!(mapper);
    }
}
