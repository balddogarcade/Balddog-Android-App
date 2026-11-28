package dog.bald.arcade.net

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TurnCredentialsManagerTest {

    @Test
    fun parseResponse_validJson_extractsFieldsAndUdpServer() {
        val raw =
            """
            {
              "urls": [
                "turn:turn.cloudflare.com:3478?transport=udp",
                "turn:turn.cloudflare.com:3478?transport=tcp"
              ],
              "username": "u_test_123",
              "credential": "p_secret_456",
              "ttl": 3600,
              "expires_at": 1700003600
            }
            """.trimIndent()

        val parsed = TurnCredentialsManager.parseResponse(raw, nowEpochSecs = 1700000000L)
        assertNotNull(parsed)
        assertEquals("u_test_123", parsed!!.username)
        assertEquals("p_secret_456", parsed.credential)
        assertEquals(3600L, parsed.ttl)
        assertEquals(1700003600L, parsed.expiresAtEpochSecs)
        assertEquals("turn.cloudflare.com" to 3478, parsed.udpServerHostPort())
        assertFalse(parsed.isNearExpiry(nowEpochSecs = 1700000000L))
    }

    @Test
    fun isNearExpiry_returnsTrueWhenWithinTenMinutes() {
        val creds =
            TurnCredentials(
                urls = listOf("turn:turn.cloudflare.com:3478?transport=udp"),
                username = "u",
                credential = "c",
                ttl = 3600L,
                expiresAtEpochSecs = 1700003600L,
            )

        assertFalse(creds.isNearExpiry(nowEpochSecs = 1700002900L))
        assertTrue(creds.isNearExpiry(nowEpochSecs = 1700003001L))
        assertTrue(creds.isNearExpiry(nowEpochSecs = 1700004000L))
    }

    @Test
    fun parseResponse_blankCredentials_returnsNull() {
        val raw = """{"urls":[],"username":"","credential":"abc","ttl":3600}"""
        assertNull(TurnCredentialsManager.parseResponse(raw))
    }

    @Test
    fun buildRoomPayload_escapesJsonSafely() {
        assertEquals("{}", TurnCredentialsManager.buildRoomPayload(null))
        assertEquals("{}", TurnCredentialsManager.buildRoomPayload("   "))
        assertEquals("""{"room_id":"abc-123"}""", TurnCredentialsManager.buildRoomPayload(" abc-123 "))
        assertEquals("""{"room_id":"a\"b"}""", TurnCredentialsManager.buildRoomPayload("""a"b"""))
    }
}
