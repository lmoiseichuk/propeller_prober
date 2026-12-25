/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * unpinned_tasks: every FreeRTOS task created for no core in particular is made for core 0, the
 * system's (src/main.rs, "Two cores").
 *
 * ESP-IDF's FreeRTOS keeps a task on the core it was created for, or lets it run on either when
 * it was created with tskNO_AFFINITY, and has no call that moves a task once it is made.
 * ESP-Hosted 3.1.0 makes its SDIO and RPC tasks with no core (its port's eh_host_port_task.c:
 * xTaskCreate, or xTaskCreateWithCaps for a stack in PSRAM, as sdkconfig.defaults asks) and has
 * no option for one: at priority 18 they would then run on core 1 whenever core 0 is busy, above
 * every thread there but the DShot line's and the tower's. Every task made for no core comes here
 * first (the linker's --wrap, CMakeLists.txt) and is made for core 0 instead; a task made for a
 * core keeps it. xTaskCreate and xTaskCreateWithCaps are inline functions of ESP-IDF's headers
 * that call these two with tskNO_AFFINITY, so they come here too, from whichever file calls them.
 *
 * The linker's --wrap renames every call to a symbol made from another object file: a call to
 * xTaskCreatePinnedToCore reaches __wrap_xTaskCreatePinnedToCore, and __real_xTaskCreatePinnedToCore
 * is FreeRTOS's own. Calls inside FreeRTOS's tasks.c itself, its idle tasks', are not renamed, and
 * name their cores anyway.
 */
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

/* Core 0, the system's. */
#define SYSTEM_CORE 0

BaseType_t __real_xTaskCreatePinnedToCore(TaskFunction_t code, const char *const name,
                                          const uint32_t stack_bytes, void *const parameters,
                                          UBaseType_t priority, TaskHandle_t *const created,
                                          const BaseType_t core);

BaseType_t __real_xTaskCreatePinnedToCoreWithCaps(TaskFunction_t code, const char *const name,
                                                  const configSTACK_DEPTH_TYPE stack_bytes,
                                                  void *const parameters, UBaseType_t priority,
                                                  TaskHandle_t *const created,
                                                  const BaseType_t core, UBaseType_t caps);

/* The core a task is made for: the one asked for, or core 0 for none. */
static BaseType_t core_for(BaseType_t core)
{
    if (core == tskNO_AFFINITY) {
        return SYSTEM_CORE;
    }
    return core;
}

BaseType_t __wrap_xTaskCreatePinnedToCore(TaskFunction_t code, const char *const name,
                                          const uint32_t stack_bytes, void *const parameters,
                                          UBaseType_t priority, TaskHandle_t *const created,
                                          const BaseType_t core)
{
    return __real_xTaskCreatePinnedToCore(code, name, stack_bytes, parameters, priority, created,
                                          core_for(core));
}

BaseType_t __wrap_xTaskCreatePinnedToCoreWithCaps(TaskFunction_t code, const char *const name,
                                                  const configSTACK_DEPTH_TYPE stack_bytes,
                                                  void *const parameters, UBaseType_t priority,
                                                  TaskHandle_t *const created,
                                                  const BaseType_t core, UBaseType_t caps)
{
    return __real_xTaskCreatePinnedToCoreWithCaps(code, name, stack_bytes, parameters, priority,
                                                  created, core_for(core), caps);
}
