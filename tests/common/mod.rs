use nes_emulator::cpu::MyCpu;
use nes_emulator::memory::TestMemory;

pub fn setup_test_cpu(ram: [u8; 8]) -> MyCpu<TestMemory> {
    MyCpu::<TestMemory>::new(ram)
}