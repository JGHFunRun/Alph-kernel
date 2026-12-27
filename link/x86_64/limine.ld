OUTPUT_FORMAT(elf64-x86-64)

ENTRY(_start)

PHDRS {
	limine_requests PT_LOAD FLAGS(0x06); /* rw- */
	text PT_LOAD FLAGS(0x05); /* r-x */
	rodata PT_LOAD; /* r-- */
	data PT_LOAD; /* rw- */
}

SECTIONS {
	/* Linking as a higher-half kernel */
	/*    |---:---:---:--- */
	. = 0xFFFFFFFF80000000;
	.limine_requests : {
		KEEP(*(.limine_requests_start))
		KEEP(*(.limine_requests))
		KEEP(*(.limine_requests_end))
	} :limine_requests

	. = ALIGN(CONSTANT(MAXPAGESIZE));

	.text : {
		*(.text .text.*)
	} :text

	. = ALIGN(CONSTANT(MAXPAGESIZE));

	.rodata : {
		*(.rodata .rodata.*)
	} :rodata

	.note.gnu.build-id : {
		*(.note.gnu.build-id)
	} :rodata

	. = ALIGN(CONSTANT(MAXPAGESIZE));

	.data : {
		*(.data .data.*)
	} :data

	.bss : {
		*(.bss .bss.*)
	} :data

	/DISCARD/ : {
		*(.eh_frame*)
		*(.note .note.*)
	}
}
