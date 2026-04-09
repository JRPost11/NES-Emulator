use yare::parameterized;

use nes_emulator::cpu::{GenericCpu, MyCpu};
use nes_emulator::instruction_module::instructions;
use nes_emulator::memory::{Memory};
use nes_emulator::register::StatusFlags;

mod common;
    
#[parameterized(
    // 0x05 + 0x07
    two_positive_no_carry                   = {0x05, 0x07, false,   0x0C, 0b0000_0000},
    // 0x04 + 0x69 + 1
    two_positive_carry                      = {0x04, 0x69, true,    0x6E, 0b0000_0000},
    // 0x04 + -0x04
    positive_and_negative_no_carry_zero     = {0x04, 0xfc, false,   0x00, 0b0000_0011},
    // 0x05 + -0x04 or (4 + 5 + 252)
    positive_and_negative_no_carry_positive = {0x05, 0xfc, false,   0x01, 0b0000_0001},
    // 0x04 + -0x04 + 1 (or 4 + 252 + 1)
    positive_and_negative_carry_positive    = {0x04, 0xfc, true,    0x01, 0b0000_0001},
    // 0x04 + -0x05
    positive_and_negative_no_carry_negative = {0x04, 0xfb, false,   0xFF, 0b1000_0000},
    // 0x04 + -0x06 + 1
    positive_and_negative_carry_negative    = {0x04, 0xfa, true,    0xFF, 0b1000_0000},
    // 0x255 + 0x01 or -0x01 + 0x01
    no_carry_carry_result                   = {0xFF, 0x01, false,   0x00, 0b0000_0011},
    // 0x255 + 0x01 + 1
    carry_carry_result                      = {0xFF, 0x01, true,    0x01, 0b0000_0001},
    // 0x7F + 0x01
    two_positive_no_carry_overflow          = {0x7F, 0x01, false,   0x80, 0b1100_0000},
    // 0x79 + 0x06 + 1
    two_positive_carry_overflow             = {0x79, 0x06, true,    0x80, 0b1100_0000},
)]
fn test_adc(acc_val: u8, mem_val: u8, carry: bool, expected_val: u8, expected_status: u8) {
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
    let result = instructions::adc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_ac(),
        expected_val,
        "Difference in Accumulator value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Status Register"
    );
}

#[test]
fn test_adc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for ADC";

    // Act
    let result = instructions::adc(&mut test_cpu, argument, &mut test_ppu);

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
fn test_and(acc_val: u8, mem_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = instructions::and(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_ac(),
        expected_val,
        "Difference in Accumulator value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Status Register"
    );
}

#[test]
fn test_and_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for AND";

    // Act
    let result = instructions::and(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    acc_old_carry_zero_new_carry_zero   = {0b0110_1010, false,  0b1101_0100, 0b1000_0000},
    acc_old_carry_one_new_carry_zero    = {0b1010_0110, false,  0b0100_1100, 0b0000_0001},
    acc_old_carry_zero_new_carry_one    = {0b0110_1010, true,   0b1101_0100, 0b1000_0000},
    acc_old_carry_one_new_carry_one     = {0b1010_0110, true,   0b0100_1100, 0b0000_0001},
    acc_zero                            = {0b1000_0000, false,  0b0000_0000, 0b0000_0011},
)]
fn test_asl_accumulator(acc_val: u8, carry: bool, expected_val: u8, expected_status: u8) {
    // Arrange
    let argument = None;
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);
    test_cpu.registers.set_c_status_flag(carry);

    // Act
    let result = instructions::asl(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_ac(),
        expected_val,
        "Difference in Accumulator value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Status Register"
    );
}

#[parameterized(
    mem_old_carry_zero_new_carry_zero   = {0b0110_1010, false, 0b1101_0100, 0b1000_0000},
    mem_old_carry_one_new_carry_zero    = {0b1010_0110, false, 0b0100_1100, 0b0000_0001},
    mem_old_carry_zero_new_carry_one    = {0b0110_1010, true,  0b1101_0100, 0b1000_0000},
    mem_old_carry_one_new_carry_one     = {0b1010_0110, true,  0b0100_1100, 0b0000_0001},
    mem_zero                            = {0b1000_0000, false, 0b0000_0000, 0b0000_0011},
)]
fn test_asl_memory(mem_val: u8, carry: bool, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_c_status_flag(carry);

    // Act
    let result = instructions::asl(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.cpu_read(address, &mut test_ppu).unwrap(),
        expected_val,
        "Difference in Memory value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Status Register"
    );
}

