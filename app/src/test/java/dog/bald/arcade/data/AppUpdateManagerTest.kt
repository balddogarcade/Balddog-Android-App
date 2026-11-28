package dog.bald.arcade.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class AppUpdateManagerTest {

    @get:Rule
    val tempFolder = TemporaryFolder()

    @Test
    fun `isNewerVersion detects major minor and patch increments`() {
        assertTrue(AppUpdateManager.isNewerVersion("0.2.0", "0.1.0"))
        assertTrue(AppUpdateManager.isNewerVersion("1.0.0", "0.9.9"))
        assertTrue(AppUpdateManager.isNewerVersion("0.1.1", "0.1.0"))
        assertTrue(AppUpdateManager.isNewerVersion("v0.1.2", "0.1.1"))
        assertTrue(AppUpdateManager.isNewerVersion("0.2.0-rc.1", "0.1.9"))
    }

    @Test
    fun `isNewerVersion returns false for equal or older versions`() {
        assertFalse(AppUpdateManager.isNewerVersion("0.1.0", "0.1.0"))
        assertFalse(AppUpdateManager.isNewerVersion("v0.1.0", "0.1.0"))
        assertFalse(AppUpdateManager.isNewerVersion("0.0.9", "0.1.0"))
        assertFalse(AppUpdateManager.isNewerVersion("0.1.0", "0.2.0"))
        assertFalse(AppUpdateManager.isNewerVersion("invalid", "0.1.0"))
    }

    @Test
    fun `parseSha256Content extracts 64-char hex digest`() {
        val digest = "a".repeat(64)
        assertEquals(digest, AppUpdateManager.parseSha256Content("$digest  app-release.apk\n"))
        assertEquals(digest, AppUpdateManager.parseSha256Content("  ${digest.uppercase()}  "))
        assertNull(AppUpdateManager.parseSha256Content("not-a-valid-sha256"))
        assertNull(AppUpdateManager.parseSha256Content(""))
    }

    @Test
    fun `verifyApkSha256 validates matching file and rejects tampered file`() {
        val file = tempFolder.newFile("app-release.apk")
        file.writeBytes("balddog-arcade-apk-payload".toByteArray())

        val actualSha = AppUpdateManager.computeFileSha256(file)
        assertTrue(AppUpdateManager.verifyApkSha256(file, actualSha))
        assertTrue(AppUpdateManager.verifyApkSha256(file, actualSha.uppercase()))

        val wrongSha = "0".repeat(64)
        assertFalse(AppUpdateManager.verifyApkSha256(file, wrongSha))
        assertFalse(AppUpdateManager.verifyApkSha256(file, "short"))
    }

    @Test
    fun `cleanupStaleUpdateApks removes older or equal apks and tmp files while keeping newer`() {
        val cacheRoot = tempFolder.newFolder("cache")
        val updatesDir = java.io.File(cacheRoot, "updates").apply { mkdirs() }
        val oldApk = java.io.File(updatesDir, "balddog-arcade-0.2.0.apk").apply { writeText("old") }
        val equalApk = java.io.File(updatesDir, "balddog-arcade-0.3.0.apk").apply { writeText("eq") }
        val tmpFile = java.io.File(updatesDir, "balddog-arcade-0.4.0.apk.tmp").apply { writeText("tmp") }
        val newerApk = java.io.File(updatesDir, "balddog-arcade-0.4.0.apk").apply { writeText("new") }

        AppUpdateManager.cleanupStaleUpdateApks(cacheRoot, installedVersionName = "0.3.0")

        assertFalse(oldApk.exists())
        assertFalse(equalApk.exists())
        assertFalse(tmpFile.exists())
        assertTrue(newerApk.exists())
    }

    @Test
    fun `signingDigestsMatch and isVersionCodeAllowed enforce integrity and anti-downgrade`() {
        assertTrue(AppUpdateManager.signingDigestsMatch(setOf("abc"), setOf("def", "abc")))
        assertFalse(AppUpdateManager.signingDigestsMatch(setOf("abc"), setOf("def")))
        assertFalse(AppUpdateManager.signingDigestsMatch(emptySet(), setOf("abc")))

        assertTrue(AppUpdateManager.isVersionCodeAllowed(10L, 9L))
        assertTrue(AppUpdateManager.isVersionCodeAllowed(10L, 10L))
        assertFalse(AppUpdateManager.isVersionCodeAllowed(8L, 10L))
    }

    @Test
    fun `toUserMessage redacts x-apikey and oauth tokens`() {
        val err = IllegalStateException("fail x-apikey=secret123 access_token=tok_xyz")
        val msg = err.toUserMessage()
        assertFalse(msg.contains("secret123"))
        assertFalse(msg.contains("tok_xyz"))
    }
}
