/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * tower_i2c: the tower's I2C bus, the P4's controller 1 on the QMI8658C and the SDP810, driven at
 * the controller's registers by the tower's thread alone. Why ESP-IDF's master driver is not used
 * here is src/drivers/tower_bus.rs's, "Its own transfers": in short, it takes about thirty-six
 * critical sections and two task switches for each transfer, and on two cores each critical
 * section also takes a spinlock, the likely cause of the vibration samples firmware 0.7.0 lost on
 * two cores, still to be confirmed on the board.
 *
 * **One transfer, one interrupt, one notification.** A transfer is written into the controller
 * whole -- its bytes into the TX FIFO, its commands into the eight command registers -- and
 * started; the calling task then blocks on its FreeRTOS task notification. The controller's one
 * interrupt at the transfer's end (its STOP done, or a failure) reads which it was, turns the
 * interrupt off, and wakes that task, which reads the bytes from the RX FIFO itself. No lock, no
 * queue and no semaphore: one task owns the bus, so nothing else ever touches the controller, and
 * the interrupt touches only its status and enable registers and this file's `events`.
 *
 * **What is ESP-IDF's, step for step.** Everything else mirrors ESP-IDF v5.5.5's master driver
 * (components/esp_driver_i2c: i2c_common.c and i2c_master.c), through the same HAL calls
 * (hal/i2c_hal.h, hal/i2c_ll.h): the controller's clocks, its reset and the shared clock
 * registers taken under PERIPH_RCC_ATOMIC; the pins, open-drain with the P4's pull-ups; the
 * crystal as the source clock; the master's settings, the timing and the stretch limit; a
 * transfer's commands (RSTART, WRITE with its acknowledge checked, RSTART, WRITE of the read
 * address, READ acknowledged, READ of the last byte not acknowledged, STOP); after a missing
 * acknowledge, the wait for the STOP the controller sends itself; after any failure, the state
 * machine reset; before a transfer that follows a timeout, or that finds the bus busy, the state
 * machine reset and nine clocks on SCL. One thing ESP-IDF does each transfer is done at the start
 * and after each reset only: the bus's timing, which no other code changes, as each part on this
 * bus runs at the same speed. And it prints nothing, where ESP-IDF's driver printed a line for a
 * hardware timeout.
 *
 * **On the core of the task that starts it.** esp_intr_alloc() allocates the interrupt on the
 * calling core, so the bus is started by the tower's thread itself, pinned to core 1, the
 * measurement's; that thread then makes every transfer, and the interrupt that ends each one
 * wakes it on its own core (src/drivers/bus.rs, "Made on its owner's thread"). The interrupt is
 * the controller's own, not shared, at a low or medium level. Its handler and a successful
 * transfer's code are in IRAM, as FreeRTOS's are: fetched from internal RAM, never from the flash
 * through the L2 cache that the flash and PSRAM share; only the start, the handling of a failed
 * transfer -- the state machine's reset, and the clearing of the bus -- and the measurement below
 * run from flash.
 *
 * **What a critical section costs**, measured: tower_i2c_critical_section_costs() times one
 * FreeRTOS critical section, as ESP-IDF's master driver takes them, and the interrupt mask alone
 * that is all of one on one core, on the calling core. Its numbers are the board's evidence for
 * the cause above (src/drivers/tower_bus.rs, "How to read it on the board"); the transfers do not
 * use it.
 */
#include "tower_i2c.h"

#include <stdbool.h>
#include <string.h>

#include "driver/gpio.h"
#include "esp_attr.h"
#include "esp_bit_defs.h"
#include "esp_clk_tree.h"
#include "esp_cpu.h"
#include "esp_intr_alloc.h"
#include "esp_private/esp_clk.h"
#include "esp_private/esp_gpio_reserve.h"
#include "esp_private/gpio.h"
#include "esp_private/periph_ctrl.h"
#include "esp_rom_gpio.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "hal/i2c_hal.h"
#include "hal/i2c_ll.h"
#include "soc/gpio_pins.h"
#include "soc/i2c_periph.h"
#include "soc/io_mux_reg.h"
#include "soc/soc_caps.h"