#[parameterized(
    carry_set   = {true, 0x04, 0x0002},
    carry_clear = {false, 0x53, 0x0053},
)]
fn test_bcc(carry: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_pc(2);
    test_cpu.registers.set_c_status_flag(carry);
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::bcc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_bcc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BCC";

    // Act
    let result = instructions::bcc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    carry_set   = {true, 0x04, 0x0004},
    carry_clear = {false, 0x53, 0x002},
)]
fn test_bcs(carry: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_pc(2);
    test_cpu.registers.set_c_status_flag(carry);
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::bcs(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_bcs_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BCS";

    test_cpu.registers.set_c_status_flag(true);


    // Act
    let result = instructions::bcs(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_set    = {true, 0x04, 0x0004},
    zero_clear  = {false, 0x53, 0x0002},
)]
fn test_beq(zero: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_pc(2);
    if zero {
        test_cpu.registers.set_status_flag(StatusFlags::Zero);
    } else {
        test_cpu.registers.reset_status_flag(StatusFlags::Zero);
    }
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::beq(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_beq_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BEQ";
    
    test_cpu.registers.set_status_flag(StatusFlags::Zero);

    // Act
    let result = instructions::beq(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    all_ones_all_zeros      = {0xFF, 0x00, 0b0000_0010},
    all_zeros_all_ones      = {0x00, 0xFF, 0b1100_0010},
    negative_same_val       = {0x81, 0x81, 0b1000_0000},
    negative_different_val  = {0x0F, 0x93, 0b1000_0000},
    overflow_same_val       = {0x78, 0x78, 0b0100_0000},
    overflow_different_val  = {0xF6, 0x42, 0b0100_0000},
    just_same_val           = {0x33, 0x33, 0b0000_0000},
    inverse_negative        = {0x55, 0xAA, 0b1000_0010},
    inverse_no_other_flags  = {0xC5, 0x3A, 0b0000_0010},
)]
fn test_bit(acc_val: u8, mem_val: u8, expected_sr: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);
    test_cpu.cpu_write(3, mem_val, &mut test_ppu).unwrap();

    // Act
    let result = instructions::bit(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_sr,
        "Difference in Status Register"
    );
}

#[test]
fn test_bit_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BIT";

    // Act
    let result = instructions::bit(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    negative_set    = {true, 0x04, 0x0004},
    negative_clear  = {false, 0x53, 0x0002},
)]
fn test_bmi(negative: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_pc(2);
    if negative {
        test_cpu.registers.set_status_flag(StatusFlags::Negative);
    } else {
        test_cpu.registers.reset_status_flag(StatusFlags::Negative);
    }
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::bmi(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_bmi_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BMI";

    test_cpu.registers.set_status_flag(StatusFlags::Negative);

    // Act
    let result = instructions::bmi(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    zero_set    = {true, 0x04, 0x0002},
    zero_clear  = {false, 0x53, 0x0053},
)]
fn test_bne(zero: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_pc(2);
    if zero {
        test_cpu.registers.set_status_flag(StatusFlags::Zero);
    } else {
        test_cpu.registers.reset_status_flag(StatusFlags::Zero);
    }
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::bne(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_bne_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BNE";

    // Act
    let result = instructions::bne(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    negative_set    = {true, 0x04, 0x0002},
    negative_clear  = {false, 0x53, 0x0053},
)]
fn test_bpl(negative: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_pc(2);
    if negative {
        test_cpu.registers.set_status_flag(StatusFlags::Negative);
    } else {
        test_cpu.registers.reset_status_flag(StatusFlags::Negative);
    }
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::bpl(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_bpl_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BPL";

    // Act
    let result = instructions::bpl(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    random_flags_1  = {0b1010_1001, 0x0016, 0b1011_1001},
    random_flags_2  = {0b0110_0010, 0x4305, 0b0111_0010},
)]
fn test_brk(status_register: u8, pc: u16, expected_status: u8) {
    // Arrange
    let argument = None;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;
    
    test_cpu.registers.set_pc(pc);
    test_cpu.registers.set_sr(status_register);

    // Act
    let result = instructions::brk(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu
            .cpu_read(0x0100 + test_cpu.registers.fetch_sp() as u16 + 1, &mut test_ppu)
            .unwrap(),
        expected_status,
        "Difference in Status Register on the stack"
    );
    assert_eq!(
        test_cpu
            .cpu_read(0x0100 + test_cpu.registers.fetch_sp() as u16 + 2, &mut test_ppu)
            .unwrap(),
        ((pc + 1) & 0xFF) as u8,
        "Difference in PCL on the stack"
    );
    assert_eq!(
        test_cpu
            .cpu_read(0x0100 + test_cpu.registers.fetch_sp() as u16 + 3, &mut test_ppu)
            .unwrap(),
        ((pc + 1) >> 8) as u8,
        "Difference in PCH on the stack"
    );
    assert_eq!(
        test_cpu.registers.get_status_flag(StatusFlags::Interrupt),
        1,
        "Difference in Interrupt flag"
    );
    assert_eq!(
        test_cpu.registers.fetch_pc(), 0xC010, "Difference in PC value"
    )
}

#[test]
fn test_brk_error() {
    // Arrange
    let argument = Some(3);
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;
    let expected_error = "Instruction Error: Unnecessary Argument Specified for BRK";

    // Act
    let result = instructions::brk(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    overflow_set    = {true, 0x04, 0x0002},
    overflow_clear  = {false, 0x53, 0x0053},
)]
fn test_bvc(overflow: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_pc(2);
    if overflow {
        test_cpu.registers.set_status_flag(StatusFlags::Overflow);
    } else {
        test_cpu.registers.reset_status_flag(StatusFlags::Overflow);
    }
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::bvc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_bvc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BVC";

    // Act
    let result = instructions::bvc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    overflow_set    = {true, 0x04, 0x0004},
    overflow_clear  = {false, 0x53, 0x0002},
)]
fn test_bvs(overflow: bool, address: u16, expected_pc: u16) {
    // Arrange
    let argument = Some(address);
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_pc(2);
    if overflow {
        test_cpu.registers.set_status_flag(StatusFlags::Overflow);
    } else {
        test_cpu.registers.reset_status_flag(StatusFlags::Overflow);
    }
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::bvs(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        expected_pc,
        "Difference in the PC value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_bvs_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for BVS";
    
    test_cpu.registers.set_status_flag(StatusFlags::Overflow);

    // Act
    let result = instructions::bvs(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    carry_flag_set      = {true},
    carry_flag_reset    = {false},
)]
fn test_clc(carry: bool) {
    // Arrange
    let argument = None;
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);

    let sr = test_cpu.registers.fetch_sr();
    let mut test_ppu = None;
    
    test_cpu.registers.set_c_status_flag(carry);

    // Act
    let result = instructions::clc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.get_status_flag(StatusFlags::Carry),
        0,
        "Difference in Carry flag"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_clc_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error =  "Instruction Error: Unnecessary Argument Specified for CLC";

    // Act
    let result = instructions::clc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    decimal_flag_set    = {true},
    decimal_flag_reset  = {false},
)]
fn test_cld(decimal: bool) {
    // Arrange
    let argument = None;
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    
    match decimal {
        true => test_cpu.registers.set_status_flag(StatusFlags::Carry),
        false => test_cpu.registers.reset_status_flag(StatusFlags::Carry),
    }
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::cld(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.get_status_flag(StatusFlags::Decimal),
        0,
        "Difference in Decimal flag"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_cld_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: Unnecessary Argument Specified for CLD";

    // Act
    let result = instructions::cld(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[parameterized(
    interrupt_flag_set      = {true},
    interrupt_flag_reset    = {false},
)]
fn test_cli(interrupt: bool) {
    // Arrange
    let argument = None;
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    
    match interrupt {
        true => test_cpu.registers.set_status_flag(StatusFlags::Interrupt),
        false => test_cpu.registers.reset_status_flag(StatusFlags::Interrupt),
    }

    // Act
    let result = instructions::cli(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.get_status_flag(StatusFlags::Interrupt),
        0,
        "Difference in Interrupt flag"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), 0b0010_0000, "Difference in the Status Register");
}

#[test]
fn test_cli_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::cli(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for CLI"
    );
}


#[parameterized(
    overflow_flag_set   = {true},
    overflow_flag_reset = {false},
)]
fn test_clv(overflow: bool) {
    // Arrange
    let argument = None;
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);

    let sr = test_cpu.registers.fetch_sr();
    let mut test_ppu = None;
    
    match overflow {
        true => test_cpu.registers.set_status_flag(StatusFlags::Overflow),
        false => test_cpu.registers.reset_status_flag(StatusFlags::Overflow),
    }

    // Act
    let result = instructions::clv(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.get_status_flag(StatusFlags::Overflow),
        0,
        "Difference in Overflow flag"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_clv_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::clv(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for CLV"
    );
}

