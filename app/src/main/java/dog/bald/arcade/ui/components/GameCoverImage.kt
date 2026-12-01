package dog.bald.arcade.ui.components

import android.content.Context
import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.SportsEsports
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import dog.bald.arcade.data.GameDto
import dog.bald.arcade.data.IpfsImageUrlResolver
import dog.bald.arcade.data.NetworkClientProvider
import dog.bald.arcade.ui.theme.CharcoalBorder
import dog.bald.arcade.ui.theme.GraphiteSurface
import dog.bald.arcade.ui.theme.MutedGray
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.security.MessageDigest
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit

internal object CoverUrlRegistry {
    private val urlsBySlug = ConcurrentHashMap<String, String>()

    fun registerAll(games: List<GameDto>) {
        for (game in games) {
            val url = game.coverUrl ?: game.urlImageTitle ?: game.urlIcon
            if (!url.isNullOrBlank()) {
                urlsBySlug[game.slug] = url
            }
        }
    }

    fun resolve(slug: String?): String? = slug?.let { urlsBySlug[it] }
}

internal sealed interface RemoteImageState {
    data object Loading : RemoteImageState

    data class Success(val bitmap: ImageBitmap) : RemoteImageState

    data object Error : RemoteImageState
}

internal object RemoteImageCache {
    private const val MAX_MEMORY_KB = 24 * 1024
    private const val MAX_IMAGE_BYTES = 5 * 1024 * 1024
    private const val MAX_DISK_CACHE_BYTES = 100L * 1024L * 1024L
    private const val MAX_DECODE_DIM = 1024

    private val httpClient: OkHttpClient by lazy {
        NetworkClientProvider.clientWithTimeouts(15, 20)
    }

    private val inFlightLocks = ConcurrentHashMap<String, Mutex>()

    private val memoryCache =
        object : LruCache<String, ImageBitmap>(MAX_MEMORY_KB) {
            override fun sizeOf(
                key: String,
                value: ImageBitmap,
            ): Int = ((value.width.toLong() * value.height.toLong() * 4L) / 1024L).toInt().coerceAtLeast(1)
        }

    fun getFromMemory(url: String): ImageBitmap? = memoryCache.get(url)

    suspend fun load(
        context: Context,
        url: String,
        widthHint: Int = 640,
    ): ImageBitmap? {
        val resolved = IpfsImageUrlResolver.resolve(url, widthHint)
        val candidateUrls =
            listOfNotNull(resolved.primaryUrl, resolved.fallbackUrl)
                .filter { NetworkClientProvider.isHttpsUrl(it) }
                .distinct()
        if (candidateUrls.isEmpty()) return null
        memoryCache.get(url)?.let { return it }
        val lock = inFlightLocks.computeIfAbsent(url) { Mutex() }
        return try {
            lock.withLock {
                memoryCache.get(url)?.let { return@withLock it }
                withContext(Dispatchers.IO) {
                    runCatching {
                        val cacheDir = File(context.cacheDir, "image_cache").apply { mkdirs() }
                        val cacheFile = File(cacheDir, sha256(url))

                        if (cacheFile.exists() && cacheFile.length() > 0L) {
                            cacheFile.setLastModified(System.currentTimeMillis())
                            decodeSampledFile(cacheFile)?.asImageBitmap()?.also { bmp ->
                                memoryCache.put(url, bmp)
                                return@runCatching bmp
                            }
                        }

                        val tmp = File(cacheDir, "${cacheFile.name}.tmp")
                        var downloadedOk = false
                        for (candidateUrl in candidateUrls) {
                            val req = Request.Builder().url(candidateUrl).build()
                            val attemptOk =
                                try {
                                    httpClient.newCall(req).execute().use { resp ->
                                        if (!resp.isSuccessful) return@use false
                                        val body = resp.body ?: return@use false
                                        if (body.contentLength() > MAX_IMAGE_BYTES) return@use false
                                        streamToFileBounded(body.byteStream(), tmp, MAX_IMAGE_BYTES)
                                    }
                                } catch (_: Throwable) {
                                    tmp.delete()
                                    false
                                }
                            if (attemptOk) {
                                downloadedOk = true
                                break
                            }
                            tmp.delete()
                        }
                        if (!downloadedOk) {
                            tmp.delete()
                            return@runCatching null
                        }
                        if (!tmp.renameTo(cacheFile)) {
                            tmp.copyTo(cacheFile, overwrite = true)
                            tmp.delete()
                        }
                        trimDiskCacheIfNeeded(cacheDir)
                        decodeSampledFile(cacheFile)?.asImageBitmap()?.also { bmp ->
                            memoryCache.put(url, bmp)
                        }
                    }.getOrNull()
                }
            }
        } finally {
            inFlightLocks.remove(url, lock)
        }
    }

