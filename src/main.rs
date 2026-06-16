#![allow(dead_code, clippy::upper_case_acronyms)]
// CPU composed of 8 different 8-bit registers
//
// Registers are responsible for holding on to little pieces of data that the CPU can manipulate
// when it executes various instructions.
struct Registers {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: FlagsRegister, // Special register for flags, lower four bits of the register are always 0s
    h: u8,
    l: u8,
}

impl Registers {
    fn get_af(&self) -> u16 {
        let f = u8::from(&self.f);
        (self.a as u16) << 8 | f as u16
    }

    fn get_bc(&self) -> u16 {
        (self.b as u16) << 8 | self.c as u16
    }

    fn get_de(&self) -> u16 {
        (self.d as u16) << 8 | self.e as u16
    }

    fn get_hl(&self) -> u16 {
        (self.h as u16) << 8 | self.l as u16
    }

    fn set_af(&mut self, value: u16) {
        self.a = ((value & 0xFF00) >> 8) as u8;
        self.f = FlagsRegister::from((value & 0x00F0) as u8);
    }

    fn set_bc(&mut self, value: u16) {
        self.b = ((value & 0xFF00) >> 8) as u8;
        self.c = (value & 0xFF) as u8;
    }

    fn set_de(&mut self, value: u16) {
        self.d = ((value & 0xFF00) >> 8) as u8;
        self.e = (value & 0xFF) as u8;
    }

    fn set_hl(&mut self, value: u16) {
        self.h = ((value & 0xFF00) >> 8) as u8;
        self.l = (value & 0xFF) as u8;
    }
}

// Special register for the upper four bits in the f register
// #[derive(Copy, Clone)]
struct FlagsRegister {
    // Set to true if the result of the operation is equal to 0
    zero: bool,
    // Set to true if the operation was a subtraction
    subtract: bool,
    // Set to true if there is an overflow from tthe lower nibble (a.k.a the lower four bits) to
    // the upper nibble (a.k.a the upper four bits)
    half_carry: bool,
    // Set to true if the operation resulted in an overflow
    carry: bool,
}

const ZERO_FLAG_BYTE_POSITION: u8 = 7;
const SUBTRACT_FLAG_BYTE_POSITION: u8 = 6;
const HALF_CARRY_FLAG_BYTE_POSITION: u8 = 5;
const CARRY_FLAG_BYTE_POSITION: u8 = 4;

impl std::convert::From<&FlagsRegister> for u8 {
    fn from(flag: &FlagsRegister) -> u8 {
        (if flag.zero { 1 } else { 0 }) << ZERO_FLAG_BYTE_POSITION
            | (if flag.subtract { 1 } else { 0 }) << SUBTRACT_FLAG_BYTE_POSITION
            | (if flag.half_carry { 1 } else { 0 }) << HALF_CARRY_FLAG_BYTE_POSITION
            | (if flag.carry { 1 } else { 0 }) << CARRY_FLAG_BYTE_POSITION
    }
}

impl std::convert::From<u8> for FlagsRegister {
    fn from(byte: u8) -> Self {
        let zero = ((byte >> ZERO_FLAG_BYTE_POSITION) & 0b1) != 0;
        let subtract = ((byte >> SUBTRACT_FLAG_BYTE_POSITION) & 0b1) != 0;
        let half_carry = ((byte >> HALF_CARRY_FLAG_BYTE_POSITION) & 0b1) != 0;
        let carry = ((byte >> CARRY_FLAG_BYTE_POSITION) & 0b1) != 0;

        FlagsRegister {
            zero,
            subtract,
            half_carry,
            carry,
        }
    }
}

enum Instruction {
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
    INC8(ByteTarget),
    INC16(WordTarget),
    DEC8(ByteTarget),
    DEC16(WordTarget),
    // Jump
    JP(JumpTest),
}

enum ArithmeticTarget {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    HLI, // (HL indirect) - represents the memory at the address stored in HL
}

enum ByteTarget {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    HLI,
}

enum WordTarget {
    BC,
    DE,
    HL,
    SP,
}

