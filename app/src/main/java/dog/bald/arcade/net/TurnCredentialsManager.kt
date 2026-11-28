package dog.bald.arcade.net

import dog.bald.arcade.BuildConfig
import dog.bald.arcade.data.NetworkClientProvider
import dog.bald.arcade.diagnostics.CrashlyticsHelper
import dog.bald.arcade.diagnostics.PerformanceHelper
import io.github.jan.supabase.SupabaseClient
import io.github.jan.supabase.auth.auth
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody

@Serializable
data class TurnCredentials(
    val urls: List<String> = emptyList(),
    val username: String,
    val credential: String,
    val ttl: Long = 3600L,
    @SerialName("expires_at") val expiresAtEpochSecs: Long = 0L,
) {
    /**
     * Selecciona el host/puerto UDP del servidor TURN (ej. "turn.cloudflare.com:3478").
     */
    fun udpServerHostPort(): Pair<String, Int> {
        val udpUrl =
            urls.firstOrNull { it.startsWith("turn:") && it.contains("transport=udp") }
                ?: urls.firstOrNull { it.startsWith("turn:") }
                ?: DEFAULT_TURN_URL
        val withoutScheme = udpUrl.removePrefix("turn:").substringBefore('?')
        val host = withoutScheme.substringBefore(':').ifBlank { DEFAULT_TURN_HOST }
        val port = withoutScheme.substringAfter(':', "").toIntOrNull() ?: DEFAULT_TURN_PORT
        return host to port
    }

    fun isNearExpiry(
        nowEpochSecs: Long = System.currentTimeMillis() / 1000L,
        refreshMarginSecs: Long = REFRESH_MARGIN_SECS,
    ): Boolean {
        if (expiresAtEpochSecs <= 0L) return true
        return (expiresAtEpochSecs - nowEpochSecs) < refreshMarginSecs
    }

    companion object {
        const val DEFAULT_TURN_HOST = "turn.cloudflare.com"
        const val DEFAULT_TURN_PORT = 3478
        const val DEFAULT_TURN_URL = "turn:turn.cloudflare.com:3478?transport=udp"
        const val REFRESH_MARGIN_SECS = 600L
    }
}

/**
 * Obtiene y cachea credenciales efímeras de Cloudflare TURN desde la Edge Function
 * `turn-credentials` de Supabase. Si falla, retorna null para degradar a P2P directo.
 */
object TurnCredentialsManager {
    private val json = Json { ignoreUnknownKeys = true }
    private val mutex = Mutex()

    @Volatile
    private var cached: TurnCredentials? = null

    internal fun parseResponse(
        body: String,
        nowEpochSecs: Long = System.currentTimeMillis() / 1000L,
    ): TurnCredentials? {
        return runCatching {
            val parsed = json.decodeFromString<TurnCredentials>(body)
            if (parsed.username.isBlank() || parsed.credential.isBlank()) {
                return null
            }
            if (parsed.expiresAtEpochSecs <= 0L) {
                parsed.copy(expiresAtEpochSecs = nowEpochSecs + parsed.ttl.coerceAtLeast(60L))
            } else {
                parsed
            }
        }.getOrNull()
    }

    internal fun clearCacheForTest() {
        cached = null
    }

    fun peekCachedCredentials(nowEpochSecs: Long = System.currentTimeMillis() / 1000L): TurnCredentials? {
        val current = cached ?: return null
        return if (!current.isNearExpiry(nowEpochSecs)) current else null
    }

    suspend fun getOrFetchCredentials(
        supabaseClient: SupabaseClient,
        roomId: String? = null,
        nowEpochSecs: Long = System.currentTimeMillis() / 1000L,
    ): TurnCredentials? {
        val current = cached
        if (current != null && !current.isNearExpiry(nowEpochSecs)) {
            return current
        }

        return mutex.withLock {
            val recheck = cached
            if (recheck != null && !recheck.isNearExpiry(nowEpochSecs)) {
                return@withLock recheck
            }

            val trace = PerformanceHelper.startTrace("turn_credentials_fetch_trace")
            var statusAttr = "error"
            try {
                val jwt = supabaseClient.auth.currentAccessTokenOrNull()
                if (jwt.isNullOrBlank()) {
                    statusAttr = "no_jwt"
                    return@withLock null
                }

                val fetched =
                    withContext(Dispatchers.IO) {
                        fetchFromEdgeFunction(
                            jwt = jwt,
                            roomId = roomId,
                            nowEpochSecs = nowEpochSecs,
                        )
                    }
                if (fetched != null) {
                    cached = fetched
                    statusAttr = "ok"
                }
                fetched
            } catch (t: Throwable) {
                CrashlyticsHelper.log("TurnCredentialsManager fetch failed: ${t.javaClass.simpleName}")
                CrashlyticsHelper.recordNonFatal(t)
                null
            } finally {
                PerformanceHelper.stopTrace(trace, mapOf("status" to statusAttr))
            }
        }
    }

    private fun fetchFromEdgeFunction(
        jwt: String,
        roomId: String?,
        nowEpochSecs: Long,
    ): TurnCredentials? {
        val endpoint = "${BuildConfig.SUPABASE_URL.trimEnd('/')}/functions/v1/turn-credentials"
        val payload = buildRoomPayload(roomId)
        val request =
            Request
                .Builder()
                .url(endpoint)
                .post(payload.toRequestBody("application/json".toMediaType()))
                .header("Authorization", "Bearer $jwt")
                .header("apikey", BuildConfig.SUPABASE_ANON_KEY)
                .build()
        return NetworkClientProvider.clientWithTimeouts(4, 4).newCall(request).execute().use { resp ->
            if (!resp.isSuccessful) {
                CrashlyticsHelper.log("turn-credentials HTTP ${resp.code}")
                return@use null
            }
            val body = resp.body?.string().orEmpty()
            parseResponse(body, nowEpochSecs)
        }
    }

    internal fun buildRoomPayload(roomId: String?): String =
        buildJsonObject {
            if (!roomId.isNullOrBlank()) {
                put("room_id", roomId.trim())
            }
        }.toString()
}
