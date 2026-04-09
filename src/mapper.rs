use tudelft_nes_ppu::Mirroring;

use crate::error::MemoryError;

mod mmc1;
mod nrom;
mod mmc3;

pub use {mmc1::MMC1, mmc3::MMC3, nrom::NROM};

pub trait Mapper: 'static + Send + Sync {
    /// Used to map an address into the cartridge ROM
    fn cpu_rom_map(&self, address: usize) -> Result<usize, MemoryError>;

    /// Used by the PPU to map an address to CHR ROM or RAM
    fn ppu_rom_map(&self, address: usize) -> Result<usize, MemoryError>;

    /// Used to map an address into cartridge ROM
    fn cpu_write(&mut self, address: usize, data: u8) -> Result<(), MemoryError>;

    fn is_pro_ram_read_enable(&self) -> bool;
    fn is_pro_ram_write_enable(&self) -> bool;
    fn pop_mirroring_mode(&mut self) -> Option<Mirroring>;
    fn scanline(&mut self) -> bool;
}