enum Register16BitTarget {
    AF,
    BC,
    DE,
    HL,
    SP,
}

enum JumpTest {
    NotZero,
    Zero,
    NotCarry,
    Carry,
    Always,
}

struct Cpu {
    registers: Registers,
    pc: u16, // Program counter
    sp: u16, // Stack pointer
    bus: MemoryBus,
}

impl Cpu {
    fn execute(&mut self, instruction: Instruction) -> u16 {
        match instruction {
            Instruction::ADD(target) => {
                let value = self.read_arithmetic_target(target);
                self.registers.a = self.add(value);
                self.pc.wrapping_add(1)
            }
            Instruction::ADDHL(target) => {
                let value = self.read_register16_target(target);
                let new_value = self.add16(value);
                self.registers.set_hl(new_value);
                self.pc.wrapping_add(1)
            }
            Instruction::ADC(target) => {
                let value = self.read_arithmetic_target(target);
                self.registers.a = self.adc(value);
                self.pc.wrapping_add(1)
            }
            Instruction::SUB(target) => {
                let value = self.read_arithmetic_target(target);
                self.registers.a = self.sub(value);
                self.pc.wrapping_add(1)
            }
            Instruction::SBC(target) => {
                let value = self.read_arithmetic_target(target);
                self.registers.a = self.sbc(value);
                self.pc.wrapping_add(1)
            }
            Instruction::AND(target) => {
                let value = self.read_arithmetic_target(target);
                self.registers.a &= value;
                self.pc.wrapping_add(1)
            }
            Instruction::OR(target) => {
                let value = self.read_arithmetic_target(target);
                self.registers.a |= value;
                self.pc.wrapping_add(1)
            }
            Instruction::XOR(target) => {
                let value = self.read_arithmetic_target(target);
                self.registers.a ^= value;
                self.pc.wrapping_add(1)
            }
            Instruction::CP(target) => {
                let value = self.read_arithmetic_target(target);
                self.sub(value);
                self.pc.wrapping_add(1)
            }
            Instruction::INC8(target) => {
                // self.read_inc_dec_target(target).wrapping_add(1);
                self.pc.wrapping_add(1)
            }
            Instruction::INC16(target) => {
                // self.read_inc_dec_target(target).wrapping_add(1);
                self.pc.wrapping_add(1)
            }
            Instruction::DEC8(target) => {
                // self.read_inc_dec_target(target).wrapping_sub(1);
                self.pc.wrapping_add(1)
            }
            Instruction::DEC16(target) => {
                // self.read_inc_dec_target(target).wrapping_sub(1);
                self.pc.wrapping_add(1)
            }
            Instruction::JP(test) => {
                let jump_conditions = match test {
                    JumpTest::NotZero => !self.registers.f.zero,
                    JumpTest::NotCarry => !self.registers.f.carry,
                    JumpTest::Zero => self.registers.f.zero,
                    JumpTest::Carry => self.registers.f.carry,
                    JumpTest::Always => true,
                };
                self.jump(jump_conditions)
            }
        }
    }

    fn jump(&self, should_jump: bool) -> u16 {
        if should_jump {
            // Gameboy is little endian so read pc + 2 as most significant bit and pc + 1 as least
            // significant bit
            let least_significant_byte = self.bus.read_byte(self.pc + 1) as u16;
            let most_significant_byte = self.bus.read_byte(self.pc + 2) as u16;
            (most_significant_byte << 8) | least_significant_byte
        } else {
            // If we don't jump we need to still move the program counter forward by 3 since the
            // jump instruction is 3 bytes wide (1 byte for tag and 2 bytes for jump address)
            self.pc.wrapping_add(3)
        }
    }

    fn add(&mut self, value: u8) -> u8 {
        self.add_with_carry(value, false)
    }

    fn adc(&mut self, value: u8) -> u8 {
        self.add_with_carry(value, true)
    }

    fn add16(&mut self, value: u16) -> u16 {
        let hl = self.registers.get_hl();
        let new_value = hl.wrapping_add(value);

        self.registers.f.subtract = false;
        self.registers.f.half_carry = (hl & 0x0FFF) + (value & 0x0FFF) > 0x0FFF;
        self.registers.f.carry = (hl as u32) + (value as u32) > 0xFFFF;
        new_value
    }

