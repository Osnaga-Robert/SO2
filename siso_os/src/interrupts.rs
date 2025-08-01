use spin::Mutex;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};
use crate::println;
use crate::gdt;
use pic8259::ChainedPics;
use spin;
use lazy_static::lazy_static;
use crate::print;


pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = PIC_1_OFFSET + 8;

const MAX_BUFFER_SIZE: usize = 256;

pub struct InputBuffer {
    buffer: [u8; MAX_BUFFER_SIZE],
    len: usize,
}

impl InputBuffer {
    pub fn new() -> Self {
        InputBuffer {
            buffer: [0; MAX_BUFFER_SIZE],
            len: 0,
        }
    }

    pub fn push(&mut self, byte: u8) {
        if self.len < MAX_BUFFER_SIZE {
            self.buffer[self.len] = byte;
            self.len += 1;
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn as_str(&self) -> Option<&str> {
        core::str::from_utf8(&self.buffer[..self.len]).ok()
    }

    pub fn pop(&mut self) {
        if self.len > 0 {
            self.len -= 1;
        }
    }
    
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        unsafe {
            idt.double_fault.set_handler_fn(double_fault_handler)
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }
        idt[InterruptIndex::Timer.as_usize()]
            .set_handler_fn(timer_interrupt_handler);
        idt[InterruptIndex::Keyboard.as_usize()]
            .set_handler_fn(keyboard_interrupt_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        idt
    };
}

lazy_static! {
    pub static ref INPUT_BUFFER: Mutex<InputBuffer> = Mutex::new(InputBuffer::new());
}

extern "x86-interrupt" fn double_fault_handler(
    stack_frame: InterruptStackFrame, _error_code: u64) -> !
{
    panic!("EXCEPTION: DOUBLE FAULT\n{:#?}", stack_frame);
}

pub fn init_idt() {
    IDT.load();
}

extern "x86-interrupt" fn breakpoint_handler(
    stack_frame: InterruptStackFrame)
{
    println!("EXCEPTION: BREAKPOINT\n{:#?}", stack_frame);
}

#[test_case]
fn test_breakpoint_exception() {
    x86_64::instructions::interrupts::int3();
}

pub static PICS: spin::Mutex<ChainedPics> =
    spin::Mutex::new(unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) });

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum InterruptIndex {
    Timer = PIC_1_OFFSET,
    Keyboard,
}

impl InterruptIndex {
    fn as_u8(self) -> u8 {
        self as u8
    }

    fn as_usize(self) -> usize {
        usize::from(self.as_u8())
    }
}

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
    crate::task::timer::add_timer_tick();

    unsafe {
        PICS.lock()
            .notify_end_of_interrupt(InterruptIndex::Timer.as_u8());
    }
}

// extern "x86-interrupt" fn keyboard_interrupt_handler(
//     _stack_frame: InterruptStackFrame)
// {
//     use pc_keyboard::{layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1};
//     use spin::Mutex;
//     use x86_64::instructions::port::Port;

//     lazy_static! {
//         static ref KEYBOARD: Mutex<Keyboard<layouts::Us104Key, ScancodeSet1>> =
//             Mutex::new(Keyboard::new(ScancodeSet1::new(),
//                 layouts::Us104Key, HandleControl::Ignore)
//             );
//     }

//     let mut keyboard = KEYBOARD.lock();
//     let mut port = Port::new(0x60);

//     let scancode: u8 = unsafe { port.read() };
//     if let Ok(Some(key_event)) = keyboard.add_byte(scancode) {
//         if let Some(key) = keyboard.process_keyevent(key_event) {
//             match key {
//                 DecodedKey::Unicode('\n') => {
//                     print!("\n");
//                     let mut buffer = INPUT_BUFFER.lock();
//                     if let Some(input) = buffer.as_str() {
//                         crate::shell::process_command(input);
//                     }
//                     buffer.clear();
//                     print!("> ");
//                 }

//                 DecodedKey::Unicode('\x08') => {
//                     let mut buffer = INPUT_BUFFER.lock();
//                     if !buffer.is_empty() {
//                         buffer.pop();
//                         crate::vga_buffer::handle_backspace();
//                     }
//                 }

//                 DecodedKey::Unicode(c) => {
//                     print!("{}", c);
//                     INPUT_BUFFER.lock().push(c as u8);
//                 }

//                 _ => {}
//             }
//         }
//     }

//     unsafe {
//         PICS.lock()
//             .notify_end_of_interrupt(InterruptIndex::Keyboard.as_u8());
//     }
// }

extern "x86-interrupt" fn keyboard_interrupt_handler(
    _stack_frame: InterruptStackFrame
) {
    use x86_64::instructions::port::Port;

    let mut port = Port::new(0x60);
    let scancode: u8 = unsafe { port.read() };
    crate::task::keyboard::add_scancode(scancode); // new

    unsafe {
        PICS.lock()
            .notify_end_of_interrupt(InterruptIndex::Keyboard.as_u8());
    }
}

use x86_64::structures::idt::PageFaultErrorCode;
use crate::hlt_loop;

extern "x86-interrupt" fn page_fault_handler(
    stack_frame: InterruptStackFrame,
    error_code: PageFaultErrorCode,
) {
    use x86_64::registers::control::Cr2;

    println!("EXCEPTION: PAGE FAULT");
    println!("Accessed Address: {:?}", Cr2::read());
    println!("Error Code: {:?}", error_code);
    println!("{:#?}", stack_frame);
    hlt_loop();
}

