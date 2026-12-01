package dog.bald.arcade.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class IpfsImageUrlResolverTest {
    @Test
    fun `rewrites pinata and ipfs gateways to edge proxy with fallback`() {
        val source = "https://gateway.pinata.cloud/ipfs/QmTestCid123/cover.png"
        val resolved = IpfsImageUrlResolver.resolve(source, widthHint = 400)

        assertEquals(
            "https://bald.dog/api/img?url=https%3A%2F%2Fgateway.pinata.cloud%2Fipfs%2FQmTestCid123%2Fcover.png&w=640&q=80&f=webp",
            resolved.primaryUrl,
        )
        assertEquals(source, resolved.fallbackUrl)
    }

    @Test
    fun `rewrites ipfs scheme to normalized https fallback`() {
        val resolved = IpfsImageUrlResolver.resolve("ipfs://bafybeigdyrzt/title.jpg", widthHint = 1080)

        assertEquals(
            "https://bald.dog/api/img?url=https%3A%2F%2Fgateway.pinata.cloud%2Fipfs%2Fbafybeigdyrzt%2Ftitle.jpg&w=1080&q=80&f=webp",
            resolved.primaryUrl,
        )
        assertEquals("https://gateway.pinata.cloud/ipfs/bafybeigdyrzt/title.jpg", resolved.fallbackUrl)
    }

    @Test
    fun `keeps non-ipfs urls untouched without fallback`() {
        val supabaseUrl = "https://ypsienauihfrzesknwvt.supabase.co/storage/v1/object/public/covers/mslug.webp"
        val resolved = IpfsImageUrlResolver.resolve(supabaseUrl, widthHint = 480)

        assertEquals(supabaseUrl, resolved.primaryUrl)
        assertNull(resolved.fallbackUrl)
    }

    @Test
    fun `snaps widths to cache buckets`() {
        assertEquals(256, IpfsImageUrlResolver.snapWidth(120))
        assertEquals(384, IpfsImageUrlResolver.snapWidth(384))
        assertEquals(640, IpfsImageUrlResolver.snapWidth(480))
        assertEquals(1440, IpfsImageUrlResolver.snapWidth(4000))
    }
}
