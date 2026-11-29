---
name: flow-payments
description: Guía de integración, firma HMAC-SHA256, enrolamiento de tarjetas y suscripciones con Flow Chile (Sandbox y Producción) para Balddog Android y Web.
---

# Skill: Integración de Pagos y Suscripciones con Flow Chile

Este skill define el estándar técnico, de seguridad y de cumplimiento para integrar **Flow Chile** (`flow.cl`) en el ecosistema **Balddog** (App Android y Web).

## 1. Reglas Críticas de Seguridad

1. **Nunca exponer el `apiSecret` en el cliente:**
   - La app Android (APK) y el frontend Web **NUNCA** deben contener `FLOW_SANDBOX_API_SECRET` ni `FLOW_API_SECRET`.
   - Toda petición firmada con `HMAC-SHA256` debe ejecutarse desde un **backend seguro** (ej. Cloudflare Workers / Supabase Edge Functions).
2. **Almacenamiento de credenciales:**
   - Las credenciales de desarrollo/sandbox se mantienen únicamente en `local.properties` (ignorado por Git):
     - `FLOW_SANDBOX_API_URL` (`https://sandbox.flow.cl/api`)
     - `FLOW_SANDBOX_API_KEY`
     - `FLOW_SANDBOX_API_SECRET`
   - **Prohibido** hacer commit de llaves reales en el código fuente o documentación.

---

## 2. Firma Digital (`HMAC-SHA256`)

Toda petición `POST` (`Content-Type: application/x-www-form-urlencoded`) a Flow requiere el parámetro `s`:

1. Reunir todos los parámetros de la petición (incluyendo `apiKey`, excluyendo `s`).
2. Ordenar las llaves alfabéticamente de forma ascendente.
3. Concatenar cada llave y su valor sin separadores: `key1value1key2value2...`.
4. Calcular `HMAC-SHA256` usando `apiSecret` como clave y codificar el resultado en hexadecimal (`hex`).

Ejemplo de referencia (Node.js / Edge):
```js
const keys = Object.keys(params).sort();
const toSign = keys.map((k) => k + params[k]).join("");
params.s = crypto.createHmac("sha256", apiSecret).update(toSign).digest("hex");
```

---

## 3. Flujo Completo de Suscripción con Cargo Automático

### Paso 1: Crear Plan (`/plans/create`)
Se ejecuta una sola vez (o por cada tier de apoyo).
- **Parámetros clave:**
  - `planId`: identificador único (ej. `supporter_5000`)
  - `name`: nombre visible del plan (ej. `Supporter Balddog 5000`)
  - `currency`: `CLP`
  - `amount`: `5000`
  - `interval`: `3` (mensual; `1`=diario, `2`=semanal, `4`=anual)
  - `interval_count`: `1`
  - `urlCallback`: webhook del backend para notificaciones de cobro

### Paso 2: Crear Cliente (`/customer/create`)
- **Parámetros clave:** `name`, `email` (debe ser un dominio/email válido; Flow valida el formato), `externalId` (ej. UID del usuario).
- Retorna `customerId` (ej. `cus_...`).

### Paso 3: Enrolar Tarjeta (`/customer/register`)
Permite habilitar el cargo automático (`pay_mode: automatic`).
- **Parámetros clave:** `customerId`, `url_return` (URL de retorno en Web o Deep Link / redirect en Android).
- **Respuesta:** `{ url, token }`.
- **Acción en cliente:**
  - **Android:** Abrir `${url}?token=${token}` en **Chrome Custom Tabs** (o WebView controlado) y capturar el retorno a `url_return`.
  - **Web:** Redirigir al usuario a `${url}?token=${token}`.

### Paso 4: Verificar Enrolamiento (`/customer/getRegisterStatus`)
Al volver a `url_return` con `token`, el backend consulta `/customer/getRegisterStatus` para confirmar que la tarjeta quedó inscrita y obtener tipo de tarjeta y últimos 4 dígitos.

### Paso 5: Crear Suscripción (`/subscription/create`)
- **Parámetros clave:** `planId`, `customerId` (opcionales: `subscription_start`, `trial_period_days`, `periods_number`, `couponId`).
- Retorna `subscriptionId` y la factura inicial (`invoices`).

---

## 4. Cumplimiento Normativo en Chile (Producción)

- **Preaprobación en Flow:** Antes de activar producción, escribir a `compliance-Flow@Flow.cl` con la URL del proyecto y descripción del modelo (plataforma de juegos/arcade, sin apuestas ni ventajas pay-to-win, solo insignia estética de apoyo).
- **Terminología:** Evitar presentar el pago como "donación" si el proyecto no es una ONG/fundación constituida bajo la Ley N° 21.440. Presentarlo como **"Membresía de apoyo"** o **"Aporte voluntario de supporter"**.
- **Tributación (SII):** Operar con Inicio de Actividades ante el SII y emitir los documentos tributarios correspondientes.
