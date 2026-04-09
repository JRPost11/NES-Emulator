use tudelft_nes_ppu::Mirroring;

use super::Mapper;
use crate::error::MemoryError;
use crate::error::MemoryError::{InvalidMapperWrite, InvalidReadAccess};

pub struct MMC3 {
    bank_select: u8,
    chr_banks_select: ChrBanksSelect,
    prg_banks_select: PrgBanksSelect,
    bank_data: u8,
    mirroring_mode: Option<Mirroring>,
    pro_ram_protect: u8,
    irq_reload: u8,
    irq_counter: u8,
    irq_enable: bool,
}

struct ChrBanksSelect {
    bank_num: usize,
    inversion: u8,
    r: [usize; 6],
}

impl ChrBanksSelect {
    fn new(chr_banks: usize) -> Self {
        ChrBanksSelect {
            bank_num: chr_banks,
            inversion: 0,
            r: [0; 6],
        }
    }

    fn set_inversion(&mut self, a12: u8) {
        self.inversion = a12;
    }

    fn set_r(&mut self, n: u8, value: u8, addr: usize) -> Result<(), MemoryError> {
        let value = value as usize;
        if value < self.bank_num {
            if n < 2 {
                self.r[n as usize] = value >> 1;
            } else {
                self.r[n as usize] = value;
            }
            Ok(())
        } else {
            Err(InvalidMapperWrite(addr))
        }
    }

    fn map(&self, addr: usize) -> usize {
        if self.inversion == 0 {
            match addr {
                0x0000..=0x07FF => (self.r[0] << 11) + (addr & 0x7FF),
                0x0800..=0x0FFF => (self.r[1] << 11) + (addr & 0x7FF),
                0x1000..=0x13FF => (self.r[2] << 10) + (addr & 0x3FF),
                0x1400..=0x17FF => (self.r[3] << 10) + (addr & 0x3FF),
                0x1800..=0x1BFF => (self.r[4] << 10) + (addr & 0x3FF),
                0x1C00..=0x1FFF => (self.r[5] << 10) + (addr & 0x3FF),
                _ => 0,
            }
        } else {
            match addr {
                0x0000..=0x03FF => (self.r[2] << 10) + (addr & 0x3FF),
                0x0400..=0x07FF => (self.r[3] << 10) + (addr & 0x3FF),
                0x0800..=0x0BFF => (self.r[4] << 10) + (addr & 0x3FF),
                0x0C00..=0x0FFF => (self.r[5] << 10) + (addr & 0x3FF),
                0x1000..=0x17FF => (self.r[0] << 11) + (addr & 0x7FF),
                0x1800..=0x1FFF => (self.r[1] << 11) + (addr & 0x7FF),
                _ => 0,
            }
        }
    }
}
struct PrgBanksSelect {
    bank_num: usize,
    bank_mode: u8,
    r: [usize; 2],
}

impl PrgBanksSelect {
    fn new(pro_banks: usize) -> Self {
        PrgBanksSelect {
            bank_num: pro_banks,
            bank_mode: 0,
            r: [0; 2],
        }
    }

    fn set_bank_mode(&mut self, mode: u8) {
        self.bank_mode = mode;
    }

    fn set_r(&mut self, n: u8, value: u8, addr: usize) -> Result<(), MemoryError> {
        let value = value as usize;
        let value = value & 0x3F;
        if value < self.bank_num {
            self.r[n as usize - 6] = value;
            Ok(())
        } else {
            Err(InvalidMapperWrite(addr))
        }
    }

    fn map(&self, addr: usize) -> usize {
        if self.bank_mode == 0 {
            match addr {
                0x8000..=0x9FFF => (self.r[0] << 13) + (addr & 0x1FFF),
                0xA000..=0xBFFF => (self.r[1] << 13) + (addr & 0x1FFF),
                0xC000..=0xDFFF => ((self.bank_num - 2) << 13) + (addr & 0x1FFF),
                _ => ((self.bank_num - 1) << 13) + (addr & 0x1FFF),
            }
        } else {
            match addr {
                0x8000..=0x9FFF => ((self.bank_num - 2) << 13) + (addr & 0x1FFF),
                0xA000..=0xBFFF => (self.r[1] << 13) + (addr & 0x1FFF),
                0xC000..=0xDFFF => (self.r[0] << 13) + (addr & 0x1FFF),
                _ => ((self.bank_num - 1) << 13) + (addr & 0x1FFF),
            }
        }
    }
}

