# Makefile
TARGET := riscv64gc-unknown-none-elf
MODE := release
KERNEL_ELF := target/$(TARGET)/$(MODE)/os
KERNEL_BIN := $(KERNEL_ELF).bin
SBI := ../bootloader/opensbi.bin

# 编译
build:
	cargo build --$(MODE)
	rust-objcopy --binary-architecture=riscv64 $(KERNEL_ELF) --strip-all -O binary $(KERNEL_BIN)

# 运行
run: build
	qemu-system-riscv64 -machine virt -nographic -bios $(SBI) -device loader,file=$(KERNEL_BIN),addr=0x80200000

# 清理
clean:
	cargo clean
