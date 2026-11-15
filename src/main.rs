#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
extern "C" fn _start() {
    const MSG: &[u8] = b"Hello RISC-V sys_write!\n";
    unsafe {
        core::arch::asm!(
            "li a7, 64",
            "li a0, 1",
            "mv a1, {msg_ptr}",
            "mv a2, {msg_len}",
            "ecall",
            "li a7, 93",
            "li a0, 0",
            "ecall",
            msg_ptr = in(reg) MSG.as_ptr(),
            msg_len = in(reg) MSG.len(),
            options(nomem)
        );
    }
}
