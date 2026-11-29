# Integración de Pagos y Suscripciones (Flow Chile)

Documentación técnica de referencia para implementar pagos, enrolamiento de tarjetas y suscripciones recurrentes con **Flow Chile** en **Balddog** (Android + Web).

> **Skill asociado:** [`.agents/skills/flow-payments/SKILL.md`](../.agents/skills/flow-payments/SKILL.md)

---

## 1. Arquitectura de Seguridad

La app Android y el frontend Web **nunca** deben comunicarse directamente con Flow usando `apiSecret`. Toda firma `HMAC-SHA256` se realiza en el backend:

```mermaid
sequenceDiagram
    participant App as App Android / Web
    participant Backend as Backend (Worker / Edge)
    participant Flow as Flow API (sandbox / prod)

    App->>Backend: Solicita iniciar suscripción / enrolar tarjeta
    Backend->>Flow: POST /customer/register (firmado HMAC-SHA256)
    Flow-->>Backend: { url, token }
    Backend-->>App: Retorna URL de enrolamiento
    App->>Flow: Abre Custom Tab / WebView (url?token=...)
    Flow-->>App: Redirige a url_return?token=...
    App->>Backend: Notifica retorno con token
    Backend->>Flow: POST /customer/getRegisterStatus
    Backend->>Flow: POST /subscription/create
    Flow-->>Backend: Suscripción activa + factura
    Backend-->>App: Actualiza estado Supporter (insignia estética)
```

---

## 2. Variables de Entorno (`local.properties`)

Las credenciales de sandbox se almacenan en `local.properties` (archivo ignorado por Git):

| Variable | Descripción |
| :--- | :--- |
| `FLOW_SANDBOX_API_URL` | URL base del entorno sandbox (`https://sandbox.flow.cl/api`) |
| `FLOW_SANDBOX_API_KEY` | Llave pública de API en sandbox |
| `FLOW_SANDBOX_API_SECRET` | Secreto para firma HMAC-SHA256 (**solo backend**) |

---

## 3. Endpoints Principales Validados

| Endpoint | Uso |
| :--- | :--- |
| `POST /plans/create` | Crea el plan recurrente (ej. `5000` CLP mensual, `interval: 3`). |
| `POST /customer/create` | Registra al usuario en Flow y devuelve `customerId`. |
| `POST /customer/register` | Genera `url` y `token` para inscribir la tarjeta del usuario. |
| `POST /customer/getRegisterStatus` | Verifica el resultado del enrolamiento de tarjeta. |
| `POST /subscription/create` | Suscribe al `customerId` al `planId` y genera la factura inicial. |

---

## 4. Consideraciones Legales y de Cumplimiento

* **Preaprobación:** Solicitar habilitación previa a `compliance-Flow@Flow.cl` antes de pasar a producción.
* **Concepto comercial:** Presentar el aporte como **membresía de apoyo / supporter** (insignia estética) y no como "donación" si no se opera como entidad sin fines de lucro.
* **SII:** Requiere Inicio de Actividades y emisión tributaria acorde al giro.
