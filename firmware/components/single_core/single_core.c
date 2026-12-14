/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * single_core: the two dual-core FreeRTOS functions esp-idf-hal calls on an ESP32-P4, for a
 * single-core build. See include/single_core.h.
 */
#include "esp_attr.h"
#include "single_core.h"

#if CONFIG_FREERTOS_UNICORE
/* In IRAM: esp-idf-hal places its critical section there too, for interrupts that run with
 * the flash cache off. */
BaseType_t IRAM_ATTR xPortEnterCriticalTimeout(portMUX_TYPE *mux, BaseType_t timeout)
{
    (void)mux;
    (void)timeout;
    vPortEnterCritical();
    return pdPASS;
}

void IRAM_ATTR vPortExitCriticalMultiCore(portMUX_TYPE *mux)
{
    (void)mux;
    vPortExitCritical();
}
#endif
