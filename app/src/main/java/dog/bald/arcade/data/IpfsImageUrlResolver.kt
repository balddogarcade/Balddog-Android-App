package dog.bald.arcade.data

import java.net.URI
import java.net.URLEncoder
import java.nio.charset.StandardCharsets

data class ResolvedImageUrls(
    val primaryUrl: String,
    val fallbackUrl: String? = null,
)

/**
 * Reescribe URLs de imágenes IPFS hacia el edge proxy de bald.dog (/api/img)
 * para obtener caché global en Cloudflare y compresión WebP redimensionada,
 * manteniendo la URL HTTPS original como fallback automático.
 */
object IpfsImageUrlResolver {
    private const val EDGE_IMAGE_PROXY_BASE = "https://bald.dog/api/img"
    private const val DEFAULT_QUALITY = 80
    private val WIDTH_BUCKETS = intArrayOf(256, 384, 640, 800, 1080, 1440)
    private val ALLOWED_IPFS_HOSTS =
        setOf(
            "gateway.pinata.cloud",
            "ipfs.io",
            "dweb.link",
            "w3s.link",
            "cloudflare-ipfs.com",
        )

    fun snapWidth(widthHint: Int): Int {
        if (widthHint <= 0) return 640
        for (bucket in WIDTH_BUCKETS) {
            if (widthHint <= bucket) return bucket
        }
        return WIDTH_BUCKETS.last()
    }

    fun resolve(
        rawUrl: String,
        widthHint: Int = 640,
    ): ResolvedImageUrls {
        val trimmed = rawUrl.trim()
        if (trimmed.isEmpty()) return ResolvedImageUrls(primaryUrl = trimmed)

        val normalizedIpfsSource = extractNormalizedIpfsHttpsUrl(trimmed)
            ?: return ResolvedImageUrls(primaryUrl = trimmed)

        val snappedWidth = snapWidth(widthHint)
        val encoded = URLEncoder.encode(normalizedIpfsSource, StandardCharsets.UTF_8.name())
        val proxied = "$EDGE_IMAGE_PROXY_BASE?url=$encoded&w=$snappedWidth&q=$DEFAULT_QUALITY&f=webp"

        return ResolvedImageUrls(
            primaryUrl = proxied,
            fallbackUrl = normalizedIpfsSource,
        )
    }

    private fun extractNormalizedIpfsHttpsUrl(url: String): String? {
        if (url.startsWith("ipfs://")) {
            val rest = url.removePrefix("ipfs://").removePrefix("ipfs/").trimStart('/')
            if (rest.isEmpty() || rest.contains("..")) return null
            return "https://gateway.pinata.cloud/ipfs/$rest"
        }

        val parsed = runCatching { URI(url) }.getOrNull() ?: return null
        val scheme = parsed.scheme?.lowercase() ?: return null
        val host = parsed.host?.lowercase() ?: return null
        val path = parsed.rawPath ?: return null

        if (scheme != "https") return null
        if (host !in ALLOWED_IPFS_HOSTS) return null
        if (!path.startsWith("/ipfs/") || path.length <= "/ipfs/".length || path.contains("..")) return null

        return url
    }
}
