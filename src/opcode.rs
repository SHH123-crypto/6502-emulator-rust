#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AddressingMode {
    Accumulator,
    Immediate,
    Absolute,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    AbsoluteX,
    AbsoluteY,
    Implied,
    Relative,
    IndexedIndirectX,
    IndirectIndexedY,
    Indirect,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Instruction {
    ADC,
    AND,
    ASL,
    BCC,
    BCS,
    BEQ,
    BIT,
    BMI,
    BNE,
    BPL,
    BRK,
    BVC,
    BVS,
    CLC,
    CLD,
    CLI,
    CLV,
    CMP,
    CPX,
    CPY,
    DEC,
    DEX,
    DEY,
    EOR,
    INC,
    INX,
    INY,
    JMP,
    JSR,
    LDA,
    LDX,
    LDY,
    LSR,
    NOP,
    ORA,
    PHA,
    PHP,
    PLA,
    PLP,
    ROL,
    ROR,
    RTI,
    RTS,
    SBC,
    SEC,
    SED,
    SEI,
    STA,
    STX,
    STY,
    TAX,
    TAY,
    TSX,
    TXA,
    TXS,
    TYA,
}

#[derive(Clone, Copy, Debug)]
pub struct Opcode {
    pub instruction: Instruction,
    pub mode: AddressingMode,
    pub cycles: u8,
}

pub const fn op(instruction: Instruction, mode: AddressingMode, cycles: u8) -> Opcode {
    Opcode {
        instruction,
        mode,
        cycles,
    }
}

const ILLEGAL: Opcode = op(Instruction::NOP, AddressingMode::Implied, 2);

