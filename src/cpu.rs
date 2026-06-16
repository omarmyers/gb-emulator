use crate::{
    bus::MemoryBus,
    instruction::{
        ArithmeticTarget, Instruction, JumpCond, LoadByteSource, LoadByteTarget, LoadType,
        Register16BitTarget, StackTarget,
    },
    register::Registers,
};

struct CPU {
    pub(crate) registers: Registers,
    pub(crate) pc: u16, // Program counter
    pub(crate) sp: u16, // Stack pointer
    pub(crate) bus: MemoryBus,
    pub(crate) is_halted: bool, // Halt flag
}

impl CPU {
    fn execute(&mut self, instruction: Instruction) -> u16 {
        if self.is_halted {
            return self.pc;
        }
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
                self.and(value);
                self.pc.wrapping_add(1)
            }
            Instruction::OR(target) => {
                let value = self.read_arithmetic_target(target);
                self.or(value);
                self.pc.wrapping_add(1)
            }
            Instruction::XOR(target) => {
                let value = self.read_arithmetic_target(target);
                self.xor(value);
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
            Instruction::JP(cond) => {
                let jump_conditions = self.get_jump_conditions(cond);
                self.jump(jump_conditions)
            }
            Instruction::JR(cond) => {
                let jump_conditions = self.get_jump_conditions(cond);
                self.jump_relative(jump_conditions)
            }
            Instruction::JPHL => self.registers.get_hl(),
            Instruction::LD(load_type) => match load_type {
                LoadType::Byte(target, source) => {
                    let source_value = match source {
                        LoadByteSource::A => self.registers.a,
                        LoadByteSource::B => self.registers.b,
                        LoadByteSource::C => self.registers.c,
                        LoadByteSource::D => self.registers.d,
                        LoadByteSource::E => self.registers.e,
                        LoadByteSource::H => self.registers.h,
                        LoadByteSource::L => self.registers.l,
                        LoadByteSource::D8 => self.read_next_byte(),
                        LoadByteSource::HLI => self.bus.read_byte(self.registers.get_hl()),
                    };
                    match target {
                        LoadByteTarget::A => self.registers.a = source_value,
                        LoadByteTarget::B => self.registers.b = source_value,
                        LoadByteTarget::C => self.registers.c = source_value,
                        LoadByteTarget::D => self.registers.d = source_value,
                        LoadByteTarget::E => self.registers.e = source_value,
                        LoadByteTarget::H => self.registers.h = source_value,
                        LoadByteTarget::L => self.registers.l = source_value,
                        LoadByteTarget::HLI => {
                            self.bus.write_byte(self.registers.get_hl(), source_value)
                        }
                    }
                    match source {
                        LoadByteSource::D8 => self.pc.wrapping_add(2),
                        _ => self.pc.wrapping_add(1),
                    }
                }
            },
            Instruction::POP(target) => {
                let value = self.pop();
                self.write_stack_target(target, value);
                self.pc.wrapping_add(1)
            }
            Instruction::PUSH(target) => {
                let value = self.read_stack_target(target);
                self.push(value);
                self.pc.wrapping_add(1)
            }
            Instruction::CALL(cond) => {
                let jump_conditions = self.get_jump_conditions(cond);
                self.call(jump_conditions)
            }
            Instruction::RET(cond) => {
                let jump_conditions = self.get_jump_conditions(cond);
                self.return_(jump_conditions)
            }
            Instruction::NOP => self.pc.wrapping_add(1),
            Instruction::HALT => {
                self.is_halted = true;
                self.pc.wrapping_add(1)
            }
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

    fn read_stack_target(&self, target: StackTarget) -> u16 {
        match target {
            StackTarget::BC => self.registers.get_bc(),
            StackTarget::DE => self.registers.get_de(),
            StackTarget::HL => self.registers.get_hl(),
            StackTarget::AF => self.registers.get_af(),
        }
    }

    fn write_stack_target(&mut self, target: StackTarget, value: u16) {
        match target {
            StackTarget::BC => self.registers.set_bc(value),
            StackTarget::DE => self.registers.set_de(value),
            StackTarget::HL => self.registers.set_hl(value),
            StackTarget::AF => self.registers.set_af(value),
        }
    }

    fn get_jump_conditions(&mut self, cond: JumpCond) -> bool {
        match cond {
            JumpCond::NotZero => !self.registers.f.zero,
            JumpCond::NotCarry => !self.registers.f.carry,
            JumpCond::Zero => self.registers.f.zero,
            JumpCond::Carry => self.registers.f.carry,
            JumpCond::Always => true,
        }
    }
}

impl CPU {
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

    fn and(&mut self, value: u8) {
        self.registers.a &= value;
        self.registers.f.zero = self.registers.a == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = true;
        self.registers.f.carry = false;
    }

    fn or(&mut self, value: u8) {
        self.registers.a |= value;
        self.registers.f.zero = self.registers.a == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;
    }

    fn xor(&mut self, value: u8) {
        self.registers.a ^= value;
        self.registers.f.zero = self.registers.a == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = false;
        self.registers.f.carry = false;
    }

    fn push(&mut self, value: u16) {
        // Decrease the stack pointer by 1
        self.sp = self.sp.wrapping_sub(1);

        // Write the most significant byte of the 16 bit value into memory at the location the
        // stack pointer is now pointing to
        self.bus.write_byte(self.sp, ((value & 0xFF00) >> 8) as u8);

        // Decrease the stack pointer by 1
        self.sp = self.sp.wrapping_sub(1);

        // Write the least significant byte into memory at the stack pointer location
        self.bus.write_byte(self.sp, (value & 0x00FF) as u8);
    }

    fn pop(&mut self) -> u16 {
        // Read the least significant byte of the 16 bit value from memory at the location the
        // stack pointer is pointing to
        let lsb = self.bus.read_byte(self.sp) as u16;

        // Increment the stack pointer
        self.sp = self.sp.wrapping_add(1);

        // Read the most significant byte of the 16 bit value at the location the stack pointer is
        // now pointing to
        let msb = self.bus.read_byte(self.sp) as u16;

        // Increment the stack pointer
        self.sp = self.sp.wrapping_add(1);

        // Return the value with the most and least significant byte together
        (msb << 8) | lsb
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

    fn jump_relative(&self, should_jump: bool) -> u16 {
        if should_jump {
            let offset = self.read_next_byte() as i8;
            self.pc.wrapping_add(2).wrapping_add_signed(offset as i16)
        } else {
            self.pc.wrapping_add(2)
        }
    }

    fn call(&mut self, should_jump: bool) -> u16 {
        let next_pc = self.pc.wrapping_add(3);
        if should_jump {
            self.push(next_pc);
            self.read_next_word()
        } else {
            next_pc
        }
    }

    fn return_(&mut self, should_jump: bool) -> u16 {
        if should_jump {
            self.pop()
        } else {
            self.pc.wrapping_add(1)
        }
    }

    fn read_next_byte(&self) -> u8 {
        self.bus.read_byte(self.pc.wrapping_add(1))
    }

    fn read_next_word(&self) -> u16 {
        let lsb = self.bus.read_byte(self.pc.wrapping_add(1)) as u16;
        let msb = self.bus.read_byte(self.pc.wrapping_add(2)) as u16;

        (msb << 8) | lsb
    }
}
