/*
 * Copyright (c) 2021 Bosch Sensortec GmbH
 * Copyright (c) 2025 (Rust port shim)
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * Thin C bridge so Rust can reach Zephyr's sensor API.
 *
 * Why this file exists: sensor_sample_fetch(), sensor_channel_get(),
 * sensor_attr_set(), device_is_ready(), k_msleep() and the
 * DEVICE_DT_GET_ONE() macro are all static-inline / syscall / macro
 * constructs in Zephyr's headers. bindgen does not emit linkable symbols
 * for those, so they cannot be called from Rust directly. We wrap each
 * one in a normal exported function here.
 */

#include <zephyr/kernel.h>
#include <zephyr/device.h>
#include <zephyr/drivers/sensor.h>
#include <stdint.h>
#include <stdbool.h>

/* Resolve the devicetree macro in C (it cannot cross into Rust). */
const struct device *bmi270_shim_get(void)
{
	return DEVICE_DT_GET_ONE(bosch_bmi270);
}

bool bmi270_shim_ready(const struct device *dev)
{
	return device_is_ready(dev);
}

int bmi270_shim_attr_set(const struct device *dev, int chan, int attr,
			 int32_t val1, int32_t val2)
{
	struct sensor_value v = { .val1 = val1, .val2 = val2 };

	return sensor_attr_set(dev, (enum sensor_channel)chan,
			       (enum sensor_attribute)attr, &v);
}

int bmi270_shim_fetch(const struct device *dev)
{
	return sensor_sample_fetch(dev);
}

/*
 * out must point to space for 3 sensor_value entries, flattened as
 * [val1_0, val2_0, val1_1, val2_1, val1_2, val2_2].
 */
int bmi270_shim_channel_get(const struct device *dev, int chan, int32_t *out)
{
	struct sensor_value v[3];
	int rc = sensor_channel_get(dev, (enum sensor_channel)chan, v);

	if (rc == 0) {
		for (int i = 0; i < 3; i++) {
			out[2 * i]     = v[i].val1;
			out[2 * i + 1] = v[i].val2;
		}
	}
	return rc;
}

void app_sleep_ms(int32_t ms)
{
	k_msleep(ms);
}
