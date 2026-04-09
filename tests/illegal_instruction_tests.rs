use yare::parameterized;


use nes_emulator::instruction_module::illegal_instructions;
use nes_emulator::memory::Memory;
use nes_emulator::cpu::{GenericCpu, MyCpu};

mod common;

#[parameterized(
    zero_mem_value  = {0x00, 0xFF, 0x00, 0b0000_0010},
    zero_ac_value   = {0xFF, 0x00, 0x00, 0b0000_0010},
    carry           = {0xF3, 0x87, 0x41, 0b0000_0001},
    zero_and_carry  = {0x87, 0x01, 0x00, 0b0000_0011},
)]
fn test_alr(mem_val: u8, acc_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, mem_val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = illegal_instructions::alr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_alr_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for ALR";

    // Act
    let result = illegal_instructions::alr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_mem_value      = {0x00, 0xFF, 0x00, 0b0000_0010},
    zero_ac_value       = {0xFF, 0x00, 0x00, 0b0000_0010},
    negative_and_carry  = {0xF3, 0x87, 0x83, 0b1000_0001},
)]
fn test_anc(mem_val: u8, acc_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, mem_val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = illegal_instructions::anc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_anc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for ANC";

    // Act
    let result = illegal_instructions::anc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_mem_value      = {0x00, 0xFF, false, 0x00, 0b0000_0010},
    zero_ac_value       = {0xFF, 0x00, false, 0x00, 0b0000_0010},
    carry_input         = {0x00, 0x00, true,  0x80, 0b1000_0000},
    carry_out           = {0xC0, 0xC0, false, 0x60, 0b0000_0001},
    overflow            = {0xEB, 0x7A, false, 0x35, 0b0100_0000},
    carry_and_overflow  = {0xE3, 0x9D, false, 0x40, 0b0100_0001},
    carry_in_carry_out  = {0x83, 0xF9, true,  0xC0, 0b1100_0001},
    normal_input        = {0x33, 0x55, true,  0x88, 0b1000_0000},
)]
fn test_arr(mem_val: u8, acc_val: u8, carry: bool, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, mem_val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_c_status_flag(carry);

    // Act
    let result = illegal_instructions::arr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_arr_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for ARR";

    // Act
    let result = illegal_instructions::arr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_mem_value      = {0x00, 0xFF, 0xFF, 0b0000_0011},
    zero_acc_value      = {0x02, 0x00, 0x01, 0b1000_0000},
    zero_difference     = {0x04, 0x03, 0x03, 0b0000_0011},
)]
fn test_dcp(mem_val: u8, acc_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, mem_val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = illegal_instructions::dcp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_val, "Difference in Memory value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_dcp_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for DCP";

    // Act
    let result = illegal_instructions::dcp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    sub_wrap_add    = {0x10, 0xFF, true,  0x10, 0b0000_0001},
    no_borrow       = {0x10, 0x07, true,  0x08, 0b0000_0001},
    borrow          = {0x10, 0x07, false, 0x07, 0b0000_0001},
    zero            = {0x08, 0x07, true,  0x00, 0b0000_0011},
    negative_result = {0x08, 0x09, true,  0xFE, 0b1000_0000},
    overflow        = {0x80, 0x00, true,  0x7F, 0b0100_0001},
)]
fn test_isc(ac_val: u8, mem_val: u8, carry: bool, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 0;
    let argument = Some(address);
    let ram = [mem_val, 0, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(ac_val);
    test_cpu.registers.set_c_status_flag(carry);

    // Act
    let result = illegal_instructions::isc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value")
}

#[test]
fn test_isc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for ISC";

    // Act
    let result = illegal_instructions::isc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}


#[parameterized(
    five_and_nine               = {0x05, 0x09, 0x01, 0b0000_0000},
    f_a_and_a_nine              = {0xFA, 0xA9, 0xA8, 0b1000_0000},
    f_f_and_zero                = {0xFF, 0x00, 0x00, 0b0000_0010},
    zero_and_a_a                = {0x00, 0xAA, 0x00, 0b0000_0010},
    eight_zero_and_five_five    = {0x80, 0x55, 0x00, 0b0000_0010},
    eight_f_and_nine_six        = {0x8F, 0x96, 0x86, 0b1000_0000},
)]
fn test_las(sp_val: u8, mem_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 0;
    let argument = Some(address);
    let ram = [mem_val, 0, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_sp(sp_val);

    // Act
    let result = illegal_instructions::las(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sp(), expected_val, "Difference in Stack Pointer value");
    assert_eq!(test_cpu.registers.fetch_x(), expected_val, "Difference in Register value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value")
}

#[test]
fn test_las_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for LAS";

    // Act
    let result = illegal_instructions::las(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    normal          = {0x08, 0x08, 0b0000_0000},
    zero            = {0x00, 0x00, 0b0000_0010},
    negative        = {0xFE, 0xFE, 0b1000_0000},
)]
fn test_lax(mem_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 0;
    let argument = Some(address);
    let ram = [mem_val, 0, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);

    // Act
    let result = illegal_instructions::lax(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_x(), expected_val, "Difference in Register value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value")
}

