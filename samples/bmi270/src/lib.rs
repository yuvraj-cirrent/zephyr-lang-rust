// Copyright (c) 2025
// SPDX-License-Identifier: Apache-2.0
//
// BMI270 6-axis IMU sample for cy8ckit_062s2_ai, ported from samples/sensor/bmi270 (C) to Rust.
//
// Configures the accelerometer and gyroscope to sample at 100 Hz and writes
// the readings to the console. The Zephyr sensor API is reached through the
// C shim in src/sensor_shim.c (see that file for why).

#![no_std]
#![allow(unexpected_cfgs)]

use core::ffi::c_void;
use log::{info, warn};

// Opaque handle for `const struct device *` coming from C.
#[repr(C)]
struct Device {
    _private: [u8; 0],
}

extern "C" {
    fn bmi270_shim_get() -> *const Device;
    fn bmi270_shim_ready(dev: *const Device) -> bool;
    fn bmi270_shim_attr_set(
        dev: *const Device,
        chan: i32,
        attr: i32,
        val1: i32,
        val2: i32,
    ) -> i32;
    fn bmi270_shim_fetch(dev: *const Device) -> i32;
    fn bmi270_shim_channel_get(dev: *const Device, chan: i32, out: *mut i32) -> i32;
    fn app_sleep_ms(ms: i32);
}

// Values from `enum sensor_channel` / `enum sensor_attribute`
// in zephyr/include/zephyr/drivers/sensor.h. These are stable public API.
const CHAN_ACCEL_XYZ: i32 = 3;
const CHAN_GYRO_XYZ: i32 = 6;
const ATTR_SAMPLING_FREQUENCY: i32 = 0;
const ATTR_FULL_SCALE: i32 = 4;
const ATTR_OVERSAMPLING: i32 = 5;

/// Configure one channel: full scale, normal oversampling, 100 Hz.
fn configure(dev: *const Device, chan: i32, full_scale: i32) {
    // SAFETY: All calls use valid device pointer from DEVICE_DT_GET_ONE and valid sensor API enums
    unsafe {
        bmi270_shim_attr_set(dev, chan, ATTR_FULL_SCALE, full_scale, 0);
        bmi270_shim_attr_set(dev, chan, ATTR_OVERSAMPLING, 1, 0);
        // Set sampling frequency last: it also sets the power mode.
        bmi270_shim_attr_set(dev, chan, ATTR_SAMPLING_FREQUENCY, 100, 0);
    }
}

#[no_mangle]
extern "C" fn rust_main() {
    // SAFETY: Called once at program startup before any logging occurs,
    // satisfying the logger initialization contract.
    unsafe {
        zephyr::set_logger().unwrap();
    }

    info!("Starting BMI270 sample for cy8ckit_062s2_ai");

    // SAFETY: Calls C shim to get device from DEVICE_DT_GET_ONE macro
    let dev = unsafe { bmi270_shim_get() };

    // SAFETY: Calls C device_is_ready() via shim with valid device pointer
    if !unsafe { bmi270_shim_ready(dev) } {
        warn!("Device is not ready");
        warn!("Check:");
        warn!("  - BMI270 is connected to I2C3 (P6.0=SCL, P6.1=SDA)");
        warn!("  - Device address is 0x68 (SDO pin to GND)");
        warn!("  - Power and pull-up resistors are properly connected");
        return;
    }

    info!("Device {:p} is ready", dev as *const c_void);

    // Scale in G for accel, dps for gyro (matches the original C sample,
    // chosen to avoid precision loss versus SI units).
    configure(dev, CHAN_ACCEL_XYZ, 2);   // 2 G
    configure(dev, CHAN_GYRO_XYZ, 500);  // 500 dps

    let mut acc = [0i32; 6]; // [val1, val2] x3
    let mut gyr = [0i32; 6];

    loop {
        // SAFETY: All calls use valid device pointer and properly sized
        // buffers; dev was checked ready above and remains valid for
        // the lifetime of the program.
        unsafe {
            app_sleep_ms(10); // 10 ms period -> 100 Hz
            bmi270_shim_fetch(dev);
            bmi270_shim_channel_get(dev, CHAN_ACCEL_XYZ, acc.as_mut_ptr());
            bmi270_shim_channel_get(dev, CHAN_GYRO_XYZ, gyr.as_mut_ptr());
        }

        info!(
            "AX: {}.{:06}; AY: {}.{:06}; AZ: {}.{:06}; \
             GX: {}.{:06}; GY: {}.{:06}; GZ: {}.{:06};",
            acc[0], acc[1].abs(), acc[2], acc[3].abs(), acc[4], acc[5].abs(),
            gyr[0], gyr[1].abs(), gyr[2], gyr[3].abs(), gyr[4], gyr[5].abs()
        );
    }
}
