package dog.bald.arcade.data

import okhttp3.ConnectionPool
import okhttp3.OkHttpClient
import java.util.concurrent.TimeUnit

/**
 * Proveedor centralizado de [OkHttpClient] para compartir el [ConnectionPool],
 * hilos de [okhttp3.Dispatcher] y sesiones TLS/HTTP2 en toda la aplicación.
 */
object NetworkClientProvider {
    private val sharedConnectionPool = ConnectionPool(8, 5, TimeUnit.MINUTES)

    val baseClient: OkHttpClient by lazy {
        OkHttpClient
            .Builder()
            .connectionPool(sharedConnectionPool)
            .connectTimeout(15, TimeUnit.SECONDS)
            .readTimeout(30, TimeUnit.SECONDS)
            .writeTimeout(30, TimeUnit.SECONDS)
            .retryOnConnectionFailure(true)
            .build()
    }

    fun clientWithTimeouts(
        connectTimeoutSec: Long,
        readTimeoutSec: Long,
        writeTimeoutSec: Long = readTimeoutSec,
    ): OkHttpClient =
        baseClient
            .newBuilder()
            .connectTimeout(connectTimeoutSec.coerceAtLeast(1L), TimeUnit.SECONDS)
            .readTimeout(readTimeoutSec.coerceAtLeast(1L), TimeUnit.SECONDS)
            .writeTimeout(writeTimeoutSec.coerceAtLeast(1L), TimeUnit.SECONDS)
            .build()

    fun isHttpsUrl(url: String?): Boolean =
        !url.isNullOrBlank() && url.trim().startsWith("https://", ignoreCase = true)
}
