# Integración de Pagos y Membresía Supporter (Flow Chile)

Documentación técnica de referencia para la membresía voluntaria **Supporter (`👑`)** con **Flow Chile** en el ecosistema **Balddog** (Web + futura lectura en Android).

> **Skill asociado:** [`.agents/skills/flow-payments/SKILL.md`](../.agents/skills/flow-payments/SKILL.md)

---

## 1. Arquitectura de Seguridad y Flujo Acumulable (`POST /payment/create`)

La app Android y el frontend Web **nunca** deben comunicarse directamente con Flow usando `apiSecret`. Toda firma `HMAC-SHA256` se ejecuta en el backend (Next.js API Routes en Cloudflare Workers):

```mermaid
sequenceDiagram
    participant App as Web / App Android
    participant Backend as Backend (Cloudflare Worker)
    participant Flow as Flow API (sandbox / prod)
    participant DB as Supabase (profiles / flow_*)

    App->>Backend: POST /api/flow/subscribe { months: 1..24 }
    Backend->>Flow: POST /payment/create (firmado HMAC-SHA256)
    Flow-->>Backend: { url, token, flowOrder }
    Backend->>DB: INSERT flow_invoices_transactions (credited=false)
    Backend-->>App: Retorna url?token=...
    App->>Flow: Usuario paga ($5.000 CLP x months)
    Flow-->>App: Redirige a /api/flow/payment-return?token=...
    Flow-->>Backend: POST /api/flow/callback (token)
    Backend->>Flow: GET /payment/getStatus?token=...
    Backend->>DB: Acredita +30d/mes idempotente (credited=true) + is_supporter=true
    Backend-->>App: Redirige a /profile?tab=supporter&flow_status=paid
```

* **Por qué `/payment/create` por meses acumulables:** En Flow Producción, el contrato de Cargo Automático (`/customer/register`) exige empresa constituida; en cambio, `POST /payment/create` funciona para **persona natural**, soporta Webpay/débito/crédito/Mach y permite que el usuario elija libremente cuántos meses (`1` a `24`, `$5.000 CLP / mes`) abonar, sumándose al vencimiento actual (`supporter_expires_at`).

---

## 2. Variables de Entorno (`local.properties`)

Las credenciales se respaldan únicamente en `local.properties` (ignorado por Git):

| Variable | Descripción |
| :--- | :--- |
| `FLOW_SANDBOX_API_URL` | `https://sandbox.flow.cl/api` |
| `FLOW_SANDBOX_API_KEY` | Llave pública de API en Sandbox |
| `FLOW_SANDBOX_API_SECRET` | Secreto HMAC-SHA256 en Sandbox (**solo backend**) |
| `FLOW_PROD_API_URL` | `https://www.flow.cl/api` |
| `FLOW_PROD_API_KEY` | Llave pública de API en Producción |
| `FLOW_PROD_API_SECRET` | Secreto HMAC-SHA256 en Producción (**solo backend**) |

---

## 3. Migraciones de Base de Datos (Supabase)

1. `supabase/migrations/062_flow_subscriptions.sql`: Crea `flow_customers`, `flow_subscriptions`, `flow_invoices_transactions`, `flow_webhook_events` y `profiles.is_supporter` / `supporter_since` con RLS.
2. `supabase/migrations/063_get_supporter_usernames_rpc.sql`: RPC público `get_supporter_usernames(p_usernames TEXT[])` (`SECURITY DEFINER`) para resolver insignias `👑` sin exponer `public.profiles` vía RLS anónimo.
3. `supabase/migrations/064_supporter_prepaid_months.sql`: Agrega `supporter_period_start` y `supporter_expires_at` en `public.profiles`, y `months`, `flow_token`, `credited` en `flow_invoices_transactions` para acreditación idempotente.

---

## 4. Consideraciones Legales y de Cumplimiento

* **Preaprobación:** Solicitar habilitación previa a `compliance-Flow@Flow.cl` antes de pasar a producción.
* **Concepto comercial:** Presentar el aporte como **membresía de apoyo voluntaria / supporter** (únicamente medalla visual `👑`, sin ventajas de juego ni apuestas) y no como "donación".
* **SII:** Cumplir con la normativa tributaria chilena aplicable según el volumen e inicio de actividades.
