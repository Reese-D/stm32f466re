#![no_main]
#![no_std]

//use core::arch::global_asm; //allows inline assembly
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn main() {
     loop {}
}
