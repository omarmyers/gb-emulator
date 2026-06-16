pub enum Instruction {
    // Adds specifc register's contents to the A register's contents
    ADD(ArithmeticTarget),
    // (Add to HL) - Just like ADD except that the value of the carry flag is also added to the
    // number
    ADDHL(Register16BitTarget),
    // (add with carry) - Just like ADD except thtat the value of the carry flag is also added to
    // the number
    ADC(ArithmeticTarget),
    // (Subtract) - subtract the value stored in a specif register with tthe value in the A
    // register
    SUB(ArithmeticTarget),
    // (Subtract with carry) - just like SUB except that the value of the carry flag is also
    // subtracted from the number
    SBC(ArithmeticTarget),
    // (Logical and) - do a bitwise and on the value in a specific register and the value in the A
    // register
    AND(ArithmeticTarget),
    // (Logical or) - do a bitwise or on the value in a specific register and the value in the A
    // register
    OR(ArithmeticTarget),
    // (logical xor) - do a bitwise xor on the value in a specific register and the value in the A
    // register
    XOR(ArithmeticTarget),
    // (Compare) - just like SUB except the result of the subtraction is not stored back into A
    CP(ArithmeticTarget),
    // (Increment) - increment the value in a 8-bit register by 1
    INC8(ArithmeticTarget),
    // (Increment) - increment the value in a 16-bit register by 1 (does not modify flags)
    INC16(Register16BitTarget),
    // (Decrement) - decrement the value in a 8-bit register by 1
    DEC8(ArithmeticTarget),
    // (Decrement) - decrement the value in a 16-bit register by 1 (does not modify flags)
    DEC16(Register16BitTarget),
    // Jump to a particular address dependent on certain conditions
    JP(JumpCond),
    // Jump to a certain amount relative to the current program counter dependent on the same
    // conditions
    // JR(JumpTest),
    // Jump to the address stored in HL
    // JPI(JumpTest),
    LD(LoadType),
    // (Push) - add values to the stack
    PUSH(StackTarget),
    // (POP) - get values back from the stack
    POP(StackTarget),
    // (Call)
    CALL(JumpCond),
    // (Return)
    RET(JumpCond),
    // (No-operation) - effectively does nothing except advance the program counter by 1
    NOP,
    // (Halt) - gives the game the ability to stop the CPU from executing any more instructions
    HALT,
}

#[derive(Clone, Copy)]
pub enum ArithmeticTarget {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    HLI, // (HL indirect) - represents the memory at the address stored in HL
}

#[derive(Clone, Copy)]
pub enum Register16BitTarget {
    BC,
    DE,
    HL,
    SP,
}

pub enum JumpCond {
    NotZero,
    Zero,
    NotCarry,
    Carry,
    Always,
}

pub enum LoadType {
    Byte(LoadByteTarget, LoadByteSource),
}

pub enum LoadByteTarget {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    HLI,
}

pub enum LoadByteSource {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    D8,
    HLI,
}

pub enum StackTarget {
    BC,
    DE,
    HL,
    AF,
}

impl Instruction {
    pub fn from_byte(byte: u8, prefixed: bool) -> Option<Instruction> {
        if prefixed {
            Instruction::from_byte_prefixed(byte)
        } else {
            Instruction::from_byte_not_prefixed(byte)
        }
    }