    fn add_with_carry(&mut self, value: u8, use_carry: bool) -> u8 {
        let carry = if use_carry && self.registers.f.carry {
            1
        } else {
            0
        };

        let a = self.registers.a;
        let new_value = a.wrapping_add(value).wrapping_add(carry);

        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        // Checks to see if the lower nibble overflowed
        self.registers.f.half_carry = (a & 0xF) + (value & 0xF) + carry > 0xF;
        // Checks tto see if the full byte overflowed
        self.registers.f.carry = (a as u16) + (value as u16) + (carry as u16) > 0xFF;
        new_value
    }

    fn sub(&mut self, value: u8) -> u8 {
        self.subtract_with_carry(value, false)
    }

    fn sbc(&mut self, value: u8) -> u8 {
        self.subtract_with_carry(value, true)
    }

    fn subtract_with_carry(&mut self, value: u8, use_carry: bool) -> u8 {
        let carry = if use_carry && self.registers.f.carry {
            1
        } else {
            0
        };

        let a = self.registers.a;
        let new_value = a.wrapping_sub(value).wrapping_sub(carry);

        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = true;
        // Checks to see if lower nibble needed to underflow/borrow
        self.registers.f.half_carry = (a & 0xF) < (value & 0xF) + carry;
        // Checks to see if full byte needed to underflow/borrow
        self.registers.f.carry = (a as u16) < (value as u16) + (carry as u16);
        new_value
    }

    fn read_arithmetic_target(&self, target: ArithmeticTarget) -> u8 {
        match target {
            ArithmeticTarget::A => self.registers.a,
            ArithmeticTarget::B => self.registers.b,
            ArithmeticTarget::C => self.registers.c,
            ArithmeticTarget::D => self.registers.d,
            ArithmeticTarget::E => self.registers.e,
            ArithmeticTarget::H => self.registers.h,
            ArithmeticTarget::L => self.registers.l,
            ArithmeticTarget::HLI => {
                self.bus.read_byte(self.registers.get_hl()) // Retrives the memory at the hl register
            }
        }
    }

    fn read_register16_target(&self, target: Register16BitTarget) -> u16 {
        match target {
            Register16BitTarget::AF => self.registers.get_af(),
            Register16BitTarget::BC => self.registers.get_bc(),
            Register16BitTarget::DE => self.registers.get_de(),
            Register16BitTarget::HL => self.registers.get_hl(),
            Register16BitTarget::SP => self.sp,
        }
    }
}

struct MemoryBus {
    memory: [u8; 0xFFFF],
}

impl MemoryBus {
    fn read_byte(&self, address: u16) -> u8 {
        self.memory[address as usize]
    }
}

impl Instruction {
    fn from_byte(byte: u8, prefixed: bool) -> Option<Instruction> {
        if prefixed {
            Instruction::from_byte_prefixed(byte)
        } else {
            Instruction::from_byte_not_prefixed(byte)
        }
    }

    fn from_byte_not_prefixed(byte: u8) -> Option<Instruction> {
        match byte {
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
            _ => None,
        }
    }

    fn from_byte_prefixed(byte: u8) -> Option<Instruction> {
        match byte {
            _ => None,
        }
    }
}

impl Cpu {
    fn step(&mut self) {
        let mut instruction_byte = self.bus.read_byte(self.pc);
        let prefixed = instruction_byte == 0xCB;
        if prefixed {
            instruction_byte = self.bus.read_byte(self.pc + 1);
        }

        let next_pc = if let Some(instruction) = Instruction::from_byte(instruction_byte, prefixed)
        {
            self.execute(instruction)
        } else {
            let description = format!(
                "0x{}{:x}",
                if prefixed { "cb" } else { "" },
                instruction_byte
            );
            panic!("Unknown instruction found for: {}", description);
        };

        self.pc = next_pc;
    }
}

fn main() {
    println!("Hello, world!");
}
