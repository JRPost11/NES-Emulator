use std::fmt;
use crate::error::RegisterError;

pub enum StatusFlags {
    Carry,
    Zero,
    Interrupt,
    Decimal,
    Break,
    Overflow,
    Negative,
}

impl fmt::Display for StatusFlags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StatusFlags::Carry => write!(f, "Carry"),
            StatusFlags::Zero => write!(f, "Zero"),
            StatusFlags::Interrupt => write!(f, "Interrupt"),
            StatusFlags::Decimal => write!(f, "Decimal"),
            StatusFlags::Break => write!(f, "Break"),
            StatusFlags::Overflow => write!(f, "Overflow"),
            StatusFlags::Negative => write!(f, "Negative"),
        }
    }
}

pub struct Register {
    pc: u16, // program counter
    ac: u8,  // accumulator
    x: u8,   // X register
    y: u8,   // Y register
    sr: u8,  // status register
    sp: u8,  // stack pointer
}

impl Default for Register {
    fn default() -> Self {
        Self::new()
    }
}

impl Register {
    pub fn new() -> Register {
        Register {
            pc: 0,
            ac: 0,
            x: 0,
            y: 0,
            sr: 0x24,
            sp: 0xFD,
        }
    }

    /* ------------------------
    -- PC Register Functions --
    ------------------------ */
    pub fn reset_pc(&mut self) {
        self.pc = 0;
    }
    pub fn set_pc(&mut self, value: u16) {
        self.pc = value;
    }
    pub fn fetch_pc(&self) -> u16 {
        self.pc
    }

    pub fn increment_pc(&mut self, val: u16) -> Result<(), RegisterError> {
        self.pc = match self.pc.checked_add(val) {
            Some(result) => result,
            None => {
                return Err(RegisterError::Overflow {
                    reg: "PC".to_string(),
                })
            }
        };

        Ok(())
    }

    pub fn increment_and_fetch_pc(&mut self, val: u16) -> Result<u16, RegisterError> {
        self.increment_pc(val)?;
        Ok(self.fetch_pc())
    }

    /* ---------------------------------
    -- Accumulator Register Functions --
    --------------------------------- */
    pub fn reset_ac(&mut self) {
        self.ac = 0;
    }
    pub fn set_ac(&mut self, value: u8) {
        self.ac = value;
    }
    pub fn fetch_ac(&self) -> u8 {
        self.ac
    }

    /* -----------------------
    -- X Register Functions --
    ----------------------- */
    pub fn reset_x(&mut self) {
        self.x = 0;
    }
    pub fn set_x(&mut self, value: u8) {
        self.x = value;
    }
    pub fn fetch_x(&self) -> u8 {
        self.x
    }

    pub fn increment_x(&mut self, val: u8) -> Result<(), RegisterError> {
        self.x = self.x.wrapping_add(val);

        Ok(())
    }

    /* -----------------------
    -- Y Register Functions --
    ----------------------- */
    pub fn reset_y(&mut self) {
        self.y = 0;
    }
    pub fn set_y(&mut self, value: u8) {
        self.y = value;
    }
    pub fn fetch_y(&self) -> u8 {
        self.y
    }

    pub fn increment_y(&mut self, val: u8) -> Result<(), RegisterError> {
        self.y = self.y.wrapping_add(val);

        Ok(())
    }

    /* ----------------------------
    -- Status Register Functions --
    ---------------------------- */
    pub fn reset_sr(&mut self) {
        self.sr = 0;
    }
    pub fn set_sr(&mut self, value: u8) {
        self.sr = value;
    }
    pub fn fetch_sr(&self) -> u8 {
        self.sr
    }

    pub fn reset_status_flag(&mut self, flag: StatusFlags) {
        match flag {
            StatusFlags::Carry => {
                self.sr &= !(0x01 << 0);
            }
            StatusFlags::Zero => {
                self.sr &= !(0x01 << 1);
            }
            StatusFlags::Interrupt => {
                self.sr &= !(0x01 << 2);
            }
            StatusFlags::Decimal => {
                self.sr &= !(0x01 << 3);
            }
            StatusFlags::Break => {
                self.sr &= !(0x01 << 4);
            }
            StatusFlags::Overflow => {
                self.sr &= !(0x01 << 6);
            }
            StatusFlags::Negative => {
                self.sr &= !(0x01 << 7);
            }
        }
    }

