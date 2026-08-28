#include <stdint.h>

typedef int _lock_t;

typedef uint32_t        TickType_t;
typedef uint32_t        UBaseType_t;
typedef int32_t         BaseType_t;

typedef void*           QueueHandle_t;

typedef void*           esp_netif_t;
typedef void*           esp_netif_inherent_config_t;

struct ets_timer
{
  struct timer_adpt *next;
  uint32_t expire;
  uint32_t period;
  void (*func)(void *priv);
  void *priv;
};

struct timeval {
	uint64_t		tv_sec;		/* seconds */
	uint32_t	tv_usec;	/* and microseconds */
};

/* ESP-IDF v6.1 added a forward `typedef struct wifi_osi_funcs_t
   wifi_osi_funcs_t;` to esp_wifi.h. bindgen emits the *opaque* form for a type
   it meets as a forward typedef first, so the full 120-entry table would come
   out as `struct wifi_osi_funcs_t { _address: u8 }`. Define it first. */
#include "esp_private/wifi_os_adapter.h"
#include "esp_wifi.h"
#include "esp_private/wifi.h"
#include "esp_wpa.h"
#include "esp_phy_init.h"
#include "phy.h"
#include "esp_timer.h"
#include "esp_eap_client.h"
#include "sdkconfig.h"

#if !defined(CONFIG_IDF_TARGET_ESP32S2)
#include "esp_bt.h"
#include "esp_coexist_internal.h"
#include "esp_coexist_adapter.h"
#endif

#if ( defined(CONFIG_IDF_TARGET_ESP32C6) || defined(CONFIG_IDF_TARGET_ESP32H2) || defined(CONFIG_IDF_TARGET_ESP32C5) )
#include "esp_coexist.h"
#include "esp_coex_i154.h"
#endif

#include "esp_wifi_he.h"

#include "esp_now.h"