#[parameterized(
    two_same_positive           = {0x06, 0x06, 0b0000_0011},
    two_same_negative           = {0xF3, 0xF3, 0b0000_0011},
    big_positive_no_overflow    = {0x7A, 0xFD, 0b0000_0000},
    big_positive_overflow       = {0x7A, 0xF0, 0b1000_0000},
    small_positive_no_overflow  = {0x06, 0xFD, 0b0000_0000},
    small_positive_overflow     = {0x06, 0x09, 0b1000_0000},
    big_negative_no_verflow     = {0xFA, 0x03, 0b1000_0001},
    big_negative_overflow       = {0xFA, 0x7F, 0b0000_0001},
    small_negative_no_overflow  = {0x83, 0x02, 0b1000_0001},
    small_negative_overflow     = {0x83, 0x05, 0b0000_0001},
)]
fn test_cmp(acc_val: u8, mem_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = instructions::cmp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_cmp_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::cmp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for CMP"
    );
}

#[parameterized(
    two_same_positive           = {0x06, 0x06, 0b0000_0011},
    two_same_negative           = {0xF3, 0xF3, 0b0000_0011},
    big_positive_no_overflow    = {0x7A, 0xFD, 0b0000_0000},
    big_positive_overflow       = {0x7A, 0xF0, 0b1000_0000},
    small_positive_no_overflow  = {0x06, 0xFD, 0b0000_0000},
    small_positive_overflow     = {0x06, 0x09, 0b1000_0000},
    big_negative_no_verflow     = {0xFA, 0x03, 0b1000_0001},
    big_negative_overflow       = {0xFA, 0x7F, 0b0000_0001},
    small_negative_no_overflow  = {0x83, 0x02, 0b1000_0001},
    small_negative_overflow     = {0x83, 0x05, 0b0000_0001},
)]
fn test_cpx(acc_val: u8, mem_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_x(acc_val);

    // Act
    let result = instructions::cpx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_cpx_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::cpx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for CPX"
    );
}