    pub fn set_status_flag(&mut self, flag: StatusFlags) {
        match flag {
            StatusFlags::Carry => {
                self.sr |= 0x01 << 0;
            }
            StatusFlags::Zero => {
                self.sr |= 0x01 << 1;
            }
            StatusFlags::Interrupt => {
                self.sr |= 0x01 << 2;
            }
            StatusFlags::Decimal => {
                self.sr |= 0x01 << 3;
            }
            StatusFlags::Break => {
                self.sr |= 0x01 << 4;
            }
            StatusFlags::Overflow => {
                self.sr |= 0x01 << 6;
            }
            StatusFlags::Negative => {
                self.sr |= 0x01 << 7;
            }
        }
    }

    pub fn get_status_flag(&self, flag: StatusFlags) -> u8 {
        match flag {
            StatusFlags::Carry => self.sr & 0x01 << 0,
            StatusFlags::Zero => (self.sr & 0x01 << 1) >> 1,
            StatusFlags::Interrupt => (self.sr & 0x01 << 2) >> 2,
            StatusFlags::Decimal => (self.sr & 0x01 << 3) >> 3,
            StatusFlags::Break => (self.sr & 0x01 << 4) >> 4,
            StatusFlags::Overflow => (self.sr & 0x01 << 6) >> 6,
            StatusFlags::Negative => (self.sr & 0x01 << 7) >> 7,
        }
    }

    pub fn set_c_status_flag(&mut self, carry: bool) {
        match carry {
            true => self.set_status_flag(StatusFlags::Carry),
            false => self.reset_status_flag(StatusFlags::Carry),
        }
    }

    pub fn set_v_status_flag(&mut self, overflow: bool) {
        match overflow {
            true => self.set_status_flag(StatusFlags::Overflow),
            false => self.reset_status_flag(StatusFlags::Overflow),
        }
    }

    pub fn set_z_status_flag(&mut self, zero: bool) {
        match zero {
            true => self.set_status_flag(StatusFlags::Zero),
            false => self.reset_status_flag(StatusFlags::Zero),
        }
    }

    pub fn set_n_status_flag(&mut self, negative: bool) {
        match negative {
            true => self.set_status_flag(StatusFlags::Negative),
            false => self.reset_status_flag(StatusFlags::Negative),
        }
    }

    pub fn set_zn_status_flags(&mut self, value: u8) {
        match value {
            0 => self.set_status_flag(StatusFlags::Zero),
            _ => self.reset_status_flag(StatusFlags::Zero),
        }
        match value & 0x80 {
            0x80 => self.set_status_flag(StatusFlags::Negative),
            _ => self.reset_status_flag(StatusFlags::Negative),
        }
    }

    /* -----------------------------------
    -- Stack Pointer Register Functions --
    ----------------------------------- */
    pub fn reset_sp(&mut self) {
        self.sp = 0xFF;
    }
    pub fn set_sp(&mut self, value: u8) -> u8 {
        self.sp = value;
        self.sp
    }
    pub fn fetch_sp(&self) -> u8 {
        self.sp
    }
}

#[cfg(test)]
mod test_register {
    use super::*;
    use yare::parameterized;

    /* -----------------------------
    -- Test PC Register Functions --
    ----------------------------- */
    #[test]
    fn test_reset_pc() {
        // Arrange
        let mut register = Register::new();
        register.pc = 10;

        // Act
        register.reset_pc();

        // Assert
        assert_eq!(register.pc, 0);
    }

    #[test]
    fn test_set_pc() {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_pc(5);

        // Assert
        assert_eq!(register.pc, 5);
    }

    #[test]
    fn test_fetch_pc() {
        // Arrange
        let mut register = Register::new();
        register.pc = 10;

        // Act
        let val = register.fetch_pc();

        // Assert
        assert_eq!(val, 10);
    }

