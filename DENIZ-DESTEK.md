# Deniz Destek

[RustDesk](https://github.com/rustdesk/rustdesk) 1.5.5 tabanlı uzaktan destek programı. Lisans: AGPL-3.0 (`LICENCE`).

| Program | Kimde | Ne yapar |
|---|---|---|
| `DenizDestek.exe` | Müşteride | Yalnızca bağlantı alır. Kurulmaz, pencere kapanınca erişim biter. |
| `DenizDestekAna.exe` | İşletmede | Yalnızca bağlanır. |

Müşteri sürümünde bağlantı için hem tek kullanımlık şifre hem de müşterinin "Kabul Et"e basması gerekir (`src/deniz.rs`, `src/server/connection.rs`).

Derleme: `.github/workflows/deniz-destek.yml`. Ayarlar: `deniz/*/ayar.json`.
