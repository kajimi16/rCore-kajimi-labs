#![no_main]
#![no_std]

#[macro_use]
mod console;

mod lang_items;
mod sbi;
use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();
    unsafe extern "C" {
        fn stext();
        fn etext();
        fn srodata();
        fn erodata();
        fn sdata();
        fn edata();
        fn sbss();
        fn ebss();
    }
    let start_text = stext as usize;
    let end_text = etext as usize;

    let start_rodata = srodata as usize;
    let end_rodata = erodata as usize;

    // 按照你定义的语义输出
    info!(".text [{:#x}, {:#x})", stext as usize, etext as usize);
    debug!(".rodata [{:#x}, {:#x})", srodata as usize, erodata as usize);
    error!(".data [{:#x}, {:#x})", sdata as usize, edata as usize);
    trace!(".bss [{:#x}, {:#x})", sbss as usize, ebss as usize);

    warn!("Kernel test complete, entering idle loop...");
    // 假设 s, e, start 已经是 usize 或 i32
    info!(".text   range: [{:#x}, {:#x})", start_text, end_text);
    info!(".rodata range: [{:#x}, {:#x})", start_rodata, end_rodata);

    // 计算大小 (Size)
    info!(".text   size : {} KB", (end_text - start_text) / 1024);
    println!("Hello, world!");
    panic!("Shutdown machine!");
}

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    (sbss as usize..ebss as usize).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}
