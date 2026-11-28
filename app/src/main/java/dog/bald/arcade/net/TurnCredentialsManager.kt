package dog.bald.arcade.net

import dog.bald.arcade.BuildConfig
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
import java.net.HttpURLConnection
import java.net.URL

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
        val conn = (URL(endpoint).openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            connectTimeout = 4000
            readTimeout = 4000
            doOutput = true
            setRequestProperty("Authorization", "Bearer $jwt")
            setRequestProperty("apikey", BuildConfig.SUPABASE_ANON_KEY)
            setRequestProperty("Content-Type", "application/json")
        }
        return try {
            val payload =
                if (!roomId.isNullOrBlank()) {
                    """{"room_id":"$roomId"}"""
                } else {
                    "{}"
                }
            conn.outputStream.use { it.write(payload.toByteArray(Charsets.UTF_8)) }
            val code = conn.responseCode
            if (code !in 200..299) {
                CrashlyticsHelper.log("turn-credentials HTTP $code")
                return null
            }
            val body = conn.inputStream.bufferedReader().use { it.readText() }
            parseResponse(body, nowEpochSecs)
        } finally {
            conn.disconnect()
        }
    }
}
