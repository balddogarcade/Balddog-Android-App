package dog.bald.arcade.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class NetworkClientProviderTest {
    @Test
    fun baseClient_isSingletonAndSharesConnectionPool() {
        val first = NetworkClientProvider.baseClient
        val second = NetworkClientProvider.baseClient
        val derived = NetworkClientProvider.clientWithTimeouts(4, 5, 6)

        assertSame(first, second)
        assertSame(first.connectionPool, derived.connectionPool)
        assertSame(first.dispatcher, derived.dispatcher)
        assertEquals(4_000, derived.connectTimeoutMillis)
        assertEquals(5_000, derived.readTimeoutMillis)
        assertEquals(6_000, derived.writeTimeoutMillis)
    }

    @Test
    fun isHttpsUrl_acceptsOnlyHttps() {
        assertTrue(NetworkClientProvider.isHttpsUrl("https://bald.dog/cover.png"))
        assertTrue(NetworkClientProvider.isHttpsUrl("  HTTPS://gateway.pinata.cloud/ipfs/abc  "))
        assertFalse(NetworkClientProvider.isHttpsUrl("http://bald.dog/cover.png"))
        assertFalse(NetworkClientProvider.isHttpsUrl("file:///etc/passwd"))
        assertFalse(NetworkClientProvider.isHttpsUrl(""))
        assertFalse(NetworkClientProvider.isHttpsUrl(null))
    }
}