#[test]
fn test_lax_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for LAX";

    // Act
    let result = illegal_instructions::lax(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    // The names are based on the values after the ROL operation
    // (0 <- 0x04 <- 1 =) 0x09 & 0x05
    five_and_nine_no_carry              = {0x05, 0x04, true,    0x09, 0x01, 0b0000_0000},
    // (1 <- 0x84 <- 1 =) 0x09 & 0x05
    five_and_nine_carry                 = {0x05, 0x84, true,    0x09, 0x01, 0b0000_0001},
    // (0 <- 0x54 <- 1 =) 0xA9 & 0xFA
    f_a_and_a_nine_no_carry             = {0xFA, 0x54, true,    0xA9, 0xA8, 0b1000_0000},
    // (1 <- 0xD4 <- 1 =) 0xA9 & 0xFA
    f_a_and_a_nine_carry                = {0xFA, 0xD4, true,    0xA9, 0xA8, 0b1000_0001},
    // (0 <- 0x00 <- 0 =) 0x00 & 0xFF
    f_f_and_zero_no_carry               = {0xFF, 0x00, false,   0x00, 0x00, 0b0000_0010},
    // (1 <- 0x80 <- 0 =) 0x00 & 0xFF
    f_f_and_zero_carry                  = {0xFF, 0x80, false,   0x00, 0x00, 0b0000_0011},
    // (0 <- 0x55 <- 0 =) 0xAA & 0x00
    zero_and_a_a_no_carry               = {0x00, 0x55, false,   0xAA, 0x00, 0b0000_0010},
    // (1 <- 0xD5 <- 0 =) 0xAA & 0x00
    zero_and_a_a_carry                  = {0x00, 0xD5, false,   0xAA, 0x00, 0b0000_0011},
    // (0 <- 0x2A <- 1 =) 0x55 & 0x80
    eight_zero_and_five_five_no_carry   = {0x80, 0x2A, true,    0x55, 0x00, 0b0000_0010},
    // (1 <- 0xAA <- 1 =) 0x55 & 0x80
    eight_zero_and_five_five_carry      = {0x80, 0xAA, true,    0x55, 0x00, 0b0000_0011},
    // (0 <- 0x4B <- 0 =) 0x96 & 0x8F
    eight_f_and_nine_six_no_carry       = {0x8F, 0x4B, false,   0x96, 0x86, 0b1000_0000},
    // (1 <- 0xCB <- 0 =) 0x96 & 0x8F
    eight_f_and_nine_six_carry          = {0x8F, 0xCB, false,   0x96, 0x86, 0b1000_0001},
)]
fn test_rla(acc_val: u8, mem_val: u8, carry: bool, expected_mem_val: u8, expected_acc_val:u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_c_status_flag(carry);

    // Act
    let result = illegal_instructions::rla(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_mem_val, "Difference in Memory value");
    assert_eq!(test_cpu.registers.fetch_ac(), expected_acc_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_rla_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for RLA";

    // Act
    let result = illegal_instructions::rla(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    // The test names are based on the ADD operation, between brackets the ROR operation is symbolized
    // 0x05 + (0 -> 0x0E -> 0 =) 0x07
    two_positive_no_carry                   = {0x05, 0x0E, false,   0x07, 0x0C, 0b0000_0000},
    // 0x04 + (0 -> 0xD3 -> 1 =) 0x69 + 1
    two_positive_carry                      = {0x04, 0xD3, false,   0x69, 0x6E, 0b0000_0000},
    // 0x04 + (1 -> 0xF8 -> 0 = 0xFC =) -0x04
    positive_and_negative_no_carry_zero     = {0x04, 0xF8, true,    0xFC, 0x00, 0b0000_0011},
    // 0x05 + (1 -> 0xF8 -> 0 = 0xFC =) -0x04 (or 5 + 252)
    positive_and_negative_no_carry_positive = {0x05, 0xF8, true,    0xFC, 0x01, 0b0000_0001},
    // 0x04 + (1 -> 0xF9 -> 1 = 0xFC =) -0x04 + 1 (or 4 + 252 + 1)
    positive_and_negative_carry_positive    = {0x04, 0xF9, true,    0xFC, 0x01, 0b0000_0001},
    // 0x04 + (1 -> 0xF6 -> 0 = 0xFB =) -0x05
    positive_and_negative_no_carry_negative = {0x04, 0xF6, true,    0xFB, 0xFF, 0b1000_0000},
    // 0x04 + (1 -> 0xF5 -> 1 = 0xFA =) -0x06 + 1
    positive_and_negative_carry_negative    = {0x04, 0xF5, true,    0xFA, 0xFF, 0b1000_0000},
    // 0x255 + (0 -> 0x02 -> 0 =) 0x01 (or -0x01 + 0x01)
    no_carry_carry_result                   = {0xFF, 0x02, false,   0x01, 0x00, 0b0000_0011},
    // 0x255 + (0 -> 0x03 -> 1 =) 0x01 + 1
    carry_carry_result                      = {0xFF, 0x03, false,   0x01, 0x01, 0b0000_0001},
    // 0x7F + (0 -> 0x02 -> 0 =) 0x01
    two_positive_no_carry_overflow          = {0x7F, 0x02, false,   0x01, 0x80, 0b1100_0000},
    // 0x79 + (0 -> 0x0D -> 1 =) 0x06 + 1
    two_positive_carry_overflow             = {0x79, 0x0D, false,   0x06, 0x80, 0b1100_0000},
)]
fn test_rra(acc_val: u8, mem_val: u8, carry: bool, expected_mem_val: u8, expected_acc_val:u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_c_status_flag(carry);

    // Act
    let result = illegal_instructions::rra(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_mem_val, "Difference in Memory value");
    assert_eq!(test_cpu.registers.fetch_ac(), expected_acc_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_rra_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for RRA";

    // Act
    let result = illegal_instructions::rra(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_zero_and_zero_zero     = {0x00, 0x00, 0x00},
    zero_f_and_zero_f           = {0x0F, 0x0F, 0x0F},
    f_f_and_f_f                 = {0xFF, 0xFF, 0xFF},
    a_five_and_fize_a           = {0xA5, 0x5A, 0x00},
    six_three_and_six_three     = {0x63, 0x63, 0x63},
    six_three_and_three_siz     = {0x63, 0x36, 0x22},
    seven_two_and_a_nine        = {0x72, 0xa9, 0x20},
)]
fn test_sax(acc_val: u8, x_val: u8, expected_val: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_x(x_val);

    // Act
    let result = illegal_instructions::sax(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_val, "Difference in Memory value");
    assert_eq!(test_cpu.registers.fetch_sr(), 0, "Difference in Status Register value");
}

#[test]
fn test_sax_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for SAX";

    // Act
    let result = illegal_instructions::sax(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    two_same_positive           = {0xFF, 0x06, 0x06, 0x00, 0b0000_0011},
    two_same_negative           = {0xF3, 0xFF, 0xF3, 0x00, 0b0000_0011},
    big_positive_no_overflow    = {0xFF, 0x7A, 0xFD, 0x7D, 0b0000_0000},
    big_positive_overflow       = {0x7A, 0x7A, 0xF0, 0x8A, 0b1000_0000},
    small_positive_no_overflow  = {0x06, 0xAE, 0xFD, 0x09, 0b0000_0000},
    small_positive_overflow     = {0xAE, 0x06, 0x09, 0xFD, 0b1000_0000},
    big_negative_no_verflow     = {0xFA, 0xFA, 0x03, 0xF7, 0b1000_0001},
    big_negative_overflow       = {0xFA, 0xFE, 0x7F, 0x7B, 0b0000_0001},
    small_negative_no_overflow  = {0x83, 0xA7, 0x02, 0x81, 0b1000_0001},
    small_negative_overflow     = {0xA7, 0x83, 0x05, 0x7e, 0b0000_0001},
)]
fn test_sbx(acc_val: u8, x_val: u8, mem_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_x(x_val);
    test_cpu.cpu_write(address, mem_val, &mut test_ppu).unwrap();

    // Act
    let result = illegal_instructions::sbx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_x(), expected_val, "Difference in Register value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_sbx_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for SBX";

    // Act
    let result = illegal_instructions::sbx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    store_in_0x02ff_no_page_boundary    = {0xA7, 0xB3, 0x02, 0x02FF, 0x03},
    store_in_0x0300_page_boundary       = {0xA7, 0xB3, 0x02, 0x0300, 0x00},
    store_in_0x1103_no_page_boundary    = {0x3B, 0x91, 0x11, 0x1101, 0x10},
    store_in_0x1103_page_boundary       = {0x3B, 0x91, 0x10, 0x1101, 0x00},
)]
fn test_sha(acc_val: u8, x_val: u8, high_address: u8, address: u16, expected: u8) {
    // Arrange
    let address = address;
    let argument = Some(address);
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    // Set pc, pc is already incremented to point to the next instruction
    test_cpu.registers.set_pc(3);
    // Set up the high byte part of the argument of the instruction in memory
    test_cpu.cpu_write(2, high_address, &mut test_ppu).unwrap();
    // Set the other parameters
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_x(x_val);

    // Act
    let result = illegal_instructions::sha(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected, "Difference in Register value");
    assert_eq!(test_cpu.registers.fetch_sr(), 0, "Difference in Status Register value");
}

