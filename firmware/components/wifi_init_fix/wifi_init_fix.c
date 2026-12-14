/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * wifi_init_fix: the Wi-Fi task's stack size in esp_wifi_init's configuration, when its caller
 * left it at 0.
 *
 * esp-idf-svc 0.53 builds wifi_init_config_t field by field, from ESP-IDF's macros, and lets
 * `..Default::default()` fill the rest: `wifi_task_stack_size`, a field ESP-IDF 5.5 added, stays
 * 0. On a chip with its own radio nothing reads it; ESP-Hosted 3.x forwards it to the C6, whose
 * esp_wifi_init then cannot create its task and answers ESP_ERR_NO_MEM. Every esp_wifi_init
 * comes here first (the linker's --wrap, CMakeLists.txt) and goes on with ESP-IDF's default size
 * in place of a 0.
 */
#include "esp_wifi.h"

esp_err_t __real_esp_wifi_init(const wifi_init_config_t *config);

esp_err_t __wrap_esp_wifi_init(const wifi_init_config_t *config)
{
    if (config != NULL && config->wifi_task_stack_size == 0) {
        wifi_init_config_t filled = *config;
        filled.wifi_task_stack_size = WIFI_TASK_STACK_SIZE;
        return __real_esp_wifi_init(&filled);
    }
    return __real_esp_wifi_init(config);
}
