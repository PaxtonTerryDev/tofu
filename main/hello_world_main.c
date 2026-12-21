#include <inttypes.h>
#include <stdio.h>

#include "esp_chip_info.h"
#include "esp_flash.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "sdkconfig.h"

typedef enum
{
    WAKE
} EventType;

typedef struct
{
    EventType type;
} Event;

void app_main(void)
{
    TickType_t last_tick;
    const TickType_t polling_frequency = 10;

    last_tick = xTaskGetTickCount();

    QueueHandle_t event_queue;

    event_queue = xQueueCreate(10, sizeof(Event));

    TickType_t xLastTick = xTaskGetTickCount();
    const TickType_t xTargetPeriod = pdMS_TO_TICKS(16); // ~60 Hz

    for (;;)
    {
        TickType_t xCurrentTick = xTaskGetTickCount();
        TickType_t xDeltaTicks = xCurrentTick - xLastTick;
        xLastTick = xCurrentTick;

        // Convert ticks to milliseconds or seconds (float)
        uint32_t ulDeltaMs = pdTICKS_TO_MS(xDeltaTicks); // Or: xDeltaTicks * portTICK_PERIOD_MS
        float fDeltaSeconds = (float)xDeltaTicks / (float)configTICK_RATE_HZ;

        char buffer[20];
        // --- Your update logic here using fDeltaSeconds ---
        snprintf(buffer, sizeof(buffer), "delta time: %f", fDeltaSeconds);
        // Optional: maintain a fixed cadence without drift
        vTaskDelayUntil(&xCurrentTick, xTargetPeriod);
    }
}