pub static OPCODE_TABLE: [Opcode; 256] = [
    op(Instruction::BRK, AddressingMode::Implied, 7), // 00
    op(Instruction::ORA, AddressingMode::IndexedIndirectX, 6), // 01
    ILLEGAL, // 02
    ILLEGAL, // 03
    ILLEGAL, // 04
    op(Instruction::ORA, AddressingMode::ZeroPage, 3), // 05
    op(Instruction::ASL, AddressingMode::ZeroPage, 5), // 06
    ILLEGAL, // 07
    op(Instruction::PHP, AddressingMode::Implied, 3), // 08
    op(Instruction::ORA, AddressingMode::Immediate, 2), // 09
    op(Instruction::ASL, AddressingMode::Accumulator, 2), // 0A
    ILLEGAL, // 0B
    ILLEGAL, // 0C
    op(Instruction::ORA, AddressingMode::Absolute, 4), // 0D
    op(Instruction::ASL, AddressingMode::Absolute, 6), // 0E
    ILLEGAL, // 0F
    op(Instruction::BPL, AddressingMode::Relative, 2), // 10
    op(Instruction::ORA, AddressingMode::IndirectIndexedY, 5), // 11
    ILLEGAL, // 12
    ILLEGAL, // 13
    ILLEGAL, // 14
    op(Instruction::ORA, AddressingMode::ZeroPageX, 4), // 15
    op(Instruction::ASL, AddressingMode::ZeroPageX, 6), // 16
    ILLEGAL, // 17
    op(Instruction::CLC, AddressingMode::Implied, 2), // 18
    op(Instruction::ORA, AddressingMode::AbsoluteY, 4), // 19
    ILLEGAL, // 1A
    ILLEGAL, // 1B
    ILLEGAL, // 1C
    op(Instruction::ORA, AddressingMode::AbsoluteX, 4), // 1D
    op(Instruction::ASL, AddressingMode::AbsoluteX, 7), // 1E
    ILLEGAL, // 1F
    op(Instruction::JSR, AddressingMode::Absolute, 6), // 20
    op(Instruction::AND, AddressingMode::IndexedIndirectX, 6), // 21
    ILLEGAL, // 22
    ILLEGAL, // 23
    op(Instruction::BIT, AddressingMode::ZeroPage, 3), // 24
    op(Instruction::AND, AddressingMode::ZeroPage, 3), // 25
    op(Instruction::ROL, AddressingMode::ZeroPage, 5), // 26
    ILLEGAL, // 27
    op(Instruction::PLP, AddressingMode::Implied, 4), // 28
    op(Instruction::AND, AddressingMode::Immediate, 2), // 29
    op(Instruction::ROL, AddressingMode::Accumulator, 2), // 2A
    ILLEGAL, // 2B
    op(Instruction::BIT, AddressingMode::Absolute, 4), // 2C
    op(Instruction::AND, AddressingMode::Absolute, 4), // 2D
    op(Instruction::ROL, AddressingMode::Absolute, 6), // 2E
    ILLEGAL, // 2F
    op(Instruction::BMI, AddressingMode::Relative, 2), // 30
    op(Instruction::AND, AddressingMode::IndirectIndexedY, 5), // 31
    ILLEGAL, // 32
    ILLEGAL, // 33
    ILLEGAL, // 34
    op(Instruction::AND, AddressingMode::ZeroPageX, 4), // 35
    op(Instruction::ROL, AddressingMode::ZeroPageX, 6), // 36
    ILLEGAL, // 37
    op(Instruction::SEC, AddressingMode::Implied, 2), // 38
    op(Instruction::AND, AddressingMode::AbsoluteY, 4), // 39
    ILLEGAL, // 3A
    ILLEGAL, // 3B
    ILLEGAL, // 3C
    op(Instruction::AND, AddressingMode::AbsoluteX, 4), // 3D
    op(Instruction::ROL, AddressingMode::AbsoluteX, 7), // 3E
    ILLEGAL, // 3F
    op(Instruction::RTI, AddressingMode::Implied, 6), // 40
    op(Instruction::EOR, AddressingMode::IndexedIndirectX, 6), // 41
    ILLEGAL, // 42
    ILLEGAL, // 43
    ILLEGAL, // 44
    op(Instruction::EOR, AddressingMode::ZeroPage, 3), // 45
    op(Instruction::LSR, AddressingMode::ZeroPage, 5), // 46
    ILLEGAL, // 47
    op(Instruction::PHA, AddressingMode::Implied, 3), // 48
    op(Instruction::EOR, AddressingMode::Immediate, 2), // 49
    op(Instruction::LSR, AddressingMode::Accumulator, 2), // 4A
    ILLEGAL, // 4B
    op(Instruction::JMP, AddressingMode::Absolute, 3), // 4C
    op(Instruction::EOR, AddressingMode::Absolute, 4), // 4D
    op(Instruction::LSR, AddressingMode::Absolute, 6), // 4E
    ILLEGAL, // 4F
    op(Instruction::BVC, AddressingMode::Relative, 2), // 50
    op(Instruction::EOR, AddressingMode::IndirectIndexedY, 5), // 51
    ILLEGAL, // 52
    ILLEGAL, // 53
    ILLEGAL, // 54
    op(Instruction::EOR, AddressingMode::ZeroPageX, 4), // 55
    op(Instruction::LSR, AddressingMode::ZeroPageX, 6), // 56
    ILLEGAL, // 57
    op(Instruction::CLI, AddressingMode::Implied, 2), // 58
    op(Instruction::EOR, AddressingMode::AbsoluteY, 4), // 59
    ILLEGAL, // 5A
    ILLEGAL, // 5B
    ILLEGAL, // 5C
    op(Instruction::EOR, AddressingMode::AbsoluteX, 4), // 5D
    op(Instruction::LSR, AddressingMode::AbsoluteX, 7), // 5E
    ILLEGAL, // 5F
    op(Instruction::RTS, AddressingMode::Implied, 6), // 60
    op(Instruction::ADC, AddressingMode::IndexedIndirectX, 6), // 61
    ILLEGAL, // 62
    ILLEGAL, // 63
    ILLEGAL, // 64
    op(Instruction::ADC, AddressingMode::ZeroPage, 3), // 65
    op(Instruction::ROR, AddressingMode::ZeroPage, 5), // 66
    ILLEGAL, // 67
    op(Instruction::PLA, AddressingMode::Implied, 4), // 68
    op(Instruction::ADC, AddressingMode::Immediate, 2), // 69
    op(Instruction::ROR, AddressingMode::Accumulator, 2), // 6A
    ILLEGAL, // 6B
    op(Instruction::JMP, AddressingMode::Indirect, 5), // 6C
    op(Instruction::ADC, AddressingMode::Absolute, 4), // 6D
    op(Instruction::ROR, AddressingMode::Absolute, 6), // 6E
    ILLEGAL, // 6F
    op(Instruction::BVS, AddressingMode::Relative, 2), // 70
    op(Instruction::ADC, AddressingMode::IndirectIndexedY, 5), // 71
    ILLEGAL, // 72
    ILLEGAL, // 73
    ILLEGAL, // 74
    op(Instruction::ADC, AddressingMode::ZeroPageX, 4), // 75
    op(Instruction::ROR, AddressingMode::ZeroPageX, 6), // 76
    ILLEGAL, // 77
    op(Instruction::SEI, AddressingMode::Implied, 2), // 78
    op(Instruction::ADC, AddressingMode::AbsoluteY, 4), // 79
    ILLEGAL, // 7A
    ILLEGAL, // 7B
    ILLEGAL, // 7C
    op(Instruction::ADC, AddressingMode::AbsoluteX, 4), // 7D
    op(Instruction::ROR, AddressingMode::AbsoluteX, 7), // 7E
    ILLEGAL, // 7F
    ILLEGAL, // 80
    op(Instruction::STA, AddressingMode::IndexedIndirectX, 6), // 81
    ILLEGAL, // 82
    ILLEGAL, // 83
    op(Instruction::STY, AddressingMode::ZeroPage, 3), // 84
    op(Instruction::STA, AddressingMode::ZeroPage, 3), // 85
    op(Instruction::STX, AddressingMode::ZeroPage, 3), // 86
    ILLEGAL, // 87
    op(Instruction::DEY, AddressingMode::Implied, 2), // 88
    ILLEGAL, // 89
    op(Instruction::TXA, AddressingMode::Implied, 2), // 8A
    ILLEGAL, // 8B
    op(Instruction::STY, AddressingMode::Absolute, 4), // 8C
    op(Instruction::STA, AddressingMode::Absolute, 4), // 8D
    op(Instruction::STX, AddressingMode::Absolute, 4), // 8E
    ILLEGAL, // 8F
    op(Instruction::BCC, AddressingMode::Relative, 2), // 90
    op(Instruction::STA, AddressingMode::IndirectIndexedY, 6), // 91
    ILLEGAL, // 92
    ILLEGAL, // 93
    op(Instruction::STY, AddressingMode::ZeroPageX, 4), // 94
    op(Instruction::STA, AddressingMode::ZeroPageX, 4), // 95
    op(Instruction::STX, AddressingMode::ZeroPageY, 4), // 96
    ILLEGAL, // 97
    op(Instruction::TYA, AddressingMode::Implied, 2), // 98
    op(Instruction::STA, AddressingMode::AbsoluteY, 5), // 99
    op(Instruction::TXS, AddressingMode::Implied, 2), // 9A
    ILLEGAL, // 9B
    ILLEGAL, // 9C
    op(Instruction::STA, AddressingMode::AbsoluteX, 5), // 9D
    ILLEGAL, // 9E
    ILLEGAL, // 9F
    op(Instruction::LDY, AddressingMode::Immediate, 2), // A0
    op(Instruction::LDA, AddressingMode::IndexedIndirectX, 6), // A1
    op(Instruction::LDX, AddressingMode::Immediate, 2), // A2
    ILLEGAL, // A3
    op(Instruction::LDY, AddressingMode::ZeroPage, 3), // A4
    op(Instruction::LDA, AddressingMode::ZeroPage, 3), // A5
    op(Instruction::LDX, AddressingMode::ZeroPage, 3), // A6
    ILLEGAL, // A7
    op(Instruction::TAY, AddressingMode::Implied, 2), // A8
    op(Instruction::LDA, AddressingMode::Immediate, 2), // A9
    op(Instruction::TAX, AddressingMode::Implied, 2), // AA
    ILLEGAL, // AB
    op(Instruction::LDY, AddressingMode::Absolute, 4), // AC
    op(Instruction::LDA, AddressingMode::Absolute, 4), // AD
    op(Instruction::LDX, AddressingMode::Absolute, 4), // AE
    ILLEGAL, // AF
    op(Instruction::BCS, AddressingMode::Relative, 2), // B0
    op(Instruction::LDA, AddressingMode::IndirectIndexedY, 5), // B1
    ILLEGAL, // B2
    ILLEGAL, // B3
    op(Instruction::LDY, AddressingMode::ZeroPageX, 4), // B4
    op(Instruction::LDA, AddressingMode::ZeroPageX, 4), // B5
    op(Instruction::LDX, AddressingMode::ZeroPageY, 4), // B6
    ILLEGAL, // B7
    op(Instruction::CLV, AddressingMode::Implied, 2), // B8
    op(Instruction::LDA, AddressingMode::AbsoluteY, 4), // B9
    op(Instruction::TSX, AddressingMode::Implied, 2), // BA
    ILLEGAL, // BB
    op(Instruction::LDY, AddressingMode::AbsoluteX, 4), // BC
    op(Instruction::LDA, AddressingMode::AbsoluteX, 4), // BD
    op(Instruction::LDX, AddressingMode::AbsoluteY, 4), // BE
    ILLEGAL, // BF
    op(Instruction::CPY, AddressingMode::Immediate, 2), // C0
    op(Instruction::CMP, AddressingMode::IndexedIndirectX, 6), // C1
    ILLEGAL, // C2
    ILLEGAL, // C3
    op(Instruction::CPY, AddressingMode::ZeroPage, 3), // C4
    op(Instruction::CMP, AddressingMode::ZeroPage, 3), // C5
    op(Instruction::DEC, AddressingMode::ZeroPage, 5), // C6
    ILLEGAL, // C7
    op(Instruction::INY, AddressingMode::Implied, 2), // C8
    op(Instruction::CMP, AddressingMode::Immediate, 2), // C9
    op(Instruction::DEX, AddressingMode::Implied, 2), // CA
    ILLEGAL, // CB
    op(Instruction::CPY, AddressingMode::Absolute, 4), // CC
    op(Instruction::CMP, AddressingMode::Absolute, 4), // CD
    op(Instruction::DEC, AddressingMode::Absolute, 6), // CE
    ILLEGAL, // CF
    op(Instruction::BNE, AddressingMode::Relative, 2), // D0
    op(Instruction::CMP, AddressingMode::IndirectIndexedY, 5), // D1
    ILLEGAL, // D2
    ILLEGAL, // D3
    ILLEGAL, // D4
    op(Instruction::CMP, AddressingMode::ZeroPageX, 4), // D5
    op(Instruction::DEC, AddressingMode::ZeroPageX, 6), // D6
    ILLEGAL, // D7
    op(Instruction::CLD, AddressingMode::Implied, 2), // D8
    op(Instruction::CMP, AddressingMode::AbsoluteY, 4), // D9
    ILLEGAL, // DA
    ILLEGAL, // DB
    ILLEGAL, // DC
    op(Instruction::CMP, AddressingMode::AbsoluteX, 4), // DD
    op(Instruction::DEC, AddressingMode::AbsoluteX, 7), // DE
    ILLEGAL, // DF
    op(Instruction::CPX, AddressingMode::Immediate, 2), // E0
    op(Instruction::SBC, AddressingMode::IndexedIndirectX, 6), // E1
    ILLEGAL, // E2
    ILLEGAL, // E3
    op(Instruction::CPX, AddressingMode::ZeroPage, 3), // E4
    op(Instruction::SBC, AddressingMode::ZeroPage, 3), // E5
    op(Instruction::INC, AddressingMode::ZeroPage, 5), // E6
    ILLEGAL, // E7
    op(Instruction::INX, AddressingMode::Implied, 2), // E8
    op(Instruction::SBC, AddressingMode::Immediate, 2), // E9
    op(Instruction::NOP, AddressingMode::Implied, 2), // EA
    ILLEGAL, // EB
    op(Instruction::CPX, AddressingMode::Absolute, 4), // EC
    op(Instruction::SBC, AddressingMode::Absolute, 4), // ED
    op(Instruction::INC, AddressingMode::Absolute, 6), // EE
    ILLEGAL, // EF
    op(Instruction::BEQ, AddressingMode::Relative, 2), // F0
    op(Instruction::SBC, AddressingMode::IndirectIndexedY, 5), // F1
    ILLEGAL, // F2
    ILLEGAL, // F3
    ILLEGAL, // F4
    op(Instruction::SBC, AddressingMode::ZeroPageX, 4), // F5
    op(Instruction::INC, AddressingMode::ZeroPageX, 6), // F6
    ILLEGAL, // F7
    op(Instruction::SED, AddressingMode::Implied, 2), // F8
    op(Instruction::SBC, AddressingMode::AbsoluteY, 4), // F9
    ILLEGAL, // FA
    ILLEGAL, // FB
    ILLEGAL, // FC
    op(Instruction::SBC, AddressingMode::AbsoluteX, 4), // FD
    op(Instruction::INC, AddressingMode::AbsoluteX, 7), // FE
    ILLEGAL, // FF
];

