# propeller-prober
probe propeller efficiency for noise, thrust etc. over some range of scope. 

# idea of probing

there are many parameters could be used for describing efficiency of engine, most interesting:
- thrust 
- noise (over different frequences)
- power consumption

all samples nice to collect over range of RPMs from e.g. 50 to 3000:
- select current RPMs
- keep 5-30s on this position
- measure noise from 1-3 microphones, thrust, power consumption of motor
- go for next level
- could be back walk from top RPMs down to bottom maybe with different steps e.g. up 50, 150, 250 ... 3000, down 2900,... 100

make a comparison charts over diff of trust, power and noise over differeent RPMs. each point handled by python-written
host controlling application.

# hardware

initial list of modules which could be required:
- control over USB, so ch32v006, ch32x035, esp32s3/c3/5/6/rpi2350 are possible
- motor to make load: drv8833 + GA12 N20 Encoder DC 6V 3000 RPM on some wire down
- thrust measurements: HX711 + something like Mini Load Cell - 100g, Straight Bar TAL221
- noise measurement: 1, 2 or 3 microphones max4466, MS3625 (I2S), or just 6050 Mini MIC Capsule Electret Condenser Microphone
  or combo for all 3 looking from the same or different directions.
- power consumption: maybe ina226 if drv8833 cannot it handle

