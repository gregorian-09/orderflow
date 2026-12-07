# Integrate with C, Python, or Java

The C, Python, and Java interfaces share the same native C ABI. The host owns
the library build and loading path, engine lifetime, feed configuration, and
the decision to act on analytics or signals. Start with the same lifecycle in
each binding: create, start, subscribe or ingest, poll, query, then stop and
release the engine.

## C

Include the canonical
[`orderflow.h`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h). Initialize the
configuration and output handle, check each status code, and destroy the
handle even after a startup failure.

### Install the C SDK with vcpkg

Use the [Orderflow vcpkg Git registry](https://github.com/gregorian-09/orderflow-vcpkg-registry)
for a registry-based install. For a local checkout, the repository also
provides a filesystem registry snapshot and an overlay port under
[`packaging/vcpkg`](https://github.com/gregorian-09/orderflow/tree/main/packaging/vcpkg/registry). The overlay path is useful
for local development:

```bash
VCPKG_BINARY_SOURCES=clear vcpkg install orderflow-c --overlay-ports=/path/to/orderflow/packaging/vcpkg/official/ports
```

Example Git registry configuration for `vcpkg-configuration.json`:

```json
{
  "default-registry": {
    "kind": "builtin",
    "baseline": "<replace-with-vcpkg-commit>"
  },
  "registries": [
    {
      "kind": "git",
      "repository": "https://github.com/gregorian-09/orderflow-vcpkg-registry.git",
      "baseline": "51e062443379790c969c761f60c5570702e28419",
      "packages": ["orderflow-c"]
    }
  ]
}
```

The registry `baseline` is a Git commit in the registry repository, not the
Orderflow release version. Keep it synchronized with
[`vcpkg-configuration.git-example.json`](https://github.com/gregorian-09/orderflow/blob/main/packaging/vcpkg/registry/vcpkg-configuration.git-example.json)
using [`sync_vcpkg_registry_baseline.py`](https://github.com/gregorian-09/orderflow/blob/main/tools/release/sync_vcpkg_registry_baseline.py).

```c
#include "orderflow.h"

#include <string.h>

int main(void) {
  of_engine_config_t config;
  memset(&config, 0, sizeof(config));
  config.instance_id = "c-client";

  of_engine_t* engine = NULL;
  int32_t status = of_engine_create(&config, &engine);
  if (status != OF_OK) return status;

  status = of_engine_start(engine);
  if (status == OF_OK) {
    status = of_engine_poll_once(engine, OF_DQ_NONE);
    (void)of_engine_stop(engine);
  }
  of_engine_destroy(engine);
  return status;
}
```

The C configuration is
[`of_engine_config_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L47), with
[`instance_id`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L49) and
[`config_path`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L51) as optional
strings. Create, start, poll, stop, and destroy are declared as
[`of_engine_create`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L666),
[`of_engine_start`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L668),
[`of_engine_poll_once`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L706),
[`of_engine_stop`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L670), and
[`of_engine_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L678).
The poll call only produces data when an adapter or external-ingest path has
been configured. Subscribe with
[`of_subscribe`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L681), using
[`of_symbol_t`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L92), whose
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L95),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L97), and
[`depth_levels`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L99) identify the
subscription, and a stream kind such as
[`OF_STREAM_ANALYTICS`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L106).

## Python

Install the `orderflow` package from `bindings/python` and make the native
library available through its default lookup or the explicit
`library_path`. The context manager starts and closes the native engine.

```python
from orderflow import Engine, EngineConfig, StreamKind, Symbol

symbol = Symbol(venue="SIM", symbol="ES")
with Engine(EngineConfig(instance_id="python-client")) as engine:
    engine.subscribe(symbol, StreamKind.ANALYTICS)
    engine.poll_once()
    print(engine.analytics_snapshot(symbol))
    print(engine.signal_snapshot(symbol))
```

The high-level [`Engine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1558)
accepts [`EngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L503), whose
fields have local-development defaults. A
[`Symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L494) identifies the venue,
instrument, and requested depth through its
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L497),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L498), and
[`depth_levels`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L499) fields. Its
[`Engine.subscribe`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1691),
[`Engine.poll_once`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1718),
[`Engine.analytics_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2001), and
[`Engine.signal_snapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L2021) methods map
to the corresponding native calls. The
[`StreamKind.ANALYTICS`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L68) value
selects analytics callbacks; snapshot queries are explicit methods and do not
require callback delivery. The context manager calls
[`Engine.close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/python/orderflow/api.py#L1678) when its scope
ends.

## Java

Load the native library through the binding and close the wrapper with
try-with-resources so subscriptions and the native engine handle are released.

```java
import com.orderflow.bindings.EngineConfig;
import com.orderflow.bindings.DataQualityFlags;
import com.orderflow.bindings.OrderflowEngine;
import com.orderflow.bindings.StreamKind;
import com.orderflow.bindings.Symbol;

Symbol symbol = new Symbol("SIM", "ES", 10);
try (OrderflowEngine engine = new OrderflowEngine(null, EngineConfig.defaults())) {
    engine.start();
    engine.subscribe(symbol, StreamKind.ANALYTICS);
    engine.pollOnce(DataQualityFlags.NONE);
    System.out.println(engine.analyticsSnapshot(symbol));
    System.out.println(engine.signalSnapshot(symbol));
    engine.stop();
}
```

The Java wrapper is
[`OrderflowEngine`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L26).
Its constructor accepts [`EngineConfig`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L4);
[`EngineConfig.defaults`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/EngineConfig.java#L63)
provides local defaults. [`Symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L4)
contains the venue, instrument, and depth in its
[`venue`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L6),
[`symbol`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L8),
and [`depthLevels`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/Symbol.java#L10)
fields. The wrapper's
[`OrderflowEngine.start`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L226),
[`OrderflowEngine.subscribe`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L301),
[`OrderflowEngine.pollOnce`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L338),
[`OrderflowEngine.analyticsSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L554),
and [`OrderflowEngine.signalSnapshot`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L595)
methods wrap native lifecycle, subscription, and query operations. Its
[`close`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowEngine.java#L688)
method releases subscriptions and the engine handle. The C
functions are mapped by [`OrderflowNative`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/OrderflowNative.java#L17).
The [`StreamKind.ANALYTICS`](https://github.com/gregorian-09/orderflow/blob/main/bindings/java/src/main/java/com/orderflow/bindings/StreamKind.java#L12)
constant selects analytics callbacks.

## Shared lifecycle and ownership

The C ABI uses opaque engine handles; do not free them except through
[`of_engine_destroy`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L678). Python
and Java wrappers own that handle and expose deterministic close behavior.
Callbacks execute during polling, so keep callback work bounded and avoid
retaining native-owned pointers after the callback returns. For direct event
input instead of an adapter, use
[`of_ingest_trade`](https://github.com/gregorian-09/orderflow/blob/main/crates/of_ffi_c/include/orderflow.h#L696) or the
binding's external-ingest method and pass quality context honestly. A successful
ABI call confirms only that the local boundary accepted the call; it is not
provider certification, signal approval, or permission to trade.

For exact native layouts, ownership, and error values, use the C header as the
canonical declaration. Python's ctypes structures and Java's JNA mappings are
binding representations of that same ABI, not independent wire contracts.