impl MMC3 {
    pub fn new(pro_banks: u8, chr_banks: u8) -> Result<Self, MemoryError> {
        if pro_banks > 32 || chr_banks > 64 {
            Err(MemoryError::InvalidMapper)
        } else {
            Ok(MMC3 {
                bank_select: 0,
                bank_data: 0,
                chr_banks_select: ChrBanksSelect::new(8 * chr_banks as usize),
                prg_banks_select: PrgBanksSelect::new(2 * pro_banks as usize),
                pro_ram_protect: 0x80,
                mirroring_mode: None,
                irq_counter: 0,
                irq_reload: 0,
                irq_enable: false,
            })
        }
    }
}

impl Mapper for MMC3 {
    fn cpu_rom_map(&self, address: usize) -> Result<usize, MemoryError> {
        match address {
            0x6000..=0x7FFF => Ok(address - 0x6000),
            0x8000..=0xFFFF => Ok(self.prg_banks_select.map(address)),
            _ => Err(InvalidReadAccess(address)),
        }
    }

    fn cpu_write(&mut self, address: usize, data: u8) -> Result<(), MemoryError> {
        match address {
            0x8000..=0x9FFF => {
                if address & 1 == 0 {
                    self.bank_select = data;

                    let inversion = self.bank_select >> 7;
                    self.chr_banks_select.set_inversion(inversion);
                    let mode = (self.bank_select >> 6) & 1;
                    self.prg_banks_select.set_bank_mode(mode);
                } else {
                    self.bank_data = data;

                    let r = self.bank_select & 0x7;
                    if r < 6 {
                        self.chr_banks_select.set_r(r, self.bank_data, address)?;
                    } else {
                        self.prg_banks_select.set_r(r, self.bank_data, address)?;
                    }
                }
            }
            0xA000..=0xBFFF => {
                if address & 1 == 0 {
                    if data & 1 == 0 {
                        self.mirroring_mode = Some(Mirroring::Vertical);
                    } else {
                        self.mirroring_mode = Some(Mirroring::Horizontal);
                    }
                } else {
                    self.pro_ram_protect = data;
                }
            }
            0xC000..=0xDFFF => {
                if address & 1 == 0 {
                    self.irq_reload = data;
                } else {
                    self.irq_counter = 0;
                }
            }
            0xE000..=0xFFFF => {
                self.irq_enable = address & 1 != 0;
            }
            _ => (),
        };
        Ok(())
    }

    fn ppu_rom_map(&self, address: usize) -> Result<usize, MemoryError> {
        match address {
            0x0000..=0x1FFF => Ok(self.chr_banks_select.map(address)),
            _ => Err(InvalidReadAccess(address)),
        }
    }

    fn is_pro_ram_read_enable(&self) -> bool {
        self.pro_ram_protect & 0x80 == 0x80
    }

    fn is_pro_ram_write_enable(&self) -> bool {
        self.is_pro_ram_read_enable() && self.pro_ram_protect & 0x40 != 0x40
    }

    fn pop_mirroring_mode(&mut self) -> Option<Mirroring> {
        let result = self.mirroring_mode;
        self.mirroring_mode = None;
        result
    }

    fn scanline(&mut self) -> bool {
        if self.irq_counter > 0 {
            self.irq_counter -= 1;
        } else {
            self.irq_counter = self.irq_reload;
        }

        self.irq_counter == 0 && self.irq_enable
    }
}

#[cfg(test)]
mod test_mmc3 {
    use super::*;
    #[test]
    fn test_mmc3_map() {
        let pro_banks = 32;
        let chr_banks = 10;

        let mut mapper = MMC3::new(pro_banks, chr_banks).unwrap();

        // cpu_rom_map test
        let addr: usize = 0xEFFF;
        let mapped_addr: usize = ((pro_banks as usize - 1) * 0x4000) + (addr & 0x3FFF);
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        let addr: usize = 0xCFFF;
        let mapped_addr: usize = ((pro_banks as usize - 1) * 0x4000) + (addr & 0x1FFF);
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);
        
