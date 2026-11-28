package dog.bald.arcade.ui.screens

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dog.bald.arcade.data.GameDto
import dog.bald.arcade.data.GameRankingSummaryDto
import dog.bald.arcade.data.MatchHistoryDto
import dog.bald.arcade.data.MyHighScoreDto
import dog.bald.arcade.data.ProfileDto
import dog.bald.arcade.data.PublicProfileDto
import dog.bald.arcade.data.RoomDto
import dog.bald.arcade.data.UserGameStatDto
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class MainShellUiState(
    val isInitialLoading: Boolean = true,
    val games: List<GameDto> = emptyList(),
    val rooms: List<RoomDto> = emptyList(),
    val profile: ProfileDto? = null,
    val myHighScores: List<MyHighScoreDto> = emptyList(),
    val myMatchHistory: List<MatchHistoryDto> = emptyList(),
    val myGameStats: List<UserGameStatDto> = emptyList(),
    val myPublicProfile: PublicProfileDto? = null,
    val rankingSummaries: Map<String, GameRankingSummaryDto> = emptyMap(),
    val myFollowingIds: Set<String> = emptySet(),
)

/**
 * ViewModel para [MainShellScreen] que preserva el estado del catálogo, salas y perfil
 * entre recomposiciones y cambios de configuración.
 */
class MainShellViewModel : ViewModel() {
    private val _uiState = MutableStateFlow(MainShellUiState())
    val uiState: StateFlow<MainShellUiState> = _uiState.asStateFlow()

    fun update(transform: (MainShellUiState) -> MainShellUiState) {
        _uiState.update(transform)
    }

    fun launchAction(block: suspend () -> Unit) {
        viewModelScope.launch {
            block()
        }
    }
}