#[parameterized(
    two_same_positive           = {0x06, 0x06, 0b0000_0011},
    two_same_negative           = {0xF3, 0xF3, 0b0000_0011},
    big_positive_no_overflow    = {0x7A, 0xFD, 0b0000_0000},
    big_positive_overflow       = {0x7A, 0xF0, 0b1000_0000},
    small_positive_no_overflow  = {0x06, 0xFD, 0b0000_0000},
    small_positive_overflow     = {0x06, 0x09, 0b1000_0000},
    big_negative_no_verflow     = {0xFA, 0x03, 0b1000_0001},
    big_negative_overflow       = {0xFA, 0x7F, 0b0000_0001},
    small_negative_no_overflow  = {0x83, 0x02, 0b1000_0001},
    small_negative_overflow     = {0x83, 0x05, 0b0000_0001},
)]
fn test_cpy(acc_val: u8, mem_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_y(acc_val);

    // Act
    let result = instructions::cpy(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status, "Difference in Status Register value");
}

#[test]
fn test_cpy_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::cpy(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for CPY"
    );
}

#[parameterized(
    random_positive_number  = {0x54, 0x53, 0b0000_0000},
    random_negative_number  = {0x84, 0x83, 0b1000_0000},
    zero                    = {0x00, 0xFF, 0b1000_0000},
    one                     = {0x01, 0x00, 0b0000_0010},
    negative_boundary       = {0x80, 0x7F, 0b0000_0000},
)]
fn test_dec(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);

    // Act
    let result = instructions::dec(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.cpu_read(address, &mut test_ppu).unwrap(),
        expected_val,
        "Difference in Memory value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Status Register value"
    );
}

#[test]
fn test_dec_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::dec(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for DEC"
    );
}

#[parameterized(
    random_positive_number  = {0x54, 0x53, 0b0000_0000},
    random_negative_number  = {0x84, 0x83, 0b1000_0000},
    zero                    = {0x00, 0xFF, 0b1000_0000},
    one                     = {0x01, 0x00, 0b0000_0010},
    negative_boundary       = {0x80, 0x7F, 0b0000_0000},
)]
fn test_dex(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let argument = None;
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_x(val);

    // Act
    let result = instructions::dex(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_x(),
        expected_val,
        "Difference in Register value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Register Status value"
    );
}

#[test]
fn test_dex_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::dex(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for DEX"
    );
}

