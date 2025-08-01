#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(siso_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use siso_os::println;
use siso_os::print;
use bootloader::{BootInfo, entry_point};
use alloc::{boxed::Box, vec, vec::Vec, rc::Rc};
use siso_os::task::{Task, simple_executor::SimpleExecutor};
use siso_os::task::keyboard;
use siso_os::task::executor::Executor;
use x86_64::structures::paging::Mapper as _;

extern crate alloc;

entry_point!(kernel_main);

#[no_mangle]
fn kernel_main(boot_info: &'static BootInfo) -> ! {
    use siso_os::memory;
    use x86_64::{structures::paging::Page, VirtAddr};
    use siso_os::memory::BootInfoFrameAllocator;
    use siso_os::allocator;

    println!("Hello World{}", "!");
    siso_os::init();

    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe {
        BootInfoFrameAllocator::init(&boot_info.memory_map)
    };

    const CLOCK_ADDR : u64 = 0x3555_0000_0000;
    const KEYBOARD_ADDR : u64 = 0x3556_0000_0000;
    const SAND_BOXING_ADDR : u64 = 0x3557_0000_0000;

    let clock_page = Page::containing_address(VirtAddr::new(CLOCK_ADDR));
    let keyboard_page = Page::containing_address(VirtAddr::new(KEYBOARD_ADDR));
    let sandboxing_page: Page = Page::containing_address(VirtAddr::new(SAND_BOXING_ADDR));
    siso_os::memory::create_example_mapping(
        clock_page,
        &mut mapper,
        &mut frame_allocator,
    );

    siso_os::memory::create_example_mapping(
        keyboard_page,
        &mut mapper,
        &mut frame_allocator,
    );
    siso_os::memory::create_example_mapping(
        sandboxing_page,
        &mut mapper,
        &mut frame_allocator,
    );

    let clock_ptr: *mut u64 = clock_page.start_address().as_mut_ptr();
    let keyboard_ptr: *mut u64 = keyboard_page.start_address().as_mut_ptr();
    // let sandboxing_ptr: *mut u64 = sandboxing_page.start_address().as_mut_ptr();

    allocator::init_heap(&mut mapper, &mut frame_allocator)
        .expect("heap initialization failed");

    let mut executor = Executor::new();
    // executor.spawn(Task::new(example_task()));
    executor.spawn(Task::new(keyboard::shell_input_task(keyboard_ptr)));
    executor.spawn(Task::new(timer_task(clock_ptr)));
    // executor.spawn(Task::new(example_task(sandboxing_ptr)));
    // unsafe {
    //     mapper.unmap(sandboxing_page).expect("unmap failed");
    // }
    // executor.spawn(Task::new(example_task(sandboxing_ptr)));
    executor.run();

    #[cfg(test)]
    test_main();
    println!("It did not crash!");
    
    siso_os::hlt_loop();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    siso_os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    siso_os::test_panic_handler(info)
}

async fn async_number() -> u32 {
    42
}

async fn example_task(ptr: *mut u64) {
    let number = async_number().await;
    println!("async number: {}", number);
    unsafe {
        ptr.write_volatile(number as u64);
    }
}

async fn timer_task(clock_ptr: *mut u64) {
    use siso_os::task::timer::TimerStream;
    use futures_util::stream::StreamExt;

    let mut timer = TimerStream::new();

    while let Some(tick) = timer.next().await {
        if (tick % 90) == 0 {
            unsafe{
                clock_ptr.write_volatile(tick);
                println!("Clock tick: {}", tick);
            }
        }
    }
}
