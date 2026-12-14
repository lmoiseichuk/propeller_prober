# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
#
# wifi_init_fix: esp_wifi_init's configuration given the Wi-Fi task's stack size when its caller
# left it at 0 (wifi_init_fix.c). WHOLE_ARCHIVE: only the renamed call reaches it.
idf_component_register(SRCS "wifi_init_fix.c"
                       PRIV_REQUIRES esp_wifi
                       WHOLE_ARCHIVE)
target_link_libraries(${COMPONENT_LIB} INTERFACE "-Wl,--wrap=esp_wifi_init")
