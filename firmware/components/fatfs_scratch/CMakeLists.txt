# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
#
# fatfs_scratch: FatFs's own allocations, while one task makes a folder or writes a file, taken
# from PSRAM. The --wrap option sends ESP-IDF's own calls through it.

# WHOLE_ARCHIVE: the image references __wrap_ff_memalloc only once the linker has renamed the
# calls, too late to pull it from a plain archive.
idf_component_register(SRCS "fatfs_scratch.c"
                       INCLUDE_DIRS "include"
                       PRIV_REQUIRES freertos heap
                       WHOLE_ARCHIVE)

# Every call of ff_memalloc, from FatFs and from ESP-IDF's FAT layer, reaches fatfs_scratch.c's
# __wrap_ version first; that one calls the original as __real_.
target_link_libraries(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=ff_memalloc")