    /* -----------------------------
    -- Test AC Register Functions --
    ----------------------------- */
    #[test]
    fn test_reset_ac() {
        // Arrange
        let mut register = Register::new();
        register.ac = 10;

        // Act
        register.reset_ac();

        // Assert
        assert_eq!(register.ac, 0);
    }

    #[test]
    fn test_set_ac() {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_ac(5);

        // Assert
        assert_eq!(register.ac, 5);
    }

    #[test]
    fn test_fetch_ac() {
        // Arrange
        let mut register = Register::new();
        register.ac = 10;

        // Act
        let val = register.fetch_ac();

        // Assert
        assert_eq!(val, 10);
    }

    /* -----------------------------
    -- Test X Register Functions --
    ----------------------------- */
    #[test]
    fn test_reset_x() {
        // Arrange
        let mut register = Register::new();
        register.x = 10;

        // Act
        register.reset_x();

        // Assert
        assert_eq!(register.x, 0);
    }

    #[test]
    fn test_set_x() {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_x(5);

        // Assert
        assert_eq!(register.x, 5);
    }

    #[test]
    fn test_fetch_x() {
        // Arrange
        let mut register = Register::new();
        register.x = 10;

        // Act
        let val = register.fetch_x();

        // Assert
        assert_eq!(val, 10);
    }

    /* -----------------------------
    -- Test Y Register Functions --
    ----------------------------- */
    #[test]
    fn test_reset_y() {
        // Arrange
        let mut register = Register::new();
        register.y = 10;

        // Act
        register.reset_y();

        // Assert
        assert_eq!(register.y, 0);
    }

    #[test]
    fn test_set_y() {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_y(5);

        // Assert
        assert_eq!(register.y, 5);
    }

    #[test]
    fn test_fetch_y() {
        // Arrange
        let mut register = Register::new();
        register.y = 10;

        // Act
        let val = register.fetch_y();

        // Assert
        assert_eq!(val, 10);
    }

    /* -----------------------------
    -- Test SR Register Functions --
    ----------------------------- */
    #[test]
    fn test_reset_sr() {
        // Arrange
        let mut register = Register::new();
        register.sr = 10;

        // Act
        register.reset_sr();

        // Assert
        assert_eq!(register.sr, 0);
    }

    #[test]
    fn test_set_sr() {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_sr(5);

        // Assert
        assert_eq!(register.sr, 5);
    }

    #[test]
    fn test_fetch_sr() {
        // Arrange
        let mut register = Register::new();
        register.sr = 10;

        // Act
        let val = register.fetch_sr();

        // Assert
        assert_eq!(val, 10);
    }

