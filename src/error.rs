use thiserror::Error;

#[derive(Debug, Error)]
pub enum CpuError {
    #[error("Instruction Error: {0}")]
    InstructionError(#[from] InstructionError),

    #[error("Register Error: {0}")]
    RegisterError(#[from] RegisterError),

    #[error("Unknown opcode {:#04x} at PC: {:#06x}", opcode, pc)]
    UnknownOpcode { pc: u16, opcode: u8 },

    #[error("Memory error: {0}")]
    MemoryError(#[from] MemoryError),
}

#[derive(Debug, Error)]
pub enum InstructionError {
    #[error("Error while executing opcode: {:#04x}", opcode)]
    GeneralError { opcode: u8 },

    #[error("No Argument Specified for {instr}")]
    NoArgument { instr: String },

    #[error("Unnecessary Argument Specified for {instr}")]
    UnnecessaryArgument { instr: String },
}

#[derive(Debug, Error)]
pub enum RegisterError {
    #[error("Overflow in Register {reg}")]
    Overflow { reg: String },

    #[error("Encountered Unknown Register {reg}")]
    Unknown { reg: String },
}

#[derive(Debug, Error)]
pub enum MyTickError {
    #[error("CPU Error: {0}")]
    CpuError(#[from] CpuError),

    #[error("Memory error: {0}")]
    MemoryError(#[from] MemoryError),
}

#[derive(Debug, Error)]
pub enum MyGetCpuError {
    #[error("CPU Error: {0}")]
    CpuError(#[from] CpuError),
}

#[derive(Error, Debug)]
pub enum MemoryError {
    #[error("Invalid memory read access: {0:#06x}")]
    InvalidReadAccess(usize),
    #[error("Invalid memory write access: {0:#06x}")]
    InvalidWriteAccess(usize),
    #[error("Rom size is different than expected")]
    RomSizeMismatch,
    #[error("Invalid Mapper")]
    InvalidMapper,
    #[error("Invalid Mapper Write: {0:#x}")]
    InvalidMapperWrite(usize),
    #[error("No PPU available to read from or write to for address {0:#06x}")]
    NoPPUAvailable(u16),
}
