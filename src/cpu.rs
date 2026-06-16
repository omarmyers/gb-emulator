use crate::{
    bus::MemoryBus,
    instruction::{ArithmeticTarget, Instruction, JumpTest, Register16BitTarget},
    register::Registers,
};

struct Cpu {
    pub(crate) registers: Registers,
    pub(crate) pc: u16, // Program counter
    pub(crate) sp: u16, // Stack pointer
    pub(crate) bus: MemoryBus,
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
                let value = self.read_arithmetic_target(target);
                let result = self.inc8(value);
                self.write_arithmetic_target(target, result);
                self.pc.wrapping_add(1)
            }
            Instruction::INC16(target) => {
                let value = self.read_register16_target(target);
                let result = self.inc16(value);
                self.write_register16_target(target, result);
                self.pc.wrapping_add(1)
            }
            Instruction::DEC8(target) => {
                let value = self.read_arithmetic_target(target);
                let result = self.dec8(value);
                self.write_arithmetic_target(target, result);
                self.pc.wrapping_add(1)
            }
            Instruction::DEC16(target) => {
                let value = self.read_register16_target(target);
                let result = self.dec16(value);
                self.write_register16_target(target, result);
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

    fn inc8(&mut self, value: u8) -> u8 {
        let result = value.wrapping_add(1);

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = (value & 0x0F) == 0x0F;
        // Carry flag unchanged

        result
    }

    fn dec8(&mut self, value: u8) -> u8 {
        let result = value.wrapping_sub(1);

        self.registers.f.zero = result == 0;
        self.registers.f.subtract = true;
        self.registers.f.half_carry = (value & 0x0F) == 0;
        // Carry flag unchanged

        result
    }

    fn inc16(&mut self, value: u16) -> u16 {
        value.wrapping_add(1)
    }

    fn dec16(&mut self, value: u16) -> u16 {
        value.wrapping_sub(1)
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

    fn write_arithmetic_target(&mut self, target: ArithmeticTarget, value: u8) {
        match target {
            ArithmeticTarget::A => self.registers.a = value,
            ArithmeticTarget::B => self.registers.b = value,
            ArithmeticTarget::C => self.registers.c = value,
            ArithmeticTarget::D => self.registers.d = value,
            ArithmeticTarget::E => self.registers.e = value,
            ArithmeticTarget::H => self.registers.h = value,
            ArithmeticTarget::L => self.registers.l = value,
            ArithmeticTarget::HLI => {
                self.bus.write_byte(self.registers.get_hl(), value);
            }
        }
    }

    fn read_register16_target(&self, target: Register16BitTarget) -> u16 {
        match target {
            Register16BitTarget::BC => self.registers.get_bc(),
            Register16BitTarget::DE => self.registers.get_de(),
            Register16BitTarget::HL => self.registers.get_hl(),
            Register16BitTarget::SP => self.sp,
        }
    }

    fn write_register16_target(&mut self, target: Register16BitTarget, value: u16) {
        match target {
            Register16BitTarget::BC => self.registers.set_bc(value),
            Register16BitTarget::DE => self.registers.set_de(value),
            Register16BitTarget::HL => self.registers.set_hl(value),
            Register16BitTarget::SP => self.sp = value,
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
