package dog.bald.arcade.ui.screens

import android.app.Application
import android.content.Context
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dog.bald.arcade.data.AppUpdateInfo
import dog.bald.arcade.data.AppUpdateManager
import dog.bald.arcade.data.AppUpdateState
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import java.io.File

/**
 * Mantiene el ciclo de vida de [AppUpdateManager] en [viewModelScope] para evitar
 * que el progreso o descarga de actualizaciones OTA se cancele al cambiar de pestaña.
 */
class ProfileViewModel(
    application: Application,
) : AndroidViewModel(application) {
    private val updateManager = AppUpdateManager(application.applicationContext)

    val updateState: StateFlow<AppUpdateState> = updateManager.state

    fun checkForUpdatesIfIdle() {
        if (updateState.value is AppUpdateState.Idle) {
            checkForUpdates()
        }
    }

    fun checkForUpdates() {
        viewModelScope.launch {
            updateManager.checkForUpdates()
        }
    }

    fun downloadAndVerify(info: AppUpdateInfo) {
        viewModelScope.launch {
            updateManager.downloadAndVerify(info)
        }
    }

    fun installApk(
        activityContext: Context,
        apkFile: File,
    ): Boolean = updateManager.installApk(activityContext, apkFile)
}
