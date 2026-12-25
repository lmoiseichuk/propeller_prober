# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
#
# heap_regions: ESP-IDF's heap regions one by one, for the `memory` command (src/memory.rs).
# WHOLE_ARCHIVE: only Rust code calls it.
idf_component_register(SRCS "heap_regions.c"
                       INCLUDE_DIRS "include"
                       PRIV_REQUIRES heap freertos esp_timer
                       WHOLE_ARCHIVE)

# heap_private.h, which declares the list of regions and their type, lies in the heap
# component's own folder, on no include path but its own: added here, for this file alone.
idf_component_get_property(heap_folder heap COMPONENT_DIR)
target_include_directories(${COMPONENT_LIB} PRIVATE "${heap_folder}")

# The heap component compiles that header with MULTI_HEAP_FREERTOS whenever FreeRTOS is in the
# build (its own CMakeLists.txt, a PRIVATE option of its target), which makes each region's lock
# FreeRTOS's spinlock (multi_heap_platform.h): the lock's size places the fields after it, the
# region's handle and the list's link. In ESP-IDF v5.5.5 the lock has no type at all without the
# option, so that a mismatch fails to compile; a later ESP-IDF could give it another type, and
# this file must still read the structure with the very layout the heap wrote it with. So the
# option is copied from the heap's own target, which ESP-IDF has processed by now, as a
# component's requirements come before it, and a heap target without it, one of a later ESP-IDF
# that renamed or dropped it among them, fails this build rather than have the structure misread.
idf_component_get_property(heap_target heap COMPONENT_LIB)
get_target_property(heap_options ${heap_target} COMPILE_OPTIONS)
if("-DMULTI_HEAP_FREERTOS" IN_LIST heap_options)
    target_compile_options(${COMPONENT_LIB} PRIVATE "-DMULTI_HEAP_FREERTOS")
else()
    message(FATAL_ERROR "heap_regions: the heap component's target has no -DMULTI_HEAP_FREERTOS "
                        "(its options: ${heap_options}), so heap_t's layout there is not known "
                        "here: read heap_regions.c's notes before building it again")
endif()