#[parameterized(
    random_positive_number  = {0x54, 0x53, 0b0000_0000},
    random_negative_number  = {0x84, 0x83, 0b1000_0000},
    zero                    = {0x00, 0xFF, 0b1000_0000},
    one                     = {0x01, 0x00, 0b0000_0010},
    negative_boundary       = {0x80, 0x7F, 0b0000_0000},
)]
fn test_dey(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let argument = None;
    let ram = [0, 1, 2, 3, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_y(val);

    // Act
    let result = instructions::dey(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_y(),
        expected_val,
        "Difference in Register value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Status Register value"
    );
}

#[test]
fn test_dey_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::dey(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for DEY"
    );
}

#[parameterized(
    f_0_xor_0_f                 = {0xF0, 0x0F, 0xFF, 0b1000_0000},
    a_a_xor_five_five           = {0xAA, 0x55, 0xFF, 0b1000_0000},
    f_0_xor_f_5                 = {0xF0, 0xF5, 0x05, 0b0000_0000},
    seven_four_xor_seven_four   = {0x74, 0x74, 0x00, 0b0000_0010},
)]
fn test_eor(acc_val: u8, mem_val: u8, expected_val: u8, expected_status: u8) {
    //Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 1, 2, mem_val, 4, 5, 6, 7];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(acc_val);

    // Act
    let result = instructions::eor(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_ac(),
        expected_val,
        "Difference in Accumulator value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        expected_status,
        "Difference in Status Register value"
    );
}

#[test]
fn test_eor_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::eor(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for EOR"
    );
}

#[parameterized (
    zero_value      = {0x00, 0x01, 0b0000_0000},
    positive_value  = {0x03, 0x04, 0b0000_0000},
    negative_value  = {0xF0, 0xF1, 0b1000_0000},
    wrapping_value  = {0xFF, 0x00, 0b0000_0010},
)]
fn test_inc(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 3, 0, val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_pc(0);

    // Act
    let result = instructions::inc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_inc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::inc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for INC"
    );
}

#[parameterized (
    zero_value      = {0x00, 0x01, 0b0000_0000},
    positive_value  = {0x03, 0x04, 0b0000_0000},
    negative_value  = {0xF0, 0xF1, 0b1000_0000},
    wrapping_value  = {0xFF, 0x00, 0b0000_0010},
)]
fn test_inx(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_x(val);

    // Act
    let result = instructions::inx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_x(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_inx_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::inx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for INX"
    );
}

#[parameterized (
    zero_value      = {0x00, 0x01, 0b0000_0000},
    positive_value  = {0x03, 0x04, 0b0000_0000},
    negative_value  = {0xF0, 0xF1, 0b1000_0000},
    wrapping_value  = {0xFF, 0x00, 0b0000_0010},
)]
fn test_iny(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_y(val);

    // Act
    let result = instructions::iny(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_y(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_iny_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::iny(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for INY"
    );
}

#[test]
fn test_jmp() {
    // Arrange
    let address = 2;
    let argument = Some(address);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let sr = test_cpu.registers.fetch_sr();
    let mut test_ppu = None;

    // Act
    let result = instructions::jmp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_pc(), address);
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_jmp_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::jmp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for JMP"
    );
}

#[parameterized(
    random_addresses_1  = {0x0002, 0x4310},
    random_addresses_2  = {0x0198, 0x3192},
)]
fn test_jsr(pc: u16, jump_address: u16) {
    // Arrange
    let address = jump_address;
    let argument = Some(address);
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_pc(pc);
    // In the real use, between fetch and execute, the pc is incremented, so here as well
    test_cpu.registers.increment_pc(3).unwrap();
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::jsr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu
            .cpu_read(0x0100 + test_cpu.registers.fetch_sp() as u16 + 1, &mut test_ppu)
            .unwrap(),
        ((pc + 2) & 0xFF) as u8,
        "Difference in PCL on the stack"
    );
    assert_eq!(
        test_cpu
            .cpu_read(0x0100 + test_cpu.registers.fetch_sp() as u16 + 2, &mut test_ppu)
            .unwrap(),
        ((pc + 2) >> 8) as u8,
        "Difference in PCH on the stack"
    );
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        jump_address,
        "Difference in pc value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_jsr_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_error = "Instruction Error: No Argument Specified for JSR";

    // Act
    let result = instructions::jsr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().to_string(), expected_error);
}

