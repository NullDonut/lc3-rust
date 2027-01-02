# lc3-rust
An LC-3 virtual machine written in Rust.

## Requiremnts 
- A not so old rust compiler

## Building
```sh
git clone https://github.com/nulldonut/lc3-rust
cd lc3-rust
cargo build --release
```

## Usage

A few binary stuff like 2048 are provided in Repo-Self build to test.

```sh
./target/release/lc3 <obj-name> # If built from source
./lc3-<ver> <obj-name> #Release installation
```
Ctrl+C to exit any program/game.

## Supported
- All LC3 instructions and their proper memory implementation.
- Keyboard and tui display works

## Limitations
- Keyboard input is ASCII only.
- Display registers are not implemented.
- Some programs with infinite loop doesn't work/exit with Ctrl+C, you have to manually kill the process that time.

## AI disclosure
- A small amount of commits where made by AI has i was unable to figure out display issues.
- The net AI usage by time is 5-10 min ig. 

## Sources / Refrence :-
https://www.jmeiners.com/lc3-vm
