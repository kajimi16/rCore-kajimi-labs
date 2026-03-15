# rcore 第一章额外问题

rustc 1.82.0-nightly 及以上获取错误信息不需要在main.rs中增加属性#![feature(panic_info_message)]了，高版本已经是稳定特性  

在lang_items.rs中，会有info.message().unwrap()报错，建议直接改成info.message()，本人修改后可直接运行。  （因为版本不同导致）

如果不想通过 GDB 对于 Qemu 进行调试而是直接运行 Qemu 的话，则要删掉最后一行的 -s -S 。   

没有输出，然后执行 rust-objcopy --strip-all target/riscv64gc-unknown-none-elf/release/os -O binary target/riscv64gc-unknown-none-elf/release/os.bin 去掉元数据就有输出了。  