#[test]
fn test_lda() {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, 0xF0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_val = 0xF0;
    let expected_status = 0b1000_0000;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(0);

    // Act
    let result = instructions::lda(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_lda_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::lda(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for LDA"
    );
}

#[test]
fn test_ldx() {
    // Arrange
    let address = 5;
    let argument = Some(address);
    let ram = [1, 1, 1, 1, 1, 0, 1, 1];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_val = 0x00;
    let expected_status = 0b0000_0010;

    test_cpu.registers.set_sr(0);

    // Act
    let result = instructions::ldx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_x(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_ldx_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::ldx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for LDX"
    );
}

#[test]
fn test_ldy() {
    // Arrange
    let address = 7;
    let argument = Some(address);
    let ram = [0, 0, 0, 0, 0, 0, 0, 2];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_val = 2;
    let expected_status = 0b0000_0000;

    test_cpu.registers.set_sr(0);

    // Act
    let result = instructions::ldy(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_y(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_ldy_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::ldy(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for LDY"
    );
}

#[parameterized(
    zero_value      = {0x00, 0x00, 0b0000_0010},
    positive_value  = {0x0F, 0x07, 0b0000_0001},
    negative_value  = {0xF0, 0x78, 0b0000_0000},
)]
fn test_lsr(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 1;
    let argument = Some(address);
    let ram = [0, val, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);

    // Act
    let result = instructions::lsr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[parameterized(
    zero_value      = {0x00, 0x00, 0b0000_0010},
    positive_value  = {0x0F, 0x07, 0b0000_0001},
    negative_value  = {0xF0, 0x78, 0b0000_0000},
)]
fn test_lsr_accumulator(val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let argument = None;
    let ram = [1; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(val);

    // Act
    let result = instructions::lsr(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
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
    let result = instructions::nop(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_nop_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::nop(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for NOP"
    );
}

#[parameterized(
    zero_value      = {0x00, 0x00, 0x00, 0b0000_0010},
    positive_value  = {0x01, 0x32, 0x33, 0b0000_0000},
    negative_value  = {0x80, 0x05, 0x85, 0b1000_0000},
)]
fn test_ora(memory_val: u8, ac_val: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 4;
    let argument = Some(address);
    let ram = [0, 0, 0, 0, memory_val, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(ac_val);

    // Act
    let result = instructions::ora(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_ora_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_ac(0);

    // Act
    let result = instructions::ora(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for ORA"
    );
}

#[test]
fn test_pha() {
    // Arrange
    let argument = None;
    let accumulator = 0x63;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_ac(accumulator);
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::pha(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu
            .cpu_read(0x0100 + test_cpu.registers.fetch_sp() as u16 + 1, &mut test_ppu)
            .unwrap(),
        accumulator,
        "Difference in Accumulator value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_pha_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::pha(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for PHA"
    )
}

#[test]
fn test_php() {
    // Arrange
    let argument = None;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_sr(0b1100_0010);

    // Act
    let result = instructions::php(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu
            .cpu_read(0x0100 + test_cpu.registers.fetch_sp() as u16 + 1, &mut test_ppu)
            .unwrap(),
        0b1111_0010,
        "Difference in Status Register value"
    );
}

#[test]
fn test_php_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::php(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for PHP"
    )
}

#[test]
fn test_pla() {
    // Arrange
    let argument = None;
    let accumulator = 0x23;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let sr = test_cpu.registers.fetch_sr();
    let mut test_ppu = None;

    // Act
    test_cpu
        .cpu_write(0x0100 + test_cpu.registers.fetch_sp() as u16, accumulator, &mut test_ppu)
        .unwrap();
    test_cpu.registers.set_sp(test_cpu.registers.fetch_sp() - 1);
    let result = instructions::pla(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_ac(),
        accumulator,
        "Difference in Accumulator value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_pla_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::pla(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for PLA"
    )
}

#[test]
fn test_plp() {
    // Arrange
    let argument = None;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    // Act
    test_cpu
        .cpu_write(0x0100 + test_cpu.registers.fetch_sp() as u16, 0b1011_0011, &mut test_ppu)
        .unwrap();
    test_cpu.registers.set_sp(test_cpu.registers.fetch_sp() - 1);
    let result = instructions::plp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        0b1010_0011,
        "Difference in Status Register value"
    );
}

#[test]
fn test_plp_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::plp(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for PLP"
    )
}

#[parameterized(
    zero_value      = {0x00, 0b0000_0000, 0x00, 0b0000_0010},
    carry           = {0x00, 0b0000_0001, 0x01, 0b0000_0000},
    negative_value  = {0xFF, 0b0000_0000, 0xFE, 0b1000_0001},
)]
fn test_rol(val: u8, status: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 3;
    let argument = Some(address);
    let ram = [0, 0, 0, val, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(status);

    // Act
    let result = instructions::rol(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[parameterized(
    zero_value      = {0x00, 0b0000_0000, 0x00, 0b0000_0010},
    carry           = {0x00, 0b0000_0001, 0x01, 0b0000_0000},
    negative_value  = {0xFF, 0b0000_0000, 0xFE, 0b1000_0001},
)]
fn test_rol_accumulator(val: u8, status: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_ac(val);
    test_cpu.registers.set_sr(status);

    // Act
    let result = instructions::rol(&mut test_cpu, None, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[parameterized(
    zero_value      = {0x00, 0b0000_0000, 0x00, 0b0000_0010},
    carry           = {0x00, 0b0000_0001, 0x80, 0b1000_0000},
    negative_value  = {0xFF, 0b0000_0000, 0x7F, 0b0000_0001},
)]
fn test_ror(val: u8, status: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 5;
    let argument = Some(address);
    let ram = [0, 0, 0, 0, 0, val, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_sr(status);

    // Act
    let result = instructions::ror(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[parameterized(
    zero_value      = {0x00, 0b0000_0000, 0x00, 0b0000_0010},
    carry           = {0x00, 0b0000_0001, 0x80, 0b1000_0000},
    negative_value  = {0xFF, 0b0000_0000, 0x7F, 0b0000_0001},
)]
fn test_ror_accumulator(val: u8, status: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_ac(val);
    test_cpu.registers.set_sr(status);

    // Act
    let result = instructions::ror(&mut test_cpu, None, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_rti() {
    // Arrange
    let argument = None;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    // Act
    test_cpu
        .cpu_write(0x0100 + test_cpu.registers.fetch_sp() as u16, 0x45, &mut test_ppu)
        .unwrap();
    test_cpu.registers.set_sp(test_cpu.registers.fetch_sp() - 1);
    test_cpu
        .cpu_write(0x0100 + test_cpu.registers.fetch_sp() as u16, 0x12, &mut test_ppu)
        .unwrap();
    test_cpu.registers.set_sp(test_cpu.registers.fetch_sp() - 1);
    test_cpu
        .cpu_write(0x0100 + test_cpu.registers.fetch_sp() as u16, 0b1011_0011, &mut test_ppu)
        .unwrap();
    test_cpu.registers.set_sp(test_cpu.registers.fetch_sp() - 1);
    let result = instructions::rti(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        0x4512,
        "Difference in pc value"
    );
    assert_eq!(
        test_cpu.registers.fetch_sr(),
        0b1010_0011,
        "Difference in Status Register value"
    );
}

#[test]
fn test_rti_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::rti(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for RTI"
    );
}

#[test]
fn test_rts() {
    // Arrange
    let argument = None;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let sr = test_cpu.registers.fetch_sr();
    let mut test_ppu = None;

    // Act
    test_cpu
        .cpu_write(0x0100 + test_cpu.registers.fetch_sp() as u16, 0x45, &mut test_ppu)
        .unwrap();
    test_cpu.registers.set_sp(test_cpu.registers.fetch_sp() - 1);
    test_cpu
        .cpu_write(0x0100 + test_cpu.registers.fetch_sp() as u16, 0x12, &mut test_ppu)
        .unwrap();
    test_cpu.registers.set_sp(test_cpu.registers.fetch_sp() - 1);
    let result = instructions::rts(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_pc(),
        0x4513,
        "Difference in pc value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_rts_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::rts(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for RTS"
    );
}

#[parameterized(
    no_borrow       = {0x10, 0x08, 0b0000_0001, 0x08, 0b0000_0001},
    borrow          = {0x10, 0x08, 0b0000_0000, 0x07, 0b0000_0001},
    zero            = {0x08, 0x08, 0b0000_0001, 0x00, 0b0000_0011},
    negative_result = {0x08, 0x0A, 0b0000_0001, 0xFE, 0b1000_0000},
    overflow        = {0x80, 0x01, 0b0000_0001, 0x7F, 0b0100_0001},
)]
fn test_sbc(ac_val: u8, memory_val: u8, status: u8, expected_val: u8, expected_status: u8) {
    // Arrange
    let address = 0;
    let argument = Some(address);
    let ram = [memory_val, 0, 0, 0, 0, 0, 0, 0];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_ac(ac_val);
    test_cpu.registers.set_sr(status);

    // Act
    let result = instructions::sbc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), expected_val);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status)
}

#[test]
fn test_sbc_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::sbc(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: No Argument Specified for SBC"
    );
}

#[test]
fn test_sec() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b00000001;

    test_cpu.registers.set_sr(0);

    // Act
    let result = instructions::sec(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_sec_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::sec(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for SEC"
    );
}

#[test]
fn test_sed() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b00001000;

    test_cpu.registers.set_sr(0);

    // Act
    let result = instructions::sed(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_sed_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::sed(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for SED"
    );
}

#[test]
fn test_sei() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b00000100;

    test_cpu.registers.set_sr(0);

    // Act
    let result = instructions::sei(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_sei_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::sei(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for SEI"
    );
}

#[test]
fn test_sta() {
    // Arrange
    let address = 2;
    let argument = Some(address);
    let accumulator_value = 11;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_ac(accumulator_value);
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::sta(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.cpu_read(address, &mut test_ppu).unwrap(),
        accumulator_value
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_sta_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_ac(1);

    // Act
    let result = instructions::sta(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
}

#[test]
fn test_stx() {
    // Arrange
    let address = 2;
    let argument = Some(address);
    let x_value = 11;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_x(x_value);
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::stx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), x_value);
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_stx_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_x(1);

    // Act
    let result = instructions::stx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
}

#[test]
fn test_sty() {
    // Arrange
    let address = 2;
    let argument = Some(address);
    let y_value = 11;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_y(y_value);
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::sty(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.cpu_read(address, &mut test_ppu).unwrap(), y_value);
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_sty_error() {
    // Arrange
    let argument = None;
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    test_cpu.registers.set_y(1);

    // Act
    let result = instructions::sty(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
}

#[test]
fn test_tax() {
    // Arrange
    let argument = None;
    let accumulator_value = 0;
    let ram = [1; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b00000010;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(accumulator_value);

    // Act
    let result = instructions::tax(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_x(), accumulator_value);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_tax_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::tax(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for TAX"
    );
}

#[test]
fn test_tay() {
    // Arrange
    let argument = None;
    let accumulator_value = 0xF0;
    let ram = [1; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b10000000;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_ac(accumulator_value);

    // Act
    let result = instructions::tay(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_y(), accumulator_value);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_tay_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::tay(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for TAY"
    );
}

#[test]
fn test_tsx() {
    // Arrange
    let argument = None;
    let stack_pointer_value = 2;
    let ram = [1; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b00000000;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_sp(stack_pointer_value);

    // Act
    let result = instructions::tsx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_x(), stack_pointer_value);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_tsx_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::tsx(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for TSX"
    );
}

#[test]
fn test_txa() {
    // Arrange
    let argument = None;
    let x_value = 2;
    let ram = [1; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b00000000;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_x(x_value);

    // Act
    let result = instructions::txa(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), x_value);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_txa_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::txa(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for TXA"
    );
}

#[test]
fn test_txs() {
    // Arrange
    let argument = None;
    let x_value = 2;
    let rom = include_bytes!("../given_roms/nrom-test.nes");
    let mut test_cpu = MyCpu::<Memory>::new(rom).unwrap();
    let mut test_ppu = None;

    test_cpu.registers.set_x(x_value);
    let sr = test_cpu.registers.fetch_sr();

    // Act
    let result = instructions::txs(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(
        test_cpu.registers.fetch_sp(),
        x_value,
        "Difference in Stack Pointer value"
    );
    assert_eq!(test_cpu.registers.fetch_sr(), sr, "Difference in the Status Register");
}

#[test]
fn test_txs_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::txs(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for TXS"
    );
}

#[test]
fn test_tya() {
    // Arrange
    let argument = None;
    let y_value = 2;
    let ram = [1; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;
    let expected_status = 0b00000000;

    test_cpu.registers.set_sr(0);
    test_cpu.registers.set_y(y_value);

    // Act
    let result = instructions::tya(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_ok());
    assert_eq!(test_cpu.registers.fetch_ac(), y_value);
    assert_eq!(test_cpu.registers.fetch_sr(), expected_status);
}

#[test]
fn test_tya_error() {
    // Arrange
    let argument = Some(3);
    let ram = [0; 8];
    let mut test_cpu = common::setup_test_cpu(ram);
    let mut test_ppu = None;

    // Act
    let result = instructions::tya(&mut test_cpu, argument, &mut test_ppu);

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err().to_string(),
        "Instruction Error: Unnecessary Argument Specified for TYA"
    );
}