        mapper.cpu_write(0x8000, 0b0000_0110).unwrap();
        mapper.cpu_write(0x8001, 40).unwrap();
        let addr = 0x8FFF;
        let mapped_addr = 40 * 0x2000 + (addr & 0x1FFF);
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        mapper.cpu_write(0x8000, 0b0100_0111).unwrap();
        mapper.cpu_write(0x8001, 20).unwrap();
        let addr = 0xAFFF;
        let mapped_addr = 20 * 0x2000 + (addr & 0x1FFF);
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        let addr = 0x8000;
        let mapped_addr: usize = ((pro_banks as usize - 1) * 0x4000) + (addr & 0x1FFF);
        assert_eq!(mapper.cpu_rom_map(addr).unwrap(), mapped_addr);

        
        // ppu_rom_map test
        mapper.cpu_write(0x8000, 0b0000_0100).unwrap();
        mapper.cpu_write(0x8001, 60).unwrap();
        let addr = 0x18FF;
        let mapped_addr = 60 * 0x400 + (addr & 0x3FF);
        assert_eq!(mapper.ppu_rom_map(addr).unwrap(), mapped_addr);

        mapper.cpu_write(0x8000, 0b1000_0001).unwrap();
        mapper.cpu_write(0x8001, 15).unwrap();
        let addr = 0x18FF;
        let mapped_addr = 7 * 0x800 + (addr & 0x7FF);
        assert_eq!(mapper.ppu_rom_map(addr).unwrap(), mapped_addr);
    }

    #[test]
    fn test_mmc3_mirroring() {
        let mut mapper = MMC3::new(10, 10).unwrap();
        mapper.cpu_write(0xA000, 0).unwrap();
        let mirror = mapper.pop_mirroring_mode().unwrap();
        assert_eq!(mirror, Mirroring::Vertical);

        mapper.cpu_write(0xA000, 1).unwrap();
        let mirror = mapper.pop_mirroring_mode().unwrap();
        assert_eq!(mirror, Mirroring::Horizontal);

        let mirror = mapper.pop_mirroring_mode();
        assert!(mirror.is_none());

        assert!(mapper.is_pro_ram_read_enable());
        assert!(mapper.is_pro_ram_write_enable());

        mapper.cpu_write(0xA001, 0x00).unwrap();
        assert!(!mapper.is_pro_ram_read_enable());
        assert!(!mapper.is_pro_ram_write_enable());

        mapper.cpu_write(0xA001, 0x40).unwrap();
        assert!(!mapper.is_pro_ram_read_enable());
        assert!(!mapper.is_pro_ram_write_enable());

        mapper.cpu_write(0xA001, 0xC0).unwrap();
        assert!(mapper.is_pro_ram_read_enable());
        assert!(!mapper.is_pro_ram_write_enable());
    }

    #[test]
    fn test_mmc3_irq() {
        let mut mapper = MMC3::new(10, 10).unwrap();
        assert!(!mapper.scanline());

        // Enable irq
        mapper.cpu_write(0xE001, 0).unwrap();
        assert!(mapper.scanline());

        // Set irq_reload to 4
        mapper.cpu_write(0xC000, 4).unwrap();
        for _ in 0..4 {
            assert!(!mapper.scanline());
        }
        assert!(mapper.scanline());
        assert!(!mapper.scanline());
        assert_eq!(mapper.irq_counter, 4);

        // Disable irq
        mapper.cpu_write(0xE000, 1).unwrap();

        for _ in 0..10 {
            assert!(!mapper.scanline());
        }
    }

    #[test]
    fn test_mmc3_error() {
        let mapper = MMC3::new(33, 65);
        assert!(mapper.is_err());

        let mut mapper = MMC3::new(10, 10).unwrap();
        mapper.cpu_write(0x8000, 0b0000_0110).unwrap();
        let result = mapper.cpu_write(0x8001, 20);
        assert!(result.is_err());

        mapper.cpu_write(0x8000, 0b0000_0001).unwrap();
        let result = mapper.cpu_write(0x8001, 80);
        assert!(result.is_err());

        let result = mapper.cpu_rom_map(0x1FFF);
        assert!(result.is_err());
    }
}
