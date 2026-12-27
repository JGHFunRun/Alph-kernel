# Builds images (.iso and .img)
# *only* used to build the images
# use cargo to build the kernel
# this assumes by default the kernel is located at `target/${ARCH}-alphos/${BUILD_TYPE}/alph-kernel`

limine-dir := ~/clone/limine-binary

limine-conf := limine.conf

arch := x86_64
build-type := debug
kernel-path := target/${arch}-alphos/${build-type}/alph-kernel

# note: These do NOT include the file extension
# that is provided below by each target (eg. the iso file is '${image-path}.iso: ...')
image-name := alphos-${arch}
image-path := target/${image-name}

.PHONY: all
all: hdd-img cdrom

# TODO: Cargo integration
${kernel-path}:
	@echo 'File "$@" not found.'
	@echo 'For this repo at this time, make is only used to generate the disk image.'
	@echo 'You likely need to build the kernel with Cargo first.'
	@echo 'For a default build for ${arch}, run `cargo build $$(./a ${arch})`'
	@echo "If you have already built the kernel, provide its path by passing the 'kernel-path' argument to make."
	@exit 1

# TODO: better structure for Makefile?
# Blatantly copied from https://wiki.osdev.org/Limine_Bare_Bones
hdd-size := 64
hdd-heads := 64
hdd-sectors-per-track := 32
hdd-cyl-sectors := $(shell echo "$$(( ${hdd-heads} * ${hdd-sectors-per-track} ))" )
hdd-part-start := ${hdd-cyl-sectors}
hdd-part-sectors := $(shell echo "$$(( (${hdd-size}-2) * ${hdd-cyl-sectors} ))" ) 
hdd-part-end := $(shell echo "$$(( ${hdd-part-start} + ${hdd-part-sectors} - 1 ))" )
hdd-part-offset := $(shell echo "$$(( ${hdd-part-start} * 512 ))" )
.PHONY: hdd-img
hdd-img: ${image-path}.img
${image-path}.img: ${kernel-path} ${limine-conf}
	@echo "[Building hdd-img $@...]"
	if [ -e "$@" ]; then rm "$@"; fi
	dd if=/dev/zero bs=1024k count=0 seek=${hdd-size} of=$@
	sgdisk $@ -n 1:${hdd-part-start}:${hdd-part-end} -t 1:ef00 -m 1
	${limine-dir}/limine bios-install $@
	mformat -i $@@@${hdd-part-offset} -T ${hdd-part-sectors} -h ${hdd-heads} -s ${hdd-sectors-per-track} ::
	mmd -i $@@@${hdd-part-offset} ::/EFI ::/EFI/BOOT ::/boot ::/boot/limine
	mcopy -i $@@@${hdd-part-offset} ${kernel-path} ::/boot
	mcopy -i $@@@${hdd-part-offset} ${limine-conf} ${limine-dir}/limine-bios.sys ::/boot/limine
	mcopy -i $@@@${hdd-part-offset} ${limine-dir}/BOOTX64.EFI \
		${limine-dir}/BOOTIA32.EFI ::/EFI/BOOT
	@echo "[Finished building hdd-img $@]"
	@echo

.PHONY: cdrom
cdrom: ${image-path}.iso
${image-path}.iso: ${kernel-path} ${limine-conf}
	@echo "[Building cdrom $@...]"
	mkdir -p $@.d/boot/
	cp -v ${kernel-path} $@.d/boot/
	mkdir -p $@.d/boot/limine/
	cp -v ${limine-conf} ${limine-dir}/limine-bios.sys \
		${limine-dir}/limine-bios-cd.bin \
		${limine-dir}/limine-uefi-cd.bin \
		$@.d/boot/limine/
	mkdir -p $@.d/EFI/BOOT/
	cp -v ${limine-dir}/BOOTX64.EFI $@.d/EFI/BOOT/
	cp -v ${limine-dir}/BOOTIA32.EFI $@.d/EFI/BOOT/
	xorriso -as mkisofs -R -r -J -b boot/limine/limine-bios-cd.bin \
		-no-emul-boot -boot-load-size 4 -boot-info-table -hfsplus \
		-apm-block-size 2048 --efi-boot boot/limine/limine-uefi-cd.bin \
		-efi-boot-part --efi-boot-image --protective-msdos-label \
		$@.d -o $@
	@echo "[Finished building cdrom $@]"
	@echo