#[test]
fn test_sha_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for SHA";

    // Act
    let result = illegal_instructions::sha(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    store_in_0x02ff_no_page_boundary    = {0xB3, 0x02, 0x02FF, 0x03},
    store_in_0x0300_page_boundary       = {0xB3, 0x02, 0x0300, 0x00},
    store_in_0x1103_no_page_boundary    = {0x91, 0x11, 0x1101, 0x10},
    store_in_0x1103_page_boundary       = {0x91, 0x10, 0x1101, 0x00},
)]
fn test_shx(x_val: u8, high_address: u8, address: u16, expected: u8) {
    // Arrange
    let address = address;
    let argument = Some(address);
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    // Set pc, pc is already incremented to point to the next instruction
    test_cpu.registers.set_pc(3);
    // Set up the high byte part of the argument of the instruction in memory
    test_cpu.cpu_write(2, high_address, &mut test_ppu).unwrap();
    // Set the other parameters
    test_cpu.registers.set_x(x_val);

    // Act
    let result = illegal_instructions::shx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected, "Difference in Register value");
    assert_eq!(test_cpu.registers.fetch_sr(), 0, "Difference in Status Register value");
}

#[test]
fn test_shx_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for SHX";

    // Act
    let result = illegal_instructions::shx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    store_in_0x02ff_no_page_boundary    = {0xB3, 0x02, 0x02FF, 0x03},
    store_in_0x0300_page_boundary       = {0xB3, 0x02, 0x0300, 0x00},
    store_in_0x1103_no_page_boundary    = {0x91, 0x11, 0x1101, 0x10},
    store_in_0x1103_page_boundary       = {0x91, 0x10, 0x1101, 0x00},
)]
fn test_shy(y_val: u8, high_address: u8, address: u16, expected: u8) {
    // Arrange
    let address = address;
    let argument = Some(address);
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    // Set pc, pc is already incremented to point to the next instruction
    test_cpu.registers.set_pc(3);
    // Set up the high byte part of the argument of the instruction in memory
    test_cpu.cpu_write(2, high_address, &mut test_ppu).unwrap();
    // Set the other parameters
    test_cpu.registers.set_y(y_val);

    // Act
    let result = illegal_instructions::shy(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected, "Difference in Register value");
    assert_eq!(test_cpu.registers.fetch_sr(), 0, "Difference in Status Register value");
}

