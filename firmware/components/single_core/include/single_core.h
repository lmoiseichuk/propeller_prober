/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * single_core: what esp-idf-hal needs from FreeRTOS on a single-core ESP32-P4.
 *
 * esp-idf-hal (0.47 and 0.48) takes the ESP32-P4 for a dual-core chip: its interrupt-safe
 * critical section calls xPortEnterCriticalTimeout and vPortExitCriticalMultiCore, which only
 * FreeRTOS's dual-core port has. This firmware runs the P4 on one core (sdkconfig.defaults,
 * CONFIG_FREERTOS_UNICORE): this header declares the two for esp-idf-sys's bindings
 * (Cargo.toml, bindings_header), and single_core.c defines them on the single-core port's own
 * critical section. In a dual-core build both are empty.
 */
#pragma once

#include "sdkconfig.h"

#if CONFIG_FREERTOS_UNICORE
#include "freertos/FreeRTOS.h"

/* The dual-core port's critical section entry: here interrupts off and the nesting counted,
 * the lock and the timeout unused, as one core has no other to wait for. */
BaseType_t xPortEnterCriticalTimeout(portMUX_TYPE *mux, BaseType_t timeout);

/* Its exit. */
void vPortExitCriticalMultiCore(portMUX_TYPE *mux);
#endif
