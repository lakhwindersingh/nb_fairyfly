<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">IoT & Mobile Domain</span>
</div>

# Connected IoT & Mobile Management Entity-Relationship Models

```mermaid
erDiagram
  IOT_DEVICE ||--o{ GATT_SERVICE : hosts
  GATT_SERVICE ||--o{ GATT_CHARACTERISTIC : exposes
  IOT_DEVICE ||--|| DUAL_BANK_PARTITION : contains
  MOBILE_DEVICE ||--o{ PAIRED_IOT_DEVICE : connects
  PAIRED_IOT_DEVICE ||--o{ TELEMETRY_SAMPLE : streams
```
