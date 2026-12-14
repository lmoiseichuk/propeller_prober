# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
#
# cache_guard: watches canary cache lines for dirty data lost without a write-back, and can make
# every invalidation write back first. The --wrap options send ESP-IDF's own calls through it.

# WHOLE_ARCHIVE: the image references the __wrap_ functions only once the linker has renamed
# the calls, too late to pull them from a plain archive.
idf_component_register(SRCS "cache_guard.c"
                       INCLUDE_DIRS "include"
                       PRIV_REQUIRES esp_rom hal esp_hw_support esp_mm esp_timer freertos log heap
                       WHOLE_ARCHIVE)

# Every call of these two functions, from any library of the image, reaches cache_guard.c's
# __wrap_ version first; that one calls the original as __real_.
target_link_libraries(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=cache_hal_invalidate_addr")
target_link_libraries(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=esp_cache_suspend_ext_mem_cache")
target_link_libraries(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=cache_hal_writeback_addr")
