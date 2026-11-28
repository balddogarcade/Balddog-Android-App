import { serve } from "https://deno.land/std@0.177.0/http/server.ts";
import { createClient } from "https://esm.sh/@supabase/supabase-js@2";

const SUPABASE_URL = Deno.env.get("SUPABASE_URL") ?? "";
const SUPABASE_SERVICE_ROLE_KEY = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY") ?? "";
const CLOUDFLARE_TURN_TOKEN_ID = Deno.env.get("CLOUDFLARE_TURN_TOKEN_ID") ?? "";
const CLOUDFLARE_TURN_API_TOKEN = Deno.env.get("CLOUDFLARE_TURN_API_TOKEN") ?? "";

const DEFAULT_TTL_SECS = 3600;
const COOLDOWN_MS = 15_000;
const lastRequestByUser = new Map<string, number>();

function jsonResponse(body: unknown, status: number): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

serve(async (req: Request) => {
  if (req.method !== "POST") {
    return jsonResponse({ error: "Method not allowed" }, 405);
  }
  if (
    !SUPABASE_URL ||
    !SUPABASE_SERVICE_ROLE_KEY ||
    !CLOUDFLARE_TURN_TOKEN_ID ||
    !CLOUDFLARE_TURN_API_TOKEN
  ) {
    return jsonResponse({ error: "Server configuration missing" }, 500);
  }

  try {
    const authHeader = req.headers.get("Authorization") ?? "";
    const jwt = authHeader.replace(/^Bearer\s+/i, "").trim();
    if (!jwt) {
      return jsonResponse({ error: "Missing authorization token" }, 401);
    }

    const admin = createClient(SUPABASE_URL, SUPABASE_SERVICE_ROLE_KEY, {
      auth: { persistSession: false },
    });

    const { data: userData, error: userError } = await admin.auth.getUser(jwt);
    if (userError || !userData?.user) {
      return jsonResponse({ error: "Invalid user token" }, 401);
    }

    const user = userData.user;
    if (user.is_anonymous === true) {
      return jsonResponse({ error: "Registered account required" }, 403);
    }

    const uid = user.id;
    const nowMs = Date.now();
    const lastMs = lastRequestByUser.get(uid);
    if (lastMs !== undefined && nowMs - lastMs < COOLDOWN_MS) {
      const retryAfterSecs = Math.ceil((COOLDOWN_MS - (nowMs - lastMs)) / 1000);
      return new Response(
        JSON.stringify({ error: "Cooldown active", retry_after_secs: retryAfterSecs }),
        {
          status: 429,
          headers: {
            "Content-Type": "application/json",
            "Retry-After": String(retryAfterSecs),
          },
        },
      );
    }

    let roomId: string | null = null;
    try {
      const rawText = await req.text();
      if (rawText.trim().length > 0) {
        const parsed = JSON.parse(rawText);
        if (typeof parsed?.room_id === "string" && parsed.room_id.trim().length > 0) {
          roomId = parsed.room_id.trim();
        }
      }
    } catch {
      return jsonResponse({ error: "Invalid JSON body" }, 400);
    }

    if (roomId !== null) {
      const { data: room, error: roomError } = await admin
        .from("rooms")
        .select("id, status, host_id, slots_json")
        .eq("id", roomId)
        .maybeSingle();

      if (roomError || !room) {
        return jsonResponse({ error: "Room not found" }, 404);
      }
      if (room.status !== "waiting" && room.status !== "playing") {
        return jsonResponse({ error: "Room is not active" }, 403);
      }
      const slots = (room.slots_json ?? {}) as Record<string, { user_id?: string }>;
      const isSeated = Object.values(slots).some((slot) => slot?.user_id === uid);
      if (room.host_id !== uid && !isSeated) {
        return jsonResponse({ error: "User is not a member of this room" }, 403);
      }
    }

    const cfEndpoint =
      `https://rtc.live.cloudflare.com/v1/turn/keys/${CLOUDFLARE_TURN_TOKEN_ID}/credentials/generate-ice-servers`;

    const cfResp = await fetch(cfEndpoint, {
      method: "POST",
      headers: {
        Authorization: `Bearer ${CLOUDFLARE_TURN_API_TOKEN}`,
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ ttl: DEFAULT_TTL_SECS }),
    });

    if (!cfResp.ok) {
      return jsonResponse({ error: "TURN provider error", status: cfResp.status }, 502);
    }

    const cfJson = await cfResp.json();
    const servers = Array.isArray(cfJson?.iceServers) ? cfJson.iceServers : [];
    const turnEntry = servers.find((s: { username?: string; credential?: string }) =>
      Boolean(s?.username && s?.credential)
    );

    if (!turnEntry) {
      return jsonResponse({ error: "Invalid TURN provider response" }, 502);
    }

    lastRequestByUser.set(uid, nowMs);
    const expiresAtEpochSecs = Math.floor(nowMs / 1000) + DEFAULT_TTL_SECS;

    return jsonResponse(
      {
        urls: Array.isArray(turnEntry.urls) ? turnEntry.urls : [],
        username: String(turnEntry.username),
        credential: String(turnEntry.credential),
        ttl: DEFAULT_TTL_SECS,
        expires_at: expiresAtEpochSecs,
      },
      200,
    );
  } catch {
    return jsonResponse({ error: "Internal server error" }, 500);
  }
});
