<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">Connected IoT & Mobile Domain</span>
</div>

# Connected IoT & Mobile Management Domain

> **Canonical Target**: `workplace/modules/mod_iot_mobile/` & `workplace/templates/bridge/`  
> **Wire Contracts**: `.nb/context/contracts/ble_gatt_spec.yaml`, `ota_firmware_manifest.json`

This domain covers BLE GATT-based sensor telemetry, FreeRTOS/Zephyr ring-buffer firmware, dual-bank A/B OTA firmware updates, and the Kotlin Multiplatform mobile client. All telemetry is anchored to the Merkle ledger via the platform context gateway.

## Documents in this domain

| File | Description |
| :--- | :--- |
| [architecture.md](architecture.md) | Hardware sensor → BLE → mobile KMP → gateway topology |
| [data_flow.md](data_flow.md) | Sensor I2C/SPI → ring buffer → BLE NOTIFY → gateway pipeline |
| [sequence.md](sequence.md) | BLE connect → GATT subscribe → OTA trigger → dual-bank flash sequence |
| [entity_relation.md](entity_relation.md) | ER schema for IoT devices, GATT services, characteristics, and OTA manifests |
| [contracts_registry.md](contracts_registry.md) | All wire contracts bound to this domain |
