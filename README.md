# lc3-rust
An [LC-3](https://en.wikipedia.org/wiki/Little_Computer_3) virtual machine written in Rust.

Our VM will simulate the LC-3, an educational computer architecture commonly used to teach university students computer architecture and assembly. It has a simplified instruction set compared to x86, but demonstrates the main ideas used by modern CPUs.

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
./lc3-<ver> <obj-name> # Release installation
```
Ctrl+C to exit any program/game.

## Rogue
W-A-S-D control and main goal is to use wasd to for "@" to reach destination "D".
Open links are edges are reversive.
If you are unable to control OR have some issue in thi game,you can dm me at hc slack with "nulldonut" :)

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
