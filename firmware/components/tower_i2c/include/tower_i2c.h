/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * tower_i2c: the tower's I2C bus, driven at the controller's registers by the one task that uses
 * it, each transfer one interrupt and one task notification. See tower_i2c.c; its Rust face is
 * src/drivers/tower_bus.rs.
 */
#pragma once

#include <stddef.h>
#include <stdint.h>

#include "esp_err.h"

#ifdef __cplusplus
extern "C" {
#endif

/* The most bytes one transfer writes, and reads: the controller's FIFO holds 32, which carry the
 * address byte and the bytes written, and before a read the address again; a read is taken from
 * it whole once the transfer has ended. */
#define TOWER_I2C_WRITE_MOST 30
#define TOWER_I2C_READ_MOST 30

/* Starts the bus on HP I2C controller `port`, SDA and SCL on the two GPIOs, open-drain with the
 * P4's own pull-ups, at `frequency_hz` from the 40 MHz crystal, a part's clock stretch failing the
 * transfer past `stretch_limit_us`, pulses on the lines shorter than `glitch_cycles` of that clock
 * ignored, and a transfer given up after `transfer_ms`. The calling task is the bus's own from now
 * on: the interrupt is allocated on its core, and it alone may call tower_i2c_transfer() and
 * tower_i2c_recover(). ESP_ERR_INVALID_STATE when the bus is started already; ESP-IDF's own error
 * when a step fails, and then nothing is left started. */
esp_err_t tower_i2c_start(int port, int sda_gpio, int scl_gpio, uint32_t frequency_hz,
                          uint32_t stretch_limit_us, uint8_t glitch_cycles, uint32_t transfer_ms);

/* Gives the controller, its interrupt and its pins back. */
void tower_i2c_stop(void);

/* One transfer to the part at the 7-bit `address`: the `write_length` bytes of `write`, if any,
 * then, after a repeated START, `read_length` bytes into `read`, if any; one START before the
 * first part, one STOP after the last. Waits for its end, the calling task blocked meanwhile.
 * ESP_OK, `read` filled; ESP_ERR_INVALID_STATE for a transfer that failed on the bus, whatever
 * the cause -- no acknowledge, a clock held past the stretch limit, a lost arbitration, no end
 * in time -- as ESP-IDF's master driver answers; ESP_ERR_INVALID_ARG or ESP_ERR_INVALID_SIZE
 * for a transfer it cannot make, the bus untouched. */
esp_err_t tower_i2c_transfer(uint8_t address, const uint8_t *write, size_t write_length,
                             uint8_t *read, size_t read_length);

/* The controller's state machine reset and nine clocks sent on SCL, which frees a part holding
 * SDA low. ESP_ERR_INVALID_STATE when the clocks did not end in time. */
esp_err_t tower_i2c_recover(void);

/* **What a critical section costs on the calling core**, each entered and left, in ns: FreeRTOS's
 * portENTER_CRITICAL and portEXIT_CRITICAL on a spinlock that nothing else takes, as ESP-IDF's
 * master driver takes them; and the interrupt threshold raised and restored alone, which is all a
 * critical section does on one core but count its nesting. Each the least of a few rounds, well
 * under a millisecond in all. Needs no started bus; any task may call it. */
void tower_i2c_critical_section_costs(uint32_t *critical_section_ns, uint32_t *interrupt_mask_ns);

#ifdef __cplusplus
}
#endif
