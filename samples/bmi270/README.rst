.. zephyr:code-sample:: rust-bmi270-cy8ckit
   :name: BMI270 6-axis IMU sensor for cy8ckit_062s2_ai (Rust)
   :relevant-api: sensor_interface

   Configure and read accelerometer and gyroscope data from a BMI270 sensor in Rust.

Overview
********

This is a Rust port of ``samples/sensor/bmi270`` specifically configured for the
Infineon cy8ckit_062s2_ai board. It configures the BMI270 accelerometer and
gyroscope to measure at 100 Hz and writes the result to the console.

The sensor is accessed via the ``accel0`` alias in the device tree, which points
to a BMI270 sensor on the I2C3 bus at address 0x68.

Because zephyr-lang-rust does not (yet) provide a safe sensor API, and because
the Zephyr sensor functions are static-inline / syscall / macro constructs that
bindgen cannot expose to Rust, the sensor calls are bridged through a small C
shim in ``src/sensor_shim.c``. The application logic lives in ``src/lib.rs``.

Requirements
************

* Infineon cy8ckit_062s2_ai board
* BMI270 sensor connected to I2C3 at address 0x68

Hardware Setup
**************

Connect the BMI270 sensor to the cy8ckit_062s2_ai board:

* VDD: 1.8V - 3.6V power supply
* VDDIO: 1.8V - 3.6V I/O voltage
* GND: Ground
* SDA: I2C3 SDA (P6.1)
* SCL: I2C3 SCL (P6.0)
* SDO: Connect to GND for address 0x68 (or VDD for 0x69)

Note: External pull-up resistors may be required on SDA/SCL lines (typically 2.2kΩ to 10kΩ).

Building and Running
********************

.. code-block:: console

   west build -b cy8ckit_062s2_ai samples/bmi270
   west flash

Sample Output
*************

.. code-block:: console

   Device 0x... is ready
   AX: 0.268150; AY: 0.076614; AZ: 9.730035; GX: 0.001065; GY: -0.005326; GZ: -0.004261;
   AX: 0.229843; AY: 0.076614; AZ: 9.806650; GX: 0.000532; GY: -0.005592; GZ: -0.002929;
   ...

The output shows accelerometer readings (AX, AY, AZ) in G and gyroscope readings
(GX, GY, GZ) in degrees per second (dps).