/* The header's limits, held to the controller: the address byte, the bytes written and the read
 * address fill the 32-byte FIFO at most; a read of up to the FIFO's length less 2 is taken whole
 * after the transfer, as ESP-IDF's driver takes it (i2c_master.c, I2C_STATUS_READ_ALL). */
_Static_assert(TOWER_I2C_WRITE_MOST + 2 <= SOC_I2C_FIFO_LEN, "a write and two addresses fill the FIFO at most");
_Static_assert(TOWER_I2C_READ_MOST <= SOC_I2C_FIFO_LEN - 2, "a read is taken from the FIFO whole");

/* A transfer's commands: at most 7 (RSTART, WRITE, RSTART, WRITE, READ, READ, STOP) of the
 * controller's 8 registers. */
#define COMMANDS_MOST 7
_Static_assert(COMMANDS_MOST <= SOC_I2C_CMD_REG_NUM, "a transfer's commands fit the controller's registers");

/* The source clock: the 40 MHz crystal, ESP-IDF's default for the P4's I2C. */
#define SOURCE_CLOCK I2C_CLK_SRC_DEFAULT

/* How long the controller's clearing of the bus may take, as ESP-IDF's (i2c_master.c,
 * I2C_CLR_BUS_TIMEOUT_MS). */
#define CLEAR_MS 50

/* The interrupt's events that end a transfer, each a bit of the controller's status. */
#define ENDING_EVENTS I2C_LL_MASTER_EVENT_INTR

/* The bus: the controller's registers, NULL while the bus is not started, and what the start
 * set. `events` is written by the interrupt alone, read by the owner alone, on one core. */
typedef struct {
    i2c_dev_t *hw;
    int port;
    int sda_gpio;
    int scl_gpio;
    uint32_t source_hz;
    uint32_t frequency_hz;
    uint32_t stretch_limit_us;
    TickType_t transfer_ticks;
    intr_handle_t interrupt;
    TaskHandle_t owner;
    volatile uint32_t events;
    /* The last transfer ended in a timeout: the state machine reset and the bus clocked free
     * before the next, as ESP-IDF's status I2C_STATUS_TIMEOUT asks. */
    bool timed_out;
} bus_t;

static bus_t s_bus;

/* **The transfer's end**: which events the controller raised, the interrupt turned off, the owner
 * woken. The status read is the enabled events only, as ESP-IDF's handler reads it. */
static void IRAM_ATTR transfer_ended(void *argument)
{
    bus_t *bus = (bus_t *)argument;
    uint32_t events = 0;
    i2c_ll_get_intr_mask(bus->hw, &events);
    if (events == 0) {
        return;
    }
    i2c_ll_disable_intr_mask(bus->hw, ENDING_EVENTS);
    i2c_ll_clear_intr_mask(bus->hw, events);
    bus->events = events;
    BaseType_t woken = pdFALSE;
    vTaskNotifyGiveFromISR(bus->owner, &woken);
    if (woken == pdTRUE) {
        portYIELD_FROM_ISR();
    }
}

/* One pin of the bus, as ESP-IDF's i2c_common.c sets it (s_hp_i2c_pins_config): released high,
 * input and open-drain output, the P4's pull-up on, the GPIO matrix carrying the controller's
 * signal out and back. */
static esp_err_t pin_config(int pin, uint8_t out_signal, uint8_t in_signal)
{
    esp_err_t error = gpio_set_level(pin, 1);
    if (error != ESP_OK) {
        return error;
    }
    gpio_input_enable(pin);
    gpio_od_enable(pin);
    gpio_pullup_en(pin);
    gpio_pulldown_dis(pin);
    gpio_func_sel(pin, PIN_FUNC_GPIO);
    esp_rom_gpio_connect_out_signal(pin, out_signal, false, false);
    esp_rom_gpio_connect_in_signal(pin, in_signal, false);
    return ESP_OK;
}

/* **The bus's timing**, as ESP-IDF's driver sets it before every transfer (i2c_master.c,
 * s_i2c_transaction_start): the clock's divider and periods, in a clock register the controllers
 * share, no fractional divider; then the stretch limit. Set here at the start and again after
 * each reset of the state machine, which ESP-IDF's driver leaves to its next transfer's setting:
 * nothing else changes it. */