    internal fun streamToFileBounded(
        input: java.io.InputStream,
        dest: File,
        maxBytes: Int,
    ): Boolean {
        val buf = ByteArray(16 * 1024)
        var total = 0L
        input.use { src ->
            dest.outputStream().use { out ->
                while (true) {
                    val read = src.read(buf)
                    if (read <= 0) break
                    total += read
                    if (total > maxBytes) {
                        return false
                    }
                    out.write(buf, 0, read)
                }
            }
        }
        return total > 0L
    }

    private fun decodeSampledFile(file: File): android.graphics.Bitmap? {
        val opts = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.absolutePath, opts)
        opts.inSampleSize = calculateInSampleSize(opts.outWidth, opts.outHeight)
        opts.inJustDecodeBounds = false
        return BitmapFactory.decodeFile(file.absolutePath, opts)
    }

    private fun calculateInSampleSize(
        width: Int,
        height: Int,
    ): Int {
        var inSampleSize = 1
        while (width / inSampleSize > MAX_DECODE_DIM || height / inSampleSize > MAX_DECODE_DIM) {
            inSampleSize *= 2
        }
        return inSampleSize
    }

    private fun trimDiskCacheIfNeeded(cacheDir: File) {
        val files = cacheDir.listFiles()?.filter { it.isFile && !it.name.endsWith(".tmp") } ?: return
        var totalSize = files.sumOf { it.length() }
        if (totalSize <= MAX_DISK_CACHE_BYTES) return
        val sortedByOldest = files.sortedBy { it.lastModified() }
        for (file in sortedByOldest) {
            if (totalSize <= MAX_DISK_CACHE_BYTES) break
            val len = file.length()
            if (file.delete()) {
                totalSize -= len
            }
        }
    }

    private fun sha256(input: String): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(input.toByteArray())
        return digest.joinToString("") { "%02x".format(it) }
    }
}

@Composable
fun GameCoverImage(
    slug: String?,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    coverUrl: String? = null,
    contentScale: ContentScale = ContentScale.Crop,
    shape: Shape = RectangleShape,
    backgroundColor: Color = GraphiteSurface,
    showBorder: Boolean = true,
    widthHint: Int = 640,
) {
    val context = LocalContext.current
    val resolvedUrl = coverUrl?.takeIf { it.isNotBlank() } ?: CoverUrlRegistry.resolve(slug)

    val state by produceState<RemoteImageState>(
        initialValue =
            resolvedUrl
                ?.let { RemoteImageCache.getFromMemory(it) }
                ?.let { RemoteImageState.Success(it) }
                ?: if (resolvedUrl.isNullOrBlank()) RemoteImageState.Error else RemoteImageState.Loading,
        resolvedUrl,
    ) {
        if (resolvedUrl.isNullOrBlank()) {
            value = RemoteImageState.Error
            return@produceState
        }
        RemoteImageCache.getFromMemory(resolvedUrl)?.let {
            value = RemoteImageState.Success(it)
            return@produceState
        }
        value = RemoteImageState.Loading
        val loaded = RemoteImageCache.load(context, resolvedUrl, widthHint)
        value = if (loaded != null) RemoteImageState.Success(loaded) else RemoteImageState.Error
    }

    Box(
        modifier =
            modifier
                .clip(shape)
                .background(backgroundColor)
                .then(if (showBorder) Modifier.border(1.dp, CharcoalBorder, shape) else Modifier),
        contentAlignment = Alignment.Center,
    ) {
        when (val current = state) {
            is RemoteImageState.Success -> {
                Image(
                    bitmap = current.bitmap,
                    contentDescription = contentDescription,
                    contentScale = contentScale,
                    modifier = Modifier.matchParentSize(),
                )
            }
            RemoteImageState.Loading -> {
                SkeletonBox(modifier = Modifier.matchParentSize(), shape = shape)
            }
            RemoteImageState.Error -> {
                Icon(
                    imageVector = Icons.Default.SportsEsports,
                    contentDescription = contentDescription,
                    tint = MutedGray,
                )
            }
        }
    }
}
