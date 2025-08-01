[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/Pq5xIgEZ)

# Minimal OS Project

## Team Members
- Robert Osnaga (GitHub: @Osnaga-Robert)
- Dragos Plesa (GitHub: @dragosplesa)
- Bogdan Sprincenatu (GitHub: @danelu1)

## Project Overview
The goal of this year's project is for each team to create, compile and emulate (using qemu) a light-weight operating system. There are no constraints related to the programming language that is used when writing the OS or the target architecture. The minimal requirements for the OS are:
- Booting and displaying a minimal console
- Executing basic commands
- Running multiple processes
- Implementing process sandboxing
- Implementing a minimal scheduler

---

## Phase 1: Minimal OS Setup

### Features Implemented
- Boots into a simple console using `qemu`
- Basic command interpreter (shell) that supports a few built-in commands like:
  - `help`
  - `echo`
  - `clear`

## Building and Running

- rustup override set nightly - to set the Rust toolchain to nightly for the project
- cargo run - to run the project
- cargo test - to run the tests


## Contribution Guidelines
Each team member is required to:
- Work on separate branches
- Create Pull Requests (PRs) to the `main` branch

---

## Useful Resources
- [Lab 0 - Boot](https://siso.pages.upb.ro/docs/lab/00)
- [Lab 1 - Minimal Console](https://siso.pages.upb.ro/docs/lab/01)
- [Lab 2 - Keyboard Input](https://siso.pages.upb.ro/docs/lab/02)
- [Lab 3+ - Additional Features](https://siso.pages.upb.ro/docs/lab/03)

---

## Notes
- This project follows the guidelines and structure taught during the [SISO labs](https://siso.pages.upb.ro/).
- All steps are carefully implemented and fully understood by each member.

---

# 🚀 Let's build an OS!

