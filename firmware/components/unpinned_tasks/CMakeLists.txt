# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
#
# unpinned_tasks: every FreeRTOS task created for no core in particular made for core 0, the
# system's (unpinned_tasks.c). WHOLE_ARCHIVE: only the renamed calls reach it.
idf_component_register(SRCS "unpinned_tasks.c"
                       PRIV_REQUIRES freertos
                       WHOLE_ARCHIVE)
target_link_libraries(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=xTaskCreatePinnedToCore")
target_link_libraries(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=xTaskCreatePinnedToCoreWithCaps")
