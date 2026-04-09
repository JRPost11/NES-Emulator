use log::LevelFilter;
use tudelft_nes_ppu::run_cpu;


use nes_emulator::cpu::MyCpu;
use nes_emulator::memory::Memory;

fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let rom = include_bytes!("../given_roms/nrom-test.nes");
    // let rom = include_bytes!("../game_roms/tetris.nes");
    // let rom = include_bytes!("../mario.nes");

    let cpu = MyCpu::<Memory>::new(rom).expect("Failed to initialize cpu");
    let mirroring = cpu.memory.get_mirroring_mode();

    log::info!("running cpu");
    run_cpu(cpu, mirroring);
}

#[cfg(test)]
mod tests {
    use crate::Memory;
    use crate::MyCpu;
    use log::LevelFilter;
    use tudelft_nes_test::{run_tests, TestSelector};
    use yare::parameterized;
    use std::sync::Once;

    static INIT: Once = Once::new();

    fn init() {
        INIT.call_once(|| {
            env_logger::builder().filter_level(LevelFilter::Info).init();
        })
    }

    #[parameterized(
        nrom_test       = {TestSelector::NROM_TEST},
        official_instrs = {TestSelector::OFFICIAL_INSTRS},
        all_instrs      = {TestSelector::ALL_INSTRS},
    )]
    fn test_all(test: TestSelector) {
        init();
        // NROM_TEST, OFFICIAL_INSTRS (MMC1), NESTEST (NROM), ALL_INSTRS (MMC1), ALL, DEFAULT (OFFICIAL + NROM)
        let result = run_tests::<MyCpu<Memory>>(test);
        println!("{:?}", result);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }

    // This test will always fill, due to the setup of the test. In output example (nestest.log),
    // the test automatically stops after almost 9000 instruction. Our program does not and will
    // start to execute instruction in RAM, eventually encountering an invalid opcode. Since our
    // pipeline on gitlab checks if al tests are passing, this test is normally ignored.
    // To verify if the right output is generated, make sure that the print statements in the
    // fetch_and_decode function in cpu.rs are uncommented and run:
    // cargo test test_nestest -- --ignored > output.txt
    // After it has crashed, run compare.py to check whether the output is the same.
    #[test]
    #[ignore]
    fn test_nestest() {
        let result = run_tests::<MyCpu<Memory>>(TestSelector::NESTEST);
        println!("{:?}", result);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }
}
