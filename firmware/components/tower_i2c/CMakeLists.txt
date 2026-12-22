# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
#
# tower_i2c: the tower's I2C bus driven at the controller's registers, each transfer one interrupt
# and one task notification (tower_i2c.c; src/drivers/tower_bus.rs). WHOLE_ARCHIVE: only Rust code
# calls it.
idf_component_register(SRCS "tower_i2c.c"
                       INCLUDE_DIRS "include"
                       PRIV_REQUIRES freertos hal soc esp_hw_support esp_driver_gpio esp_rom
                       WHOLE_ARCHIVE)
