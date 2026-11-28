package dog.bald.arcade.ui.screens

import dog.bald.arcade.data.GameDto
import dog.bald.arcade.data.RoomDto
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MainShellViewModelTest {
    @Test
    fun mainShellViewModel_updatesStateAtomically() {
        val vm = MainShellViewModel()
        assertTrue(vm.uiState.value.isInitialLoading)

        val game = GameDto(id = "g1", slug = "dino", title = "Cadillacs", system = "cps1", romFilename = "dino.zip", ipfsCid = "cid", sha256 = "abc", crc32 = "12345678")
        vm.update { it.copy(isInitialLoading = false, games = listOf(game)) }

        assertFalse(vm.uiState.value.isInitialLoading)
        assertEquals(1, vm.uiState.value.games.size)
        assertEquals("dino", vm.uiState.value.games.first().slug)
    }

    @Test
    fun roomLobbyViewModel_resetsOnlyWhenRoomIdChanges() {
        val vm = RoomLobbyViewModel()
        val room1 = RoomDto(id = "r1", code = "1234A", hostId = "u1", gameId = "g1", mode = "online", status = "waiting", maxPlayers = 2)
        val room2 = RoomDto(id = "r2", code = "5678B", hostId = "u2", gameId = "g1", mode = "online", status = "waiting", maxPlayers = 2)

        vm.initIfNeeded(room1)
        vm.setPeerPings(mapOf("0" to 24))
        vm.initIfNeeded(room1)
        assertEquals(24, vm.uiState.value.peerPingsMs["0"])

        vm.initIfNeeded(room2)
        assertTrue(vm.uiState.value.peerPingsMs.isEmpty())
        assertEquals("r2", vm.uiState.value.room?.id)
    }
}
