# --- 项目路径配置 ---
TARGET := target/riscv64gc-unknown-none-elf/release/os
BINARY := $(TARGET).bin
SBI    := ../rCore-Tutorial-v3/bootloader/rustsbi-qemu.bin

# --- 工具链配置 ---
OBJCOPY := rust-objcopy --strip-all
QEMU    := qemu-system-riscv64

# --- 日志等级配置 (重点) ---
# 如果命令行没给 LOG 赋值，默认使用 INFO
LOG ?= INFO

# --- 颜色定义 ---
ifeq ($(shell uname), Darwin) # macOS 适配
    ESC := \x1b
else
    ESC := \e
endif

CYAN   := $(ESC)[36m
GREEN  := $(ESC)[32m
RESET  := $(ESC)[0m

# --- 构建目标 ---
.PHONY: build run clean

build:
	@printf "$(CYAN)>>> Building Kernel with LOG=$(LOG)$(RESET)\n"
	@LOG=$(LOG) cargo build --release
	@$(OBJCOPY) $(TARGET) -O binary $(BINARY)

run: build
	@printf "$(GREEN)>>> Launching QEMU with RustSBI$(RESET)\n"
	@$(QEMU) \
		-machine virt \
		-nographic \
		-bios $(SBI) \
		-device loader,file=$(BINARY),addr=0x80200000

clean:
	@cargo clean
	@rm -f $(BINARY)