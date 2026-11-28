package dog.bald.arcade.ui.components

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.ByteArrayInputStream
import java.io.File

class RemoteImageCachePolicyTest {
    @Test
    fun streamToFileBounded_writesValidStreamAndRejectsOversized() {
        val tmp = File.createTempFile("img_bound_ok", ".tmp")
        try {
            val payload = ByteArray(1024) { 0x2A }
            val ok = RemoteImageCache.streamToFileBounded(ByteArrayInputStream(payload), tmp, maxBytes = 2048)
            assertTrue(ok)
            assertEquals(1024L, tmp.length())
        } finally {
            tmp.delete()
        }

        val oversizedTmp = File.createTempFile("img_bound_big", ".tmp")
        try {
            val payload = ByteArray(3000) { 0x1F }
            val ok = RemoteImageCache.streamToFileBounded(ByteArrayInputStream(payload), oversizedTmp, maxBytes = 2048)
            assertFalse(ok)
        } finally {
            oversizedTmp.delete()
        }
    }
}
