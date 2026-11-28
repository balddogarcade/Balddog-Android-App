package dog.bald.arcade

import android.app.Application
import com.google.firebase.crashlytics.FirebaseCrashlytics
import dog.bald.arcade.data.AppUpdateManager
import dog.bald.arcade.diagnostics.AnalyticsHelper
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

class BalddogApplication : Application() {
    private val appScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    override fun onCreate() {
        super.onCreate()
        AnalyticsHelper.init(this)
        appScope.launch {
            runCatching { AppUpdateManager.cleanupStaleUpdateApks(cacheDir) }
        }
        runCatching {
            val crashlytics = FirebaseCrashlytics.getInstance()
            crashlytics.setCrashlyticsCollectionEnabled(!BuildConfig.DEBUG)
            crashlytics.setCustomKey("abi", "arm64-v8a")
            crashlytics.setCustomKey("version_name", BuildConfig.VERSION_NAME)
            crashlytics.setCustomKey("version_code", BuildConfig.VERSION_CODE)
        }
    }
}
