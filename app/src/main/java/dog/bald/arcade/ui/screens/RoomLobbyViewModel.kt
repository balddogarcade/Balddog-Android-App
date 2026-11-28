package dog.bald.arcade.ui.screens

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dog.bald.arcade.data.RoomDto
import dog.bald.arcade.data.RoomMessageDto
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class RoomLobbyUiState(
    val room: RoomDto? = null,
    val messages: List<RoomMessageDto> = emptyList(),
    val peerPingsMs: Map<String, Int?> = emptyMap(),
)

/**
 * ViewModel para [RoomLobbyScreen] que conserva mensajes, estado de sala y pings
 * sin reiniciar corrutinas de red en recomposiciones menores.
 */
class RoomLobbyViewModel : ViewModel() {
    private val _uiState = MutableStateFlow(RoomLobbyUiState())
    val uiState: StateFlow<RoomLobbyUiState> = _uiState.asStateFlow()

    fun initIfNeeded(initialRoom: RoomDto) {
        _uiState.update { current ->
            if (current.room?.id == initialRoom.id) current else RoomLobbyUiState(room = initialRoom)
        }
    }

    fun setRoom(room: RoomDto) {
        _uiState.update { it.copy(room = room) }
    }

    fun setMessages(messages: List<RoomMessageDto>) {
        _uiState.update { it.copy(messages = messages) }
    }

    fun setPeerPings(pings: Map<String, Int?>) {
        _uiState.update { it.copy(peerPingsMs = pings) }
    }

    fun launchInScope(block: suspend () -> Unit) {
        viewModelScope.launch { block() }
    }
}