static void set_timing(void)
{
    i2c_hal_context_t hal = {.dev = s_bus.hw};
    PERIPH_RCC_ATOMIC() {
        i2c_hal_set_bus_timing(&hal, s_bus.frequency_hz, SOURCE_CLOCK, s_bus.source_hz);
        i2c_ll_master_set_fractional_divider(hal.dev, 0, 0);
    }
    i2c_hal_master_set_scl_timeout_val(&hal, s_bus.stretch_limit_us, s_bus.source_hz);
    i2c_ll_update(hal.dev);
}

/* **The state machine reset**, and with `clear_bus` nine clocks on SCL from the controller, its
 * end waited for, as ESP-IDF's s_i2c_hw_fsm_reset and s_i2c_master_clear_bus do on a P4; then the
 * timing set again. */
static esp_err_t reset(bool clear_bus)
{
    i2c_dev_t *hw = s_bus.hw;
    i2c_ll_master_fsm_rst(hw);
    esp_err_t result = ESP_OK;
    if (clear_bus) {
        i2c_ll_master_clr_bus(hw, I2C_LL_RESET_SLV_SCL_PULSE_NUM_DEFAULT, true);
        TickType_t started = xTaskGetTickCount();
        /* True while the clocks are still going. */
        while (i2c_ll_master_is_bus_clear_done(hw)) {
            if (xTaskGetTickCount() - started > pdMS_TO_TICKS(CLEAR_MS)) {
                i2c_ll_master_clr_bus(hw, 0, false);
                result = ESP_ERR_INVALID_STATE;
                break;
            }
        }
        i2c_ll_update(hw);
    }
    set_timing();
    return result;
}

esp_err_t tower_i2c_start(int port, int sda_gpio, int scl_gpio, uint32_t frequency_hz,
                          uint32_t stretch_limit_us, uint8_t glitch_cycles, uint32_t transfer_ms)
{
    if (s_bus.hw != NULL) {
        return ESP_ERR_INVALID_STATE;
    }
    if (port < 0 || port >= (int)SOC_HP_I2C_NUM || !GPIO_IS_VALID_OUTPUT_GPIO(sda_gpio) ||
        !GPIO_IS_VALID_OUTPUT_GPIO(scl_gpio) || sda_gpio == scl_gpio || frequency_hz == 0) {
        return ESP_ERR_INVALID_ARG;
    }
    /* At least 2 ticks: at the 1 kHz tick a wait of one can end at once. */
    TickType_t transfer_ticks = pdMS_TO_TICKS(transfer_ms);
    if (transfer_ticks < 2) {
        return ESP_ERR_INVALID_ARG;
    }
    uint32_t source_hz = 0;
    esp_err_t error = esp_clk_tree_src_get_freq_hz((soc_module_clk_t)SOURCE_CLOCK,
                                                   ESP_CLK_TREE_SRC_FREQ_PRECISION_APPROX, &source_hz);
    if (error != ESP_OK) {
        return error;
    }

    /* The controller's bus clock on and the controller reset, then its own clock on, which sets
     * the HAL's register pointer (i2c_common.c, s_i2c_bus_handle_acquire). */
    i2c_hal_context_t hal = {.dev = NULL};
    PERIPH_RCC_ATOMIC() {
        i2c_ll_enable_bus_clock(port, true);
        i2c_ll_reset_register(port);
    }
    PERIPH_RCC_ATOMIC() {
        i2c_hal_init(&hal, port);
    }
    s_bus.hw = hal.dev;
    s_bus.port = port;
    s_bus.sda_gpio = sda_gpio;
    s_bus.scl_gpio = scl_gpio;
    s_bus.source_hz = source_hz;
    s_bus.frequency_hz = frequency_hz;
    s_bus.transfer_ticks = transfer_ticks;
    s_bus.events = 0;
    s_bus.timed_out = false;

    /* The pins, reserved as ESP-IDF's driver reserves them (i2c_common.c, s_hp_i2c_pins_config). */
    esp_gpio_reserve(BIT64(sda_gpio) | BIT64(scl_gpio));
    error = pin_config(sda_gpio, i2c_periph_signal[port].sda_out_sig, i2c_periph_signal[port].sda_in_sig);
    if (error == ESP_OK) {
        error = pin_config(scl_gpio, i2c_periph_signal[port].scl_out_sig, i2c_periph_signal[port].scl_in_sig);
    }
    if (error != ESP_OK) {
        tower_i2c_stop();
        return error;
    }

    /* The master's settings, then the source clock (i2c_master.c, i2c_param_master_config and
     * i2c_new_master_bus), the glitch filter, and the timing, its stretch limit clamped to the
     * longest the controller counts, as ESP-IDF's s_i2c_timeout_range_check clamps it. */
    i2c_hal_master_init(&hal);
    i2c_ll_update(hal.dev);
    PERIPH_RCC_ATOMIC() {
        i2c_ll_set_source_clk(hal.dev, SOURCE_CLOCK);
    }
    i2c_ll_master_set_filter(hal.dev, glitch_cycles);
    uint32_t longest_stretch_us = (uint32_t)((I2C_LL_MAX_TIMEOUT_PERIOD * 1000000ULL) / source_hz);
    s_bus.stretch_limit_us = (stretch_limit_us > longest_stretch_us) ? longest_stretch_us : stretch_limit_us;
    set_timing();

    /* Every interrupt off and cleared; then the handler, on this task's core. */
    i2c_ll_disable_intr_mask(hal.dev, I2C_LL_INTR_MASK);
    i2c_ll_clear_intr_mask(hal.dev, I2C_LL_INTR_MASK);
    s_bus.owner = xTaskGetCurrentTaskHandle();
    error = esp_intr_alloc(i2c_periph_signal[port].irq, ESP_INTR_FLAG_LOWMED, transfer_ended, &s_bus,
                           &s_bus.interrupt);
    if (error != ESP_OK) {
        tower_i2c_stop();
        return error;
    }
    return ESP_OK;
}