#[test]
fn test_shy_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for SHY";

    // Act
    let result = illegal_instructions::shy(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_zero_and_zero_zero     = {0x00, 0x00, 0x00, 0x00, 0b0000_0010},
    zero_zero_and_f_f           = {0x00, 0xFF, 0x00, 0xFF, 0b1000_0000},
    f_f_and_zero_zero           = {0xFF, 0x00, 0xFE, 0xFE, 0b1000_0001},
    f_f_and_f_f                 = {0xFF, 0xFF, 0xFE, 0xFF, 0b1000_0001},
    five_five_and_five_five     = {0x55, 0x55, 0xAA, 0xFF, 0b1000_0000},
    a_a_and_a_a                 = {0xAA, 0xAA, 0x54, 0xFE, 0b1000_0001},
    a_a_and_five_five           = {0xAA, 0x55, 0x54, 0x55, 0b0000_0001},
    five_five_and_a_a           = {0x55, 0xAA, 0xAA, 0xAA, 0b1000_0000},
    three_six_and_seven_b       = {0x36, 0x7B, 0x6C, 0x7F, 0b0000_0000},
)]
fn test_slo(mem_val: u8, acc_val: u8, expected_mem: u8, expected_acc: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, mem_val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = illegal_instructions::slo(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_mem, "Difference in Memory value");
    assert_eq!(test_cpu.registers.fetch_ac(), expected_acc, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_slo_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for SLO";

    // Act
    let result = illegal_instructions::slo(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_zero_and_zero_zero     = {0x00, 0x00, 0x00, 0x00, 0b0000_0010},
    zero_zero_and_f_f           = {0x00, 0xFF, 0x00, 0xFF, 0b1000_0000},
    f_f_and_zero_zero           = {0xFF, 0x00, 0x7F, 0x7F, 0b0000_0001},
    f_f_and_f_f                 = {0xFF, 0xFF, 0x7F, 0x80, 0b1000_0001},
    five_five_and_five_five     = {0x55, 0x55, 0x2A, 0x7F, 0b0000_0001},
    a_a_and_a_a                 = {0xAA, 0xAA, 0x55, 0xFF, 0b1000_0000},
    a_a_and_five_five           = {0xAA, 0x55, 0x55, 0x00, 0b0000_0010},
    five_five_and_a_a           = {0x55, 0xAA, 0x2A, 0x80, 0b1000_0001},
    three_six_and_seven_b       = {0x36, 0x7B, 0x1B, 0x60, 0b0000_0000},
)]
fn test_sre(mem_val: u8, acc_val: u8, expected_mem: u8, expected_acc: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, mem_val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = illegal_instructions::sre(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_mem, "Difference in Memory value");
    assert_eq!(test_cpu.registers.fetch_ac(), expected_acc, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_sre_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for SRE";

    // Act
    let result = illegal_instructions::sre(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    store_in_0x02ff_no_page_boundary    = {0xA7, 0xB3, 0x02, 0x02FF, 0x03, 0xA3},
    store_in_0x0300_page_boundary       = {0xA7, 0xB3, 0x02, 0x0300, 0x00, 0xA3},
    store_in_0x1103_no_page_boundary    = {0x3B, 0x91, 0x11, 0x1101, 0x10, 0x11},
    store_in_0x1103_page_boundary       = {0x3B, 0x91, 0x10, 0x1101, 0x00, 0x11},
)]
fn test_tas(acc_val: u8, x_val: u8, high_address: u8, address: u16, expected_val: u8, expected_sp: u8) {
    // Arrange
    let address = address;
    let argument = Some(address);
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    // Set pc, pc is already incremented to point to the next instruction
    test_cpu.registers.set_pc(3);
    // Set up the high byte part of the argument of the instruction in memory
    test_cpu.cpu_write(2, high_address, &mut test_ppu).unwrap();
    // Set the other parameters
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_x(x_val);

    // Act
    let result = illegal_instructions::tas(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_val, "Difference in Register value");
    assert_eq!(test_cpu.registers.fetch_sp(), expected_sp, "Difference in Stack Pointer value");
    assert_eq!(test_cpu.registers.fetch_sr(), 0, "Difference in Status Register value");
}

#[test]
fn test_tas_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for TAS";

    // Act
    let result = illegal_instructions::tas(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    no_borrow       = {0x10, 0x08, 0b0000_0001, 0x08, 0b0000_0001},
    borrow          = {0x10, 0x08, 0b0000_0000, 0x07, 0b0000_0001},
    zero            = {0x08, 0x08, 0b0000_0001, 0x00, 0b0000_0011},
    negative_result = {0x08, 0x0A, 0b0000_0001, 0xFE, 0b1000_0000},
    overflow        = {0x80, 0x01, 0b0000_0001, 0x7F, 0b0100_0001},
)]
fn test_usbc(acc_val: u8, mem_val: u8, status: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 0;
    let argument = Some(address);
    let ram = [mem_val, 0, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_sr(status);

    // Act
    let result = illegal_instructions::usbc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val, "Difference in Accumulator value");
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value")
}

#[test]
fn test_usbc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for USBC";

    // Act
    let result = illegal_instructions::usbc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[test]
fn test_nop() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let sr = test_cpu.registers.fetch_sr();
    let mut test_ppu = None;

    // Act
    let result = illegal_instructions::nop(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}