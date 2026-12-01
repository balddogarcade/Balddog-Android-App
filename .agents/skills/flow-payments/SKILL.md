---
name: flow-payments
description: Guía de integración, firma HMAC-SHA256 y abonos mensuales acumulables Supporter con Flow Chile (Sandbox y Producción) para Balddog Web y Android.
---

# Skill: Integración de Pagos y Membresía Supporter (Flow Chile)

Este skill define el estándar técnico, de seguridad y de cumplimiento para integrar **Flow Chile** (`flow.cl`) en el ecosistema **Balddog** (Web y futura lectura en Android).

## 1. Reglas Críticas de Seguridad

1. **Nunca exponer el `apiSecret` en el cliente:**
   - La app Android (APK) y el frontend Web **NUNCA** deben contener `FLOW_SANDBOX_API_SECRET`, `FLOW_PROD_API_SECRET` ni `FLOW_API_SECRET`.
   - Toda petición firmada con `HMAC-SHA256` debe ejecutarse desde el backend (`Balddog-Main-Webpage/src/app/api/flow/*`).
2. **Almacenamiento de credenciales:**
   - Las credenciales se mantienen únicamente en `local.properties` (ignorado por Git) y en los secrets de Cloudflare Workers / GitHub Actions.

---

## 2. Firma Digital (`HMAC-SHA256`)

Toda petición a Flow requiere el parámetro `s`:
1. Reunir todos los parámetros (incluyendo `apiKey`, excluyendo `s`).
2. Ordenar las llaves alfabéticamente de forma ascendente.
3. Concatenar `key + value` sin separadores.
4. Calcular `HMAC-SHA256` con `apiSecret` en formato hexadecimal (`hex`).

---

## 3. Flujo de Abonos Mensuales Acumulables (`POST /payment/create`)

1. **Creación de orden (`POST /api/flow/subscribe`):**
   - El usuario elige `months` (`1..24`) a `$5.000 CLP / mes` (`30 días` por mes).
   - El backend llama a `POST /payment/create` en Flow con `urlConfirmation = https://bald.dog/api/flow/callback` y `urlReturn = https://bald.dog/api/flow/payment-return`.
   - Registra el intento pendiente en `flow_invoices_transactions` (`months`, `flow_token`, `credited = false`).
2. **Acreditación idempotente (`creditSupporterPaymentFromToken`):**
   - Tanto `/api/flow/payment-return` como `/api/flow/callback` consultan `GET /payment/getStatus?token=...`.
   - Si `status === 2` (Pagada), reclaman atómicamente `credited = false -> true`, suman `months * 30 días` a `profiles.supporter_expires_at` (acumulando sobre el vencimiento actual si aún está vigente), activan `profiles.is_supporter = true` y envían el correo de agradecimiento vía Resend (`noreply@bald.dog`).
3. **Expiración:**
   - El cron diario (`.github/workflows/flow-expire-cron.yml` → `POST /api/flow/expire-cron`) desactiva `is_supporter = false` cuando `supporter_expires_at < now()`.
4. **Insignia `👑` pública:**
   - Se resuelve vía el RPC `public.get_supporter_usernames(p_usernames TEXT[])` (`063_get_supporter_usernames_rpc.sql`).

---

## 4. Cumplimiento Normativo en Chile

- **Preaprobación en Flow:** Escribir a `compliance-Flow@Flow.cl` antes de activar producción.
- **Terminología:** Presentar como **membresía de apoyo voluntaria / supporter** (insignia visual `👑`, sin ventajas en juegos ni apuestas).