void tower_i2c_stop(void)
{
    i2c_dev_t *hw = s_bus.hw;
    if (hw == NULL) {
        return;
    }
    i2c_ll_disable_intr_mask(hw, I2C_LL_INTR_MASK);
    if (s_bus.interrupt != NULL) {
        esp_intr_free(s_bus.interrupt);
    }
    /* The pins let go as ESP-IDF's driver lets them go (i2c_common.c, i2c_common_deinit_pins). */
    int pins[2] = {s_bus.sda_gpio, s_bus.scl_gpio};
    uint8_t in_signals[2] = {i2c_periph_signal[s_bus.port].sda_in_sig, i2c_periph_signal[s_bus.port].scl_in_sig};
    esp_gpio_revoke(BIT64(pins[0]) | BIT64(pins[1]));
    for (int index = 0; index < 2; index++) {
        gpio_od_disable(pins[index]);
        gpio_output_disable(pins[index]);
        esp_rom_gpio_connect_in_signal(GPIO_MATRIX_CONST_ZERO_INPUT, in_signals[index], false);
    }
    /* The controller's clock off, then its bus clock (i2c_common.c, i2c_release_bus_handle). */
    i2c_hal_context_t hal = {.dev = hw};
    PERIPH_RCC_ATOMIC() {
        i2c_hal_deinit(&hal);
    }
    PERIPH_RCC_ATOMIC() {
        i2c_ll_enable_bus_clock(s_bus.port, false);
    }
    memset(&s_bus, 0, sizeof(s_bus));
}

/* **Waits for the transfer's end**, at most the transfer's ticks: the events the interrupt
 * read, or 0 for none in time. A notification left from an earlier transfer -- one whose end came
 * while its owner had not yet blocked -- wakes the wait once with no event, and it waits on. */
static uint32_t IRAM_ATTR wait_for_end(void)
{
    TickType_t started = xTaskGetTickCount();
    uint32_t events = s_bus.events;
    while (events == 0) {
        TickType_t waited = xTaskGetTickCount() - started;
        if (waited >= s_bus.transfer_ticks) {
            break;
        }
        ulTaskNotifyTake(pdTRUE, s_bus.transfer_ticks - waited);
        events = s_bus.events;
    }
    return events;
}

