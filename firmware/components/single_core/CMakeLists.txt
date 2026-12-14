# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
#
# single_core: the two dual-core FreeRTOS functions esp-idf-hal calls on an ESP32-P4, for this
# firmware's single-core build. WHOLE_ARCHIVE: only Rust code calls them.
idf_component_register(SRCS "single_core.c"
                       INCLUDE_DIRS "include"
                       PRIV_REQUIRES freertos
                       WHOLE_ARCHIVE)