    fn from_byte_not_prefixed(byte: u8) -> Option<Instruction> {
        match byte {
            0x03 => Some(Instruction::INC16(Register16BitTarget::BC)),
            0x04 => Some(Instruction::INC8(ArithmeticTarget::B)),
            0x05 => Some(Instruction::DEC8(ArithmeticTarget::B)),

            0x09 => Some(Instruction::ADDHL(Register16BitTarget::BC)),

            0x0B => Some(Instruction::DEC16(Register16BitTarget::BC)),
            0x0C => Some(Instruction::INC8(ArithmeticTarget::C)),
            0x0D => Some(Instruction::DEC8(ArithmeticTarget::C)),

            0x13 => Some(Instruction::INC16(Register16BitTarget::DE)),
            0x14 => Some(Instruction::INC8(ArithmeticTarget::D)),
            0x15 => Some(Instruction::DEC8(ArithmeticTarget::D)),

            0x19 => Some(Instruction::ADDHL(Register16BitTarget::DE)),

            0x1B => Some(Instruction::DEC16(Register16BitTarget::DE)),
            0x1C => Some(Instruction::INC8(ArithmeticTarget::E)),
            0x1D => Some(Instruction::DEC8(ArithmeticTarget::E)),

            0x23 => Some(Instruction::INC16(Register16BitTarget::HL)),
            0x24 => Some(Instruction::INC8(ArithmeticTarget::H)),
            0x25 => Some(Instruction::DEC8(ArithmeticTarget::H)),

            0x29 => Some(Instruction::ADDHL(Register16BitTarget::HL)),

            0x2B => Some(Instruction::DEC16(Register16BitTarget::HL)),
            0x2C => Some(Instruction::INC8(ArithmeticTarget::L)),
            0x2D => Some(Instruction::DEC8(ArithmeticTarget::L)),

            0x33 => Some(Instruction::INC16(Register16BitTarget::SP)),
            0x34 => Some(Instruction::INC8(ArithmeticTarget::HLI)),
            0x35 => Some(Instruction::DEC8(ArithmeticTarget::HLI)),

            0x39 => Some(Instruction::ADDHL(Register16BitTarget::SP)),

            0x3B => Some(Instruction::DEC16(Register16BitTarget::SP)),
            0x3C => Some(Instruction::INC8(ArithmeticTarget::A)),
            0x3D => Some(Instruction::DEC8(ArithmeticTarget::A)),

            0x80 => Some(Instruction::ADD(ArithmeticTarget::B)),
            0x81 => Some(Instruction::ADD(ArithmeticTarget::C)),
            0x82 => Some(Instruction::ADD(ArithmeticTarget::D)),
            0x83 => Some(Instruction::ADD(ArithmeticTarget::E)),
            0x84 => Some(Instruction::ADD(ArithmeticTarget::H)),
            0x85 => Some(Instruction::ADD(ArithmeticTarget::L)),
            0x86 => Some(Instruction::ADD(ArithmeticTarget::HLI)),
            0x87 => Some(Instruction::ADD(ArithmeticTarget::A)),

            0x88 => Some(Instruction::ADC(ArithmeticTarget::B)),
            0x89 => Some(Instruction::ADC(ArithmeticTarget::C)),
            0x8A => Some(Instruction::ADC(ArithmeticTarget::D)),
            0x8B => Some(Instruction::ADC(ArithmeticTarget::E)),
            0x8C => Some(Instruction::ADC(ArithmeticTarget::H)),
            0x8D => Some(Instruction::ADC(ArithmeticTarget::L)),
            0x8E => Some(Instruction::ADC(ArithmeticTarget::HLI)),
            0x8F => Some(Instruction::ADC(ArithmeticTarget::A)),

            0x90 => Some(Instruction::SUB(ArithmeticTarget::B)),
            0x91 => Some(Instruction::SUB(ArithmeticTarget::C)),
            0x92 => Some(Instruction::SUB(ArithmeticTarget::D)),
            0x93 => Some(Instruction::SUB(ArithmeticTarget::E)),
            0x94 => Some(Instruction::SUB(ArithmeticTarget::H)),
            0x95 => Some(Instruction::SUB(ArithmeticTarget::L)),
            0x96 => Some(Instruction::SUB(ArithmeticTarget::HLI)),
            0x97 => Some(Instruction::SUB(ArithmeticTarget::A)),

            0x98 => Some(Instruction::SBC(ArithmeticTarget::B)),
            0x99 => Some(Instruction::SBC(ArithmeticTarget::C)),
            0x9A => Some(Instruction::SBC(ArithmeticTarget::D)),
            0x9B => Some(Instruction::SBC(ArithmeticTarget::E)),
            0x9C => Some(Instruction::SBC(ArithmeticTarget::H)),
            0x9D => Some(Instruction::SBC(ArithmeticTarget::L)),
            0x9E => Some(Instruction::SBC(ArithmeticTarget::HLI)),
            0x9F => Some(Instruction::SBC(ArithmeticTarget::A)),

            0xA0 => Some(Instruction::AND(ArithmeticTarget::B)),
            0xA1 => Some(Instruction::AND(ArithmeticTarget::C)),
            0xA2 => Some(Instruction::AND(ArithmeticTarget::D)),
            0xA3 => Some(Instruction::AND(ArithmeticTarget::E)),
            0xA4 => Some(Instruction::AND(ArithmeticTarget::H)),
            0xA5 => Some(Instruction::AND(ArithmeticTarget::L)),
            0xA6 => Some(Instruction::AND(ArithmeticTarget::HLI)),
            0xA7 => Some(Instruction::AND(ArithmeticTarget::A)),

            0xA8 => Some(Instruction::XOR(ArithmeticTarget::B)),
            0xA9 => Some(Instruction::XOR(ArithmeticTarget::C)),
            0xAA => Some(Instruction::XOR(ArithmeticTarget::D)),
            0xAB => Some(Instruction::XOR(ArithmeticTarget::E)),
            0xAC => Some(Instruction::XOR(ArithmeticTarget::H)),
            0xAD => Some(Instruction::XOR(ArithmeticTarget::L)),
            0xAE => Some(Instruction::XOR(ArithmeticTarget::HLI)),
            0xAF => Some(Instruction::XOR(ArithmeticTarget::A)),

            0xB0 => Some(Instruction::OR(ArithmeticTarget::B)),
            0xB1 => Some(Instruction::OR(ArithmeticTarget::C)),
            0xB2 => Some(Instruction::OR(ArithmeticTarget::D)),
            0xB3 => Some(Instruction::OR(ArithmeticTarget::E)),
            0xB4 => Some(Instruction::OR(ArithmeticTarget::H)),
            0xB5 => Some(Instruction::OR(ArithmeticTarget::L)),
            0xB6 => Some(Instruction::OR(ArithmeticTarget::HLI)),
            0xB7 => Some(Instruction::OR(ArithmeticTarget::A)),

            0xB8 => Some(Instruction::CP(ArithmeticTarget::B)),
            0xB9 => Some(Instruction::CP(ArithmeticTarget::C)),
            0xBA => Some(Instruction::CP(ArithmeticTarget::D)),
            0xBB => Some(Instruction::CP(ArithmeticTarget::E)),
            0xBC => Some(Instruction::CP(ArithmeticTarget::H)),
            0xBD => Some(Instruction::CP(ArithmeticTarget::L)),
            0xBE => Some(Instruction::CP(ArithmeticTarget::HLI)),
            0xBF => Some(Instruction::CP(ArithmeticTarget::A)),
            _ => None,
        }
    }

    fn from_byte_prefixed(byte: u8) -> Option<Instruction> {
        match byte {
            _ => None,
        }
    }
}