esp_err_t IRAM_ATTR tower_i2c_transfer(uint8_t address, const uint8_t *write, size_t write_length,
                                       uint8_t *read, size_t read_length)
{
    i2c_dev_t *hw = s_bus.hw;
    if (hw == NULL || xTaskGetCurrentTaskHandle() != s_bus.owner) {
        return ESP_ERR_INVALID_STATE;
    }
    if (address > 0x7F || (write_length == 0 && read_length == 0) || (write_length > 0 && write == NULL) ||
        (read_length > 0 && read == NULL)) {
        return ESP_ERR_INVALID_ARG;
    }
    if (write_length > TOWER_I2C_WRITE_MOST || read_length > TOWER_I2C_READ_MOST) {
        return ESP_ERR_INVALID_SIZE;
    }
    /* After a timeout, or with the bus still busy, the state machine reset and the bus clocked
     * free first (i2c_master.c, s_i2c_transaction_start). */
    if (s_bus.timed_out || i2c_ll_is_bus_busy(hw)) {
        esp_err_t freed = reset(true);
        if (freed != ESP_OK) {
            return freed;
        }
        s_bus.timed_out = false;
    }

    /* The FIFO's bytes and the commands, as ESP-IDF's driver writes them for a transmit, a
     * receive and a transmit-receive (i2c_master.c): the read's first bytes acknowledged, its
     * last not, which tells the part the read is over. */
    uint8_t fifo[SOC_I2C_FIFO_LEN];
    size_t filled = 0;
    i2c_ll_hw_cmd_t commands[COMMANDS_MOST];
    int count = 0;
    if (write_length > 0) {
        fifo[filled++] = (uint8_t)(address << 1);
        memcpy(&fifo[filled], write, write_length);
        filled += write_length;
        commands[count++] = (i2c_ll_hw_cmd_t){.op_code = I2C_LL_CMD_RESTART};
        commands[count++] = (i2c_ll_hw_cmd_t){.op_code = I2C_LL_CMD_WRITE, .ack_en = 1, .byte_num = (uint32_t)(1 + write_length)};
    }
    if (read_length > 0) {
        fifo[filled++] = (uint8_t)((address << 1) | 1);
        commands[count++] = (i2c_ll_hw_cmd_t){.op_code = I2C_LL_CMD_RESTART};
        commands[count++] = (i2c_ll_hw_cmd_t){.op_code = I2C_LL_CMD_WRITE, .ack_en = 1, .byte_num = 1};
        if (read_length > 1) {
            commands[count++] = (i2c_ll_hw_cmd_t){.op_code = I2C_LL_CMD_READ, .ack_val = 0, .byte_num = (uint32_t)(read_length - 1)};
        }
        commands[count++] = (i2c_ll_hw_cmd_t){.op_code = I2C_LL_CMD_READ, .ack_val = 1, .byte_num = 1};
    }
    commands[count++] = (i2c_ll_hw_cmd_t){.op_code = I2C_LL_CMD_STOP};

    i2c_ll_txfifo_rst(hw);
    i2c_ll_rxfifo_rst(hw);
    i2c_ll_write_txfifo(hw, fifo, (uint8_t)filled);
    for (int index = 0; index < count; index++) {
        i2c_ll_master_write_cmd_reg(hw, commands[index], index);
    }
    /* The events of an earlier transfer cleared before the interrupt is turned on, so that only
     * this one's end raises it. */
    s_bus.events = 0;
    i2c_ll_clear_intr_mask(hw, ENDING_EVENTS);
    i2c_ll_enable_intr_mask(hw, ENDING_EVENTS);
    i2c_ll_update(hw);
    i2c_ll_start_trans(hw);

    uint32_t events = wait_for_end();
    /* Off whether the interrupt came or not: with none in time, no late one is to wake the next
     * transfer's wait. */
    i2c_ll_disable_intr_mask(hw, ENDING_EVENTS);

    esp_err_t result = ESP_ERR_INVALID_STATE;
    if (events & I2C_LL_INTR_NACK) {
        /* No acknowledge: the controller ends the transfer with a STOP itself, waited for here,
         * as ESP-IDF's driver waits; a bus still busy after the transfer's time is a timeout. */
        TickType_t started = xTaskGetTickCount();
        while (i2c_ll_is_bus_busy(hw)) {
            if (xTaskGetTickCount() - started > s_bus.transfer_ticks) {
                s_bus.timed_out = true;
                break;
            }
        }
    } else if (events & (I2C_LL_INTR_TIMEOUT | I2C_LL_INTR_ARBITRATION)) {
        s_bus.timed_out = true;
    } else if (events & I2C_LL_INTR_MST_COMPLETE) {
        uint32_t received = 0;
        i2c_ll_get_rxfifo_cnt(hw, &received);
        if (received >= read_length) {
            i2c_ll_read_rxfifo(hw, read, (uint8_t)read_length);
            result = ESP_OK;
        }
    } else if (events == 0) {
        /* No end in the transfer's time. */
        s_bus.timed_out = true;
    }
    if (result != ESP_OK) {
        /* After every failed transfer, as ESP-IDF's driver (s_i2c_synchronous_transaction). */
        reset(false);
    }
    return result;
}

