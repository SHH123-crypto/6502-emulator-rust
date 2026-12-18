# 6502 Emulator Rust

A Rockwell 6502 CPU emulator written in Rust without the standard library.

> **Project status:** Early development. CPU registers, RAM, status flags, reset behavior, and basic bus operations are implemented. Instruction execution and the full opcode table are still being developed.

## Features

- `#![no_std]` and `#![no_main]` implementation
- 64 KiB addressable RAM
- 6502 CPU registers:
  - Accumulator (`A`)
  - Index registers (`X` and `Y`)
  - Program counter (`PC`)
  - Stack pointer (`SP`)
  - Status register
- Carry, zero, interrupt, decimal, break, overflow, and negative flags
- RAM read/write bus operations
- Direct Linux syscall-based output and process exit
- Custom memory routines for a freestanding executable

## Project Structure

```text
.
├── Cargo.toml
└── src
    ├── main.rs       # Freestanding entry point and smoke tests
    ├── CPUMain.rs   # CPU registers, flags, RAM, and bus operations
    ├── logger.rs     # no_std printing through Linux syscalls
    └── ram.rs        # Experimental RAM helpers
```

## Requirements

- Linux x86-64
- Rust 1.85 or newer
- Cargo
- NASM is not required

## Building

```bash
git clone https://github.com/SHH123-crypto/6502-emulator-rust.git
cd 6502-emulator-rust
cargo build
```

Build an optimized executable:

```bash
cargo build --release
```

## Running

```bash
./target/debug/basic-cpu-emul
```

On success, the program prints:

```text
on gang everything worked
```

The executable currently checks RAM read/write operations and status flag behavior.

## How It Works

The emulator provides a 64 KiB RAM array and a minimal CPU register structure. RAM access is routed through `Bus::ram_read` and `Bus::ram_write`.

```rust
let mut ram = CpuRam::new();

Bus::ram_write(&mut ram, 0x0123, 12);
let value = Bus::ram_read(&ram, 0x0123);
```

CPU status flags can be queried and modified through `cpuReg`:

```rust
cpu.set_flag(Flags6502::B, true);

if cpu.get_flag(Flags6502::B) {
    println!("Break flag is set");
}
```

CPU reset reads the reset vector at `$FFFC`/`$FFFD`, initializes the registers, sets the stack pointer to `$FD`, and clears the status register.

## Development Roadmap

- [x] Add the complete 6502 opcode table
- [ ] Implement addressing modes
- [ ] Implement instruction execution
- [ ] Add stack and interrupt handling
- [ ] Add decimal-mode behavior
- [ ] Track and implement cycle counts
- [ ] Support Rockwell-specific instructions if applicable
- [ ] Add unit and instruction conformance tests
- [ ] Provide a configurable bus abstraction
- [ ] Support platforms other than Linux x86-64
- [ ] Improve documentation and public APIs

## Limitations

This repository is a work in progress:

- Instructions are currently enumerated but not executed.
- `ram.rs` is not included as a module in the current source tree.
- The project uses Linux-specific raw syscalls and assembly.
- There is no external bus/device abstraction yet.
- Public APIs are not finalized.
- There is currently no license file.

## Contributing

Contributions are welcome. To work on the emulator:

1. Fork the repository.
2. Create a focused feature branch.
3. Add or update tests where possible.
4. Ensure `cargo build` succeeds.
5. Open a pull request describing the change.

## License

A license has not yet been selected. Please do not redistribute or reuse the project until a license is added.