    #[parameterized(
        carry_flag      =   {StatusFlags::Carry,        0b11111110},
        zero_flag       =   {StatusFlags::Zero,         0b11111101},
        interrupt_flag  =   {StatusFlags::Interrupt,    0b11111011},
        decimal_flag    =   {StatusFlags::Decimal,      0b11110111},
        break_flag      =   {StatusFlags::Break,        0b11101111},
        overflow_flag   =   {StatusFlags::Overflow,     0b10111111},
        negative_flag   =   {StatusFlags::Negative,     0b01111111},
    )]
    fn test_reset_sr_flag(flag: StatusFlags, expected: u8) {
        // Arrange
        let mut register = Register::new();
        register.sr = 0xFF;

        // Act
        register.reset_status_flag(flag);

        // Assert
        assert_eq!(register.sr, expected);
    }

    #[parameterized(
        carry_flag      =   {StatusFlags::Carry,        0b00000001},
        zero_flag       =   {StatusFlags::Zero,         0b00000010},
        interrupt_flag  =   {StatusFlags::Interrupt,    0b00000100},
        decimal_flag    =   {StatusFlags::Decimal,      0b00001000},
        break_flag      =   {StatusFlags::Break,        0b00010000},
        overflow_flag   =   {StatusFlags::Overflow,     0b01000000},
        negative_flag   =   {StatusFlags::Negative,     0b10000000},
    )]
    fn test_set_sr_flag(flag: StatusFlags, expected: u8) {
        // Arrange
        let mut register = Register::new();
        register.sr = 0x00;

        // Act
        register.set_status_flag(flag);

        // Assert
        assert_eq!(register.sr, expected);
    }

    #[parameterized(
        carry_flag_true         =   {StatusFlags::Carry,        0x01, 0x01},
        carry_flag_false        =   {StatusFlags::Carry,        0xFE, 0x00},
        zero_flag_true          =   {StatusFlags::Zero,         0x02, 0x01},
        zero_flag_false         =   {StatusFlags::Zero,         0xFD, 0x00},
        interrupt_flag_true     =   {StatusFlags::Interrupt,    0x04, 0x01},
        interrupt_flag_false    =   {StatusFlags::Interrupt,    0xFB, 0x00},
        decimal_flag_true       =   {StatusFlags::Decimal,      0x08, 0x01},
        decimal_flag_false      =   {StatusFlags::Decimal,      0xF7, 0x00},
        break_flag_true         =   {StatusFlags::Break,        0x10, 0x01},
        break_flag_false        =   {StatusFlags::Break,        0xEF, 0x00},
        overflow_flag_true      =   {StatusFlags::Overflow,     0x40, 0x01},
        overflow_flag_false     =   {StatusFlags::Overflow,     0xBF, 0x00},
        negative_flag_true      =   {StatusFlags::Negative,     0x80, 0x01},
        negative_flag_false     =   {StatusFlags::Negative,     0x7F, 0x00},
    )]
    fn test_check_sr_flag(flag: StatusFlags, val: u8, expected: u8) {
        // Arrange
        let mut register = Register::new();
        register.sr = val;

        // Act
        let result = register.get_status_flag(flag);

        // Assert
        assert_eq!(result, expected);
    }

    #[parameterized(
        set     = {true,  1},
        reset   = {false, 0},
    )]
    fn test_set_c_status_flag(status: bool, expected: u8) {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_c_status_flag(status);

        // Assert
        assert_eq!(register.get_status_flag(StatusFlags::Carry), expected);
    }

    #[parameterized(
        set     = {true,  1},
        reset   = {false, 0},
    )]
    fn test_set_v_status_flag(status: bool, expected: u8) {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_v_status_flag(status);

        // Assert
        assert_eq!(register.get_status_flag(StatusFlags::Overflow), expected);
    }

    #[parameterized(
        set     = {true,  1},
        reset   = {false, 0},
    )]
    fn test_set_z_status_flag(status: bool, expected: u8) {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_z_status_flag(status);

        // Assert
        assert_eq!(register.get_status_flag(StatusFlags::Zero), expected);
    }

    #[parameterized(
        set     = {true,  1},
        reset   = {false, 0},
    )]
    fn test_set_n_status_flag(status: bool, expected: u8) {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_n_status_flag(status);

        // Assert
        assert_eq!(register.get_status_flag(StatusFlags::Negative), expected);
    }

    #[parameterized(
        zero        = {0x00, 0b0000_0010},
        negative    = {0x8B, 0b1000_0000},
        positive    = {0x63, 0b0000_0000},
    )]
    fn test_set_zn_status_flags(value: u8, expected: u8) {
        // Arrange
        let mut register = Register::new();
        register.set_sr(0);

        // Act
        register.set_zn_status_flags(value);

        // Assert
        assert_eq!(register.fetch_sr(), expected);
    }

    /* -----------------------------
    -- Test SP Register Functions --
    ----------------------------- */
    #[test]
    fn test_reset_sp() {
        // Arrange
        let mut register = Register::new();
        register.sp = 10;

        // Act
        register.reset_sp();

        // Assert
        assert_eq!(register.sp, 0xFF);
    }

    #[test]
    fn test_set_sp() {
        // Arrange
        let mut register = Register::new();

        // Act
        register.set_sp(5);

        // Assert
        assert_eq!(register.sp, 5);
    }

    #[test]
    fn test_fetch_sp() {
        // Arrange
        let mut register = Register::new();
        register.sp = 10;

        // Act
        let val = register.fetch_sp();

        // Assert
        assert_eq!(val, 10);
    }
}