esp_err_t tower_i2c_recover(void)
{
    if (s_bus.hw == NULL || xTaskGetCurrentTaskHandle() != s_bus.owner) {
        return ESP_ERR_INVALID_STATE;
    }
    esp_err_t result = reset(true);
    if (result == ESP_OK) {
        s_bus.timed_out = false;
    }
    return result;
}

/* The measurement's rounds, and the pairs each round enters and leaves, as ESP-IDF's own benchmark
 * of its spinlocks counts them (components/freertos/test_apps/freertos/port/test_spinlocks.c):
 * the least round is kept, so that an interrupt that lands in a round does not count. */
#define COST_ROUNDS 8
#define COST_PAIRS 64

/* `cycles` of the CPU's clock, spent on COST_PAIRS pairs, as ns a pair. */
static uint32_t pair_ns(uint32_t cycles, uint32_t cpu_hz)
{
    return (uint32_t)(((uint64_t)cycles * 1000000000ULL) / ((uint64_t)cpu_hz * COST_PAIRS));
}

void tower_i2c_critical_section_costs(uint32_t *critical_section_ns, uint32_t *interrupt_mask_ns)
{
    /* A spinlock of the measurement's own, which no other code takes: each entry finds it free,
     * as the master driver's mostly do. */
    static portMUX_TYPE lock = portMUX_INITIALIZER_UNLOCKED;
    uint32_t least_critical = UINT32_MAX;
    uint32_t least_mask = UINT32_MAX;
    for (int round = 0; round < COST_ROUNDS; round++) {
        /* The cycle counter's difference is right across its wrap, as unsigned arithmetic is
         * modulo 2^32. */
        uint32_t started = esp_cpu_get_cycle_count();
        for (int pair = 0; pair < COST_PAIRS; pair++) {
            portENTER_CRITICAL(&lock);
            portEXIT_CRITICAL(&lock);
        }
        uint32_t cycles = esp_cpu_get_cycle_count() - started;
        if (cycles < least_critical) {
            least_critical = cycles;
        }
        /* What a critical section is on one core (FreeRTOS's port.c, vPortEnterCritical and
         * vPortExitCritical), but for its nesting count. */
        started = esp_cpu_get_cycle_count();
        for (int pair = 0; pair < COST_PAIRS; pair++) {
            UBaseType_t level = portSET_INTERRUPT_MASK_FROM_ISR();
            portCLEAR_INTERRUPT_MASK_FROM_ISR(level);
        }
        cycles = esp_cpu_get_cycle_count() - started;
        if (cycles < least_mask) {
            least_mask = cycles;
        }
    }
    uint32_t cpu_hz = (uint32_t)esp_clk_cpu_freq();
    *critical_section_ns = pair_ns(least_critical, cpu_hz);
    *interrupt_mask_ns = pair_ns(least_mask, cpu_hz);
}
