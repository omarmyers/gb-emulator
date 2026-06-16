# Game Boy Emulator Notes

This project is a learning emulator for the original Game Boy CPU. The goal is not just to copy opcodes, but to understand what each instruction does, what data size it operates on, and how it affects the CPU flags.

## Instruction Implementation Checklist

When adding a new instruction, answer these questions first:

1. What does the instruction operate on?
2. Is it 8-bit or 16-bit?
3. Where does the result get written?
4. Which flags are changed?
5. Does the instruction read or write memory?
6. Does it change the program counter directly?
7. How many bytes is the instruction?
8. How many CPU cycles does it take?

Keeping these separate makes instructions easier to implement correctly.

## Common Instruction Categories

### 8-Bit Arithmetic

These usually operate on register `A` and an 8-bit value.

Examples:

```text
ADD A, B
ADD A, C
ADC A, D
SUB B
SBC A, C
AND E
OR H
XOR L
CP A, B
```

For these instructions, the result usually goes back into `A`, except `CP`, which only updates flags.

Useful target enum:

```rust
enum ArithmeticTarget {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}
```

Later, you will also need targets like `(HL)` and immediate `u8` values.

### 16-Bit Arithmetic

These operate on 16-bit register pairs.

Examples:

```text
ADD HL, BC
ADD HL, DE
ADD HL, HL
ADD HL, SP
INC BC
DEC DE
```

`ADD HL, rr` is different from `ADD A, r8`. It adds a 16-bit value into `HL`:

```text
HL = HL + rr
```

Useful target enum:

```rust
enum Register16Target {
    BC,
    DE,
    HL,
    SP,
}
```

## ADD vs ADC vs ADD HL

These names are easy to confuse.

### ADD A, r8

Adds an 8-bit value to register `A`.

```text
A = A + value
```

Flags:

```text
Z: set if result is 0
N: reset
H: set if carry from bit 3 to bit 4
C: set if carry from bit 7
```

### ADC A, r8

Adds an 8-bit value and the old carry flag to register `A`.

```text
A = A + value + old_carry
```

Important: use the carry flag value from before the addition.

Flags:

```text
Z: set if result is 0
N: reset
H: set if carry from bit 3 to bit 4, including old carry
C: set if carry from bit 7, including old carry
```

Example helper shape:

```rust
fn add(&mut self, value: u8) -> u8 {
    self.add_with_carry(value, false)
}

fn adc(&mut self, value: u8) -> u8 {
    self.add_with_carry(value, true)
}

fn add_with_carry(&mut self, value: u8, use_carry: bool) -> u8 {
    let carry = if use_carry && self.registers.f.carry { 1 } else { 0 };
    let a = self.registers.a;
    let result = a.wrapping_add(value).wrapping_add(carry);

    self.registers.f.zero = result == 0;
    self.registers.f.subtract = false;
    self.registers.f.half_carry = (a & 0xF) + (value & 0xF) + carry > 0xF;
    self.registers.f.carry = (a as u16) + (value as u16) + (carry as u16) > 0xFF;

    result
}
```

### ADD HL, rr

Adds a 16-bit register pair to `HL`.

```text
HL = HL + value
```

It does not add the carry flag as an input.

Flags:

```text
Z: unchanged
N: reset
H: set if carry from bit 11 to bit 12
C: set if carry from bit 15
```

Example helper shape:

```rust
fn add_hl(&mut self, value: u16) {
    let hl = self.registers.get_hl();
    let result = hl.wrapping_add(value);

    self.registers.f.subtract = false;
    self.registers.f.half_carry = (hl & 0x0FFF) + (value & 0x0FFF) > 0x0FFF;
    self.registers.f.carry = (hl as u32) + (value as u32) > 0xFFFF;

    self.registers.set_hl(result);
}
```

Notice that `zero` is not changed for `ADD HL, rr`.

## Flag Reference

The Game Boy CPU stores flags in the upper four bits of register `F`.

```text
Bit 7: Z, zero flag
Bit 6: N, subtract flag
Bit 5: H, half-carry flag
Bit 4: C, carry flag
Bits 3-0: always 0
```

### Zero Flag

Set when the result of an operation is `0`.

```rust
self.registers.f.zero = result == 0;
```

### Subtract Flag

Set for subtraction-like operations.

```rust
self.registers.f.subtract = true;  // SUB, SBC, CP, DEC
self.registers.f.subtract = false; // ADD, ADC, INC, AND, OR, XOR
```

### Half-Carry Flag

For 8-bit addition, half-carry means the lower nibble overflowed:

```rust
(left & 0xF) + (right & 0xF) > 0xF
```

For 16-bit `ADD HL`, half-carry means bit 11 overflowed into bit 12:

```rust
(left & 0x0FFF) + (right & 0x0FFF) > 0x0FFF
```

For subtraction, the half-carry flag represents a borrow from the upper nibble. That should be handled separately from addition.

### Carry Flag

For 8-bit addition:

```rust
(left as u16) + (right as u16) > 0xFF
```

For 16-bit addition:

```rust
(left as u32) + (right as u32) > 0xFFFF
```

For subtraction, carry represents a borrow.

## Suggested Implementation Order

A practical order while learning:

1. Register getters and setters for `AF`, `BC`, `DE`, and `HL`.
2. Flag conversion to and from `u8`.
3. Basic 8-bit loads: `LD r, r`.
4. Basic 8-bit arithmetic: `ADD`, `ADC`, `SUB`, `SBC`.
5. 16-bit register-pair arithmetic: `ADD HL, rr`, `INC rr`, `DEC rr`.
6. Memory reads and writes through `(HL)`.
7. Immediate operands like `d8` and `d16`.
8. Jumps, calls, returns, and stack instructions.
9. CB-prefixed bit operations.
10. Interrupt behavior.

## Useful Mental Model

Try not to implement instructions only by their names. Implement them by their shape:

```text
8-bit register operation
16-bit register-pair operation
memory operation
immediate-value operation
control-flow operation
stack operation
bit operation
```

That makes confusing names like `ADD`, `ADC`, and `ADD HL` much easier to separate.

## References

- DMG-01 guide: https://rylev.github.io/DMG-01/public/book/
- Pan Docs CPU instruction set: https://gbdev.io/pandocs/CPU_Instruction_Set.html
- Opcode table: https://gbdev.io/gb-opcodes/optables/
