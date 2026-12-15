//! Wrapper seguro en Rust sobre `rc_runtime` de `rcheevos` para evaluar leaderboards desde RAM.

use std::cell::RefCell;
use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};

use crate::CoreError;

const RC_OK: c_int = 0;
const RC_RUNTIME_EVENT_LBOARD_STARTED: u8 = 5;
const RC_RUNTIME_EVENT_LBOARD_CANCELED: u8 = 6;
const RC_RUNTIME_EVENT_LBOARD_UPDATED: u8 = 7;
const RC_RUNTIME_EVENT_LBOARD_TRIGGERED: u8 = 8;

#[repr(C)]
struct RcRuntimeEvent {
    id: u32,
    value: i32,
    event_type: u8,
}

#[repr(C)]
struct RcRuntimeOpaque {
    _unused: [u8; 0],
}

type ReadMemoryFn =
    unsafe extern "C" fn(address: u32, buffer: *mut u8, num_bytes: u32, ud: *mut c_void) -> u32;
type EventHandlerFn = unsafe extern "C" fn(runtime_event: *const RcRuntimeEvent);

extern "C" {
    fn rc_runtime_alloc() -> *mut RcRuntimeOpaque;
    fn rc_runtime_destroy(runtime: *mut RcRuntimeOpaque);
    fn rc_runtime_activate_lboard(
        runtime: *mut RcRuntimeOpaque,
        id: u32,
        memaddr: *const c_char,
        unused_l: *mut c_void,
        unused_funcs_idx: c_int,
    ) -> c_int;
    fn rc_runtime_do_frame(
        runtime: *mut RcRuntimeOpaque,
        event_handler: EventHandlerFn,
        read_memory: ReadMemoryFn,
        ud: *mut c_void,
        unused_l: *mut c_void,
    );
    fn rc_runtime_reset(runtime: *mut RcRuntimeOpaque);
}

thread_local! {
    static FRAME_EVENTS: RefCell<Vec<(u8, i32)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn on_runtime_event(ev: *const RcRuntimeEvent) {
    if ev.is_null() {
        return;
    }
    let ev_ref = unsafe { &*ev };
    FRAME_EVENTS.with(|buf| {
        buf.borrow_mut().push((ev_ref.event_type, ev_ref.value));
    });
}

unsafe extern "C" fn on_read_memory(
    address: u32,
    buffer: *mut u8,
    num_bytes: u32,
    ud: *mut c_void,
) -> u32 {
    if buffer.is_null() || ud.is_null() || num_bytes == 0 {
        return 0;
    }
    let ram = unsafe { &*(ud as *const &[u8]) };
    let start = address as usize;
    let count = num_bytes as usize;
    let end = match start.checked_add(count) {
        Some(e) if e <= ram.len() => e,
        _ => {
            unsafe { std::ptr::write_bytes(buffer, 0, count) };
            return 0;
        }
    };
    unsafe {
        std::ptr::copy_nonoverlapping(ram[start..end].as_ptr(), buffer, count);
    }
    num_bytes
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LeaderboardFrameOutput {
    pub active: bool,
    pub current_score: u64,
    pub triggered_score: Option<u64>,
}

/// Evaluador de un leaderboard `rcheevos` sobre `RETRO_MEMORY_SYSTEM_RAM`.
pub struct LeaderboardEngine {
    runtime: *mut RcRuntimeOpaque,
    active: bool,
    current_score: u64,
}

// SAFETY: `LeaderboardEngine` solo se usa en el hilo de emulación que lo posee.
unsafe impl Send for LeaderboardEngine {}

impl LeaderboardEngine {
    pub fn new(lboard_def: &str) -> Result<Self, CoreError> {
        let c_def = CString::new(lboard_def)
            .map_err(|e| CoreError::Init(format!("Definición de leaderboard inválida: {e}")))?;

        let runtime = unsafe { rc_runtime_alloc() };
        if runtime.is_null() {
            return Err(CoreError::Init("No se pudo asignar rc_runtime".into()));
        }

        let rc = unsafe {
            rc_runtime_activate_lboard(runtime, 1, c_def.as_ptr(), std::ptr::null_mut(), 0)
        };
        if rc != RC_OK {
            unsafe { rc_runtime_destroy(runtime) };
            return Err(CoreError::Init(format!(
                "Error activando leaderboard rcheevos (código {rc})"
            )));
        }

        Ok(Self {
            runtime,
            active: false,
            current_score: 0,
        })
    }

    pub fn reset(&mut self) {
        unsafe { rc_runtime_reset(self.runtime) };
        self.active = false;
        self.current_score = 0;
    }

    pub fn evaluate_frame(&mut self, system_ram: &[u8]) -> LeaderboardFrameOutput {
        FRAME_EVENTS.with(|buf| buf.borrow_mut().clear());

        let mut ram_slice: &[u8] = system_ram;
        let ud = (&mut ram_slice as *mut &[u8]) as *mut c_void;
        unsafe {
            rc_runtime_do_frame(
                self.runtime,
                on_runtime_event,
                on_read_memory,
                ud,
                std::ptr::null_mut(),
            );
        }

        let mut triggered_score = None;
        FRAME_EVENTS.with(|buf| {
            for (ev_type, value) in buf.borrow().iter().copied() {
                let score = value.max(0) as u64;
                match ev_type {
                    RC_RUNTIME_EVENT_LBOARD_STARTED => {
                        self.active = true;
                        self.current_score = score;
                    }
                    RC_RUNTIME_EVENT_LBOARD_UPDATED => {
                        self.current_score = score;
                    }
                    RC_RUNTIME_EVENT_LBOARD_TRIGGERED => {
                        self.active = false;
                        self.current_score = score;
                        triggered_score = Some(score);
                    }
                    RC_RUNTIME_EVENT_LBOARD_CANCELED => {
                        self.active = false;
                        self.current_score = 0;
                    }
                    _ => {}
                }
            }
        });

        LeaderboardFrameOutput {
            active: self.active,
            current_score: self.current_score,
            triggered_score,
        }
    }
}

impl Drop for LeaderboardEngine {
    fn drop(&mut self) {
        if !self.runtime.is_null() {
            unsafe { rc_runtime_destroy(self.runtime) };
            self.runtime = std::ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_start_update_and_trigger_from_ram() {
        // STA cuando RAM[0]==1, CAN cuando RAM[0]==2, SUB cuando RAM[0]==3, VAL = uint16 LE en 0x04
        let mut engine = LeaderboardEngine::new("STA:0xH00=1::CAN:0xH00=2::SUB:0xH00=3::VAL:0x 04")
            .expect("debe parsear leaderboard válido");

        let mut ram = [0u8; 16];
        // Frame 1: estado idle
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // Frame 2: inicia partida con 250 puntos
        ram[0] = 1;
        ram[4] = 250;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 250);

        // Frame 3: sube puntaje a 500
        ram[0] = 0;
        ram[4] = 0xF4;
        ram[5] = 0x01;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 500);

        // Frame 4: Game Over -> submit
        ram[0] = 3;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(500));
    }

    #[test]
    fn canceling_leaderboard_clears_active_and_current_score() {
        let mut engine = LeaderboardEngine::new("STA:0xH00=1::CAN:0xH00=2::SUB:0xH00=3::VAL:0x 04")
            .expect("debe parsear leaderboard válido");

        let mut ram = [0u8; 16];
        // Frame 1: idle (para que rcheevos arme la transición de inicio)
        assert!(!engine.evaluate_frame(&ram).active);

        ram[0] = 1;
        ram[4] = 0x50;
        let started = engine.evaluate_frame(&ram);
        assert!(started.active);
        assert_eq!(started.current_score, 0x50);

        ram[0] = 2; // Cancel condition
        let canceled = engine.evaluate_frame(&ram);
        assert!(!canceled.active);
        assert_eq!(canceled.current_score, 0);
        assert_eq!(canceled.triggered_score, None);
    }

    #[test]
    fn evaluates_captcomm_bcd_word_swapped_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xHA855=1_0xHAA7D>0::CAN:0=1::SUB:0xHA855=0::VAL:A:b0x AA74*10000_M:b0x AA76",
        )
        .expect("captcomm lboard válido");

        let mut ram = vec![0u8; 0x10000];
        // Boot idle
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);

        // Stage 1 active: P1 active=1, lives=2, score=12,340 -> [0x01, 0x00, 0x40, 0x23]
        ram[0xA855] = 1;
        ram[0xAA7D] = 2;
        ram[0xAA74] = 0x01;
        ram[0xAA75] = 0x00;
        ram[0xAA76] = 0x40;
        ram[0xAA77] = 0x23;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 12340);

        // Game Over: P1 active=0
        ram[0xA855] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(12340));
    }

    #[test]
    fn evaluates_uccops_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH14E3B>0_0xH14E3B<=10_0xH1117E>0_0xH1117E<=100_0xH14DDA=1::CAN:0=1::SUB:0xH14E3B=0_0xH1117E=0::VAL:A:b0xH14E37*1000000_A:b0xH14E36*10000_A:b0xH14E35*100_M:b0xH14E34",
        )
        .expect("uccops lboard válido");

        let mut ram = vec![0u8; 155688];
        // 1. Boot RAM Test: Vidas=121, Energía=127 -> bloqueado por <=10 y <=100
        ram[0x14E3B] = 121;
        ram[0x1117E] = 127;
        ram[0x14DDA] = 1;
        let out = engine.evaluate_frame(&ram);
        assert!(
            !out.active,
            "No debe activar durante el RAM test de arranque"
        );
        assert_eq!(out.triggered_score, None);

        // 2. Attract Mode Demo: Vidas=3, Energía=100, 0x14DDA=0 -> bloqueado por 0x14DDA=1
        ram[0x14E3B] = 3;
        ram[0x1117E] = 100;
        ram[0x14DDA] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active, "No debe activar durante el modo demo/attract");
        assert_eq!(out.triggered_score, None);

        // 3. Inicio de partida real: 2 vidas, 100 de energía, 0x14DDA=1, 4040 puntos (0x40, 0x40 en LE BCD)
        ram[0x14E3B] = 2; // P1 Lives (MAME 0xE3E3B)
        ram[0x1117E] = 100; // P1 Energy (MAME 0xE017E)
        ram[0x14DDA] = 1; // Work RAM active-game flag
        ram[0x14E34] = 0x40;
        ram[0x14E35] = 0x40;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 4040);
        assert_eq!(out.triggered_score, None);

        // 4. Combate: sube puntaje a 12,340, energía baja a 50
        ram[0x14E34] = 0x40;
        ram[0x14E35] = 0x23;
        ram[0x14E36] = 0x01;
        ram[0x1117E] = 50;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 12340);
        assert_eq!(out.triggered_score, None);

        // 5. Muerte de vida 1: energía llega a 0 brevemente, pero todavía tiene 1 vida en reserva
        ram[0x1117E] = 0;
        ram[0x14E3B] = 1;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active, "No debe disparar SUB mientras queden vidas");
        assert_eq!(out.triggered_score, None);

        // 6. Reaparece en vida 2: energía recargada a 100
        ram[0x1117E] = 100;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 12340);

        // 7. Game Over: pierde última vida (vidas=0, energía=0)
        ram[0x14E3B] = 0;
        ram[0x1117E] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(12340));
    }

    #[test]
    fn evaluates_dino_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xHB274=1_0xH84D1=12::CAN:0=1::SUB:0xH84D1=16::VAL:A:b0x B374*10000_M:b0x B376",
        )
        .expect("dino lboard válido");

        let mut ram = vec![0u8; 0x10000];
        // 1. Boot idle y selección de personaje: kStep=0x04, 0xB274=0
        ram[0x84D1] = 0x04;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Stage 1 comienza: 0xB274=1, kStep=0x0C (12), Score=12,340 -> [0x01, 0x00, 0x40, 0x23]
        ram[0xB274] = 1;
        ram[0x84D1] = 0x0C;
        ram[0xB374] = 0x01;
        ram[0xB375] = 0x00;
        ram[0xB376] = 0x40;
        ram[0xB377] = 0x23;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 12340);
        assert_eq!(out.triggered_score, None);

        // 3. Combate / pérdida de vida intermedia: 0xB274=1 y kStep=0x0C se mantienen estables
        let out = engine.evaluate_frame(&ram);
        assert!(out.active, "No debe disparar SUB mientras siga en partida");
        assert_eq!(out.current_score, 12340);
        assert_eq!(out.triggered_score, None);

        // 4. Game Over / Continue: kStep=0x10 (16)
        ram[0x84D1] = 0x10;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(12340));
    }

    #[test]
    fn evaluates_simpsons_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH1050=1::CAN:0=1::SUB:0xH1050=0::VAL:A:b0xH11D4*100_M:b0xH11D5",
        )
        .expect("simpsons lboard válido");

        let mut ram = vec![0u8; 22530];
        // 1. Boot / Attract: 0x1050=0
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0x1050=1, puntaje=9 (0x00, 0x09)
        ram[0x1050] = 1;
        ram[0x11D4] = 0x00;
        ram[0x11D5] = 0x09;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 9);

        // 3. Supera 9 -> 10 en BCD (0x00, 0x10) y luego 123 (0x01, 0x23)
        ram[0x11D5] = 0x10;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 10);

        ram[0x11D4] = 0x01;
        ram[0x11D5] = 0x23;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 123);

        // 4. Game Over / Continue: 0x1050=0 -> dispara SUB con 123
        ram[0x1050] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(123));
    }

    #[test]
    fn evaluates_ddragon2_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH0026=1::CAN:0=1::SUB:0xH0026=0::VAL:A:b0xH03EC*100_M:b0xH03EB",
        )
        .expect("ddragon2 lboard válido");

        let mut ram = vec![0u8; 22656];
        // 1. Boot / Attract: 0x0026=0, aunque 0x03ED tenga datos de estado (ej. 0x50)
        ram[0x03ED] = 0x50;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0x0026=1, puntaje=1100 (0x03EC=0x11, 0x03EB=0x00)
        ram[0x0026] = 1;
        ram[0x03EC] = 0x11;
        ram[0x03EB] = 0x00;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 1100);
        assert_eq!(out.triggered_score, None);

        // 3. Game Over / Continue: 0x0026=0 -> dispara SUB con 1100 (sin contaminación de 0x03ED)
        ram[0x0026] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(1100));
    }

    #[test]
    fn evaluates_mslug3_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xHED5C=1::CAN:0=1::SUB:0xHED5C=0::VAL:A:b0xHED19*1000000_A:b0xHED18*10000_A:b0xHED1B*100_M:b0xHED1A",
        )
        .expect("mslug3 lboard válido");

        let mut ram = vec![0u8; 65536];
        // 1. Boot / Attract: 0xED5C=0
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0xED5C=1, puntaje=13500 (bcd4_sw @ 0xED18: [01, 00, 00, 35])
        ram[0xED5C] = 1;
        ram[0xED18] = 0x01;
        ram[0xED19] = 0x00;
        ram[0xED1A] = 0x00;
        ram[0xED1B] = 0x35;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 13500);
        assert_eq!(out.triggered_score, None);

        // 3. Game Over / Continue: 0xED5C=0 -> dispara SUB con 13500
        ram[0xED5C] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(13500));
    }

    #[test]
    fn evaluates_snowbros_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH0036=1_0xH15A6=0::CAN:0=1::SUB:0xH0036=0::VAL:A:b0x 1580*10000_M:b0x 1582",
        )
        .expect("snowbros lboard válido");

        let mut ram = vec![0u8; 32768];
        // 1. Boot / Demo: aunque 0x0036=1, 0x15A6=1 impide activar STA en demos
        ram[0x0036] = 1;
        ram[0x15A6] = 1;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida real: 0x0036=1 y 0x15A6=0
        ram[0x15A6] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 0);

        // 3. Progreso en partida: puntaje=10450 (bcd4_sw @ 0x1580..0x1583 = [0x01, 0x00, 0x50, 0x04])
        ram[0x1580] = 0x01;
        ram[0x1581] = 0x00;
        ram[0x1582] = 0x50;
        ram[0x1583] = 0x04;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 10450);
        assert_eq!(out.triggered_score, None);

        // 4. Game Over / Continue: 0x0036=0 -> dispara SUB con 10450
        ram[0x0036] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(10450));
    }

    #[test]
    fn evaluates_tumblep_lifecycle_leaderboard() {
        let mut engine =
            LeaderboardEngine::new("STA:0xH040D=1::CAN:0=1::SUB:0xH040D=0::VAL:b0x 3D04")
                .expect("tumblep lboard válido");

        let mut ram = vec![0u8; 32768];
        // 1. Boot / Attract: 0x040D=0, aunque 0x3D02 tenga 0x08
        ram[0x3D02] = 0x08;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0x040D=1, puntaje=8800 (0x3D04..0x3D05 = [0x00, 0x88] little-endian BCD)
        ram[0x040D] = 1;
        ram[0x3D04] = 0x00;
        ram[0x3D05] = 0x88;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 8800);
        assert_eq!(out.triggered_score, None);

        // 3. Game Over / Continue: 0x040D=0 -> dispara SUB con 8800
        ram[0x040D] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(8800));
    }

    #[test]
    fn evaluates_tmnt2_lifecycle_leaderboard() {
        let mut engine =
            LeaderboardEngine::new("STA:0xH00B7=1_0xH00B0=1::CAN:0=1::SUB:0xH00B0=0::VAL:b0x 0104")
                .expect("tmnt2 lboard válido");

        let mut ram = vec![0u8; 43136];
        // 1. Boot / Attract / Demo: 0x00B0=1 pero 0x00B7=0 no activa STA
        ram[0x00B0] = 1;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0x00B7=1 y 0x00B0=1, puntaje=5 (0x0005 BCD)
        ram[0x00B7] = 1;
        ram[0x0104] = 0x05;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 5);
        assert_eq!(out.triggered_score, None);

        // 3. Supera 9 -> 26 en BCD (0x26)
        ram[0x0104] = 0x26;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 26);

        // 4. Game Over: 0x00B0=0 -> dispara SUB con 26
        ram[0x00B0] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(26));
    }

    #[test]
    fn evaluates_tmnt_lifecycle_leaderboard() {
        let mut engine =
            LeaderboardEngine::new("STA:0xH00B6=1_0xH00A0=1::CAN:0=1::SUB:0xH00A0=0::VAL:b0x 0104")
                .expect("tmnt lboard válido");

        let mut ram = vec![0u8; 22528];
        // 1. Boot / Attract / Demo: 0x00A0=1 pero 0x00B6=0 no activa STA
        ram[0x00A0] = 1;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0x00B6=1 y 0x00A0=1, puntaje=9
        ram[0x00B6] = 1;
        ram[0x0104] = 0x09;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 9);

        // 3. Supera 9 -> 12 en BCD (0x12)
        ram[0x0104] = 0x12;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 12);
        assert_eq!(out.triggered_score, None);

        // 4. Game Over: 0x00A0=0 -> dispara SUB con 12
        ram[0x00A0] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(12));
    }

    #[test]
    fn evaluates_snowbro2_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH00DE=1::CAN:0=1::SUB:0xH00DE=2::VAL:A:b0x 00DA*10000_M:b0x 00DC",
        )
        .expect("snowbro2 lboard válido");

        let mut ram = vec![0u8; 86528];
        // 1. Boot / Attract / Tutorial: 0x00DE=0
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0x00DE=1, puntaje=3540 ([00, 00, 40, 35] word-swapped BCD)
        ram[0x00DE] = 1;
        ram[0x00DC] = 0x40;
        ram[0x00DD] = 0x35;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 3540);
        assert_eq!(out.triggered_score, None);

        // 3. Continue / Game Over: 0x00DE=2 -> dispara SUB con 3540
        ram[0x00DE] = 2;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(3540));
    }

    #[test]
    fn evaluates_pbobble_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH26E4=1::CAN:0=1::SUB:0xH26E4=0::VAL:A:0x 7058*65536_M:0x 705A",
        )
        .expect("pbobble lboard válido");

        let mut ram = vec![0u8; 614404];
        // 1. Boot / Title: 0x26E4=0
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // 2. Inicio de partida: 0x26E4=1, puntaje=39570 (0x00009A92 -> word-swapped [00, 00, 92, 9A])
        ram[0x26E4] = 1;
        ram[0x705A] = 0x92;
        ram[0x705B] = 0x9A;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 39570);
        assert_eq!(out.triggered_score, None);

        // 3. Game Over: 0x26E4=0 -> dispara SUB con 39570
        ram[0x26E4] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(39570));
    }

    #[test]
    fn evaluates_pang_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH000A=1_0xH1B50=1::CAN:0=1::SUB:0xH000A=0::VAL:A:b0xH023D*100000_A:b0xH023E*1000_M:b0xH023F*10",
        )
        .expect("pang lboard válido");

        let mut ram = vec![0u8; 22528];
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // Partida activa: 0x000A=1, 0x1B50=1, 0x023C=1 (byte adyacente ajeno al score), puntaje = 39350 (BCD 0x00, 0x39, 0x35 * 10)
        ram[0x000A] = 1;
        ram[0x1B50] = 1;
        ram[0x023C] = 0x01;
        ram[0x023E] = 0x39;
        ram[0x023F] = 0x35;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 39350);
        assert_eq!(out.triggered_score, None);

        // Game Over: 0x000A=0 -> dispara SUB con 39350
        ram[0x000A] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(39350));
    }

    #[test]
    fn evaluates_atetris_lifecycle_leaderboard() {
        let mut engine = LeaderboardEngine::new(concat!(
            "STA:0xH10C2=1::CAN:0=1::SUB:0xH10C2=0::VAL:",
            "Q:0xH0D92>=48_Q:0xH0D94=13_B:v48_M:0xH0D92",
            "$Q:0xH0D92>=48_Q:0xH0D94>=48_Q:0xH0D96=13_A:0xH0D92*10_B:v480_B:v48_M:0xH0D94",
            "$Q:0xH0D92>=48_Q:0xH0D96>=48_Q:0xH0D98=13_A:0xH0D92*100_B:v4800_A:0xH0D94*10_B:v480_B:v48_M:0xH0D96",
            "$Q:0xH0D92>=48_Q:0xH0D98>=48_Q:0xH0D9A=13_A:0xH0D92*1000_B:v48000_A:0xH0D94*100_B:v4800_A:0xH0D96*10_B:v480_B:v48_M:0xH0D98",
            "$Q:0xH0D92>=48_Q:0xH0D9A>=48_Q:0xH0D9C=13_A:0xH0D92*10000_B:v480000_A:0xH0D94*1000_B:v48000_A:0xH0D96*100_B:v4800_A:0xH0D98*10_B:v480_B:v48_M:0xH0D9A",
            "$Q:0xH0D92>=48_Q:0xH0D9C>=48_Q:0xH0D9E=13_A:0xH0D92*100000_B:v4800000_A:0xH0D94*10000_B:v480000_A:0xH0D96*1000_B:v48000_A:0xH0D98*100_B:v4800_A:0xH0D9A*10_B:v480_B:v48_M:0xH0D9C"
        ))
        .expect("atetris lboard válido");

        let mut ram = vec![0x0Du8; 8448];
        ram[0x10C2] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // Partida activa: 0x10C2=1, puntaje = 127 ("127" en 0x0D92, 0x0D94, 0x0D96)
        ram[0x10C2] = 1;
        ram[0x0D92] = b'1';
        ram[0x0D94] = b'2';
        ram[0x0D96] = b'7';
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 127);
        assert_eq!(out.triggered_score, None);

        // Game Over: 0x10C2=0 -> dispara SUB con 127
        ram[0x10C2] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(127));
    }

    #[test]
    fn evaluates_tetrisp_lifecycle_leaderboard() {
        let lboard = "STA:0xH0C11C>=2_0xH0C11C<=3::CAN:0=1::SUB:0xH0C11C=0::VAL:0xX0CC98";
        let mut engine = LeaderboardEngine::new(lboard).expect("tetrisp lboard válido");

        let mut ram = vec![0u8; 1041664];
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // POST / RAM test de arranque (0x55 en toda la RAM -> 0x55555555 = 1,431,655,765)
        ram[0x0C11C] = 0x55;
        ram[0x0CC98..0x0CC9C].copy_from_slice(&0x5555_5555u32.to_le_bytes());
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // Limpieza tras POST
        ram[0x0C11C] = 0;
        ram[0x0CC98..0x0CC9C].copy_from_slice(&0u32.to_le_bytes());
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);

        // Partida activa en Puzzle Mode (0x0C11C=3), puntaje = 63600 (u32_le en 0x0CC98)
        ram[0x0C11C] = 3;
        ram[0x0CC98..0x0CC9C].copy_from_slice(&63600u32.to_le_bytes());
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 63600);
        assert_eq!(out.triggered_score, None);

        // Game Over: 0x0C11C=0 -> dispara SUB con 63600
        ram[0x0C11C] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(63600));

        // Partida activa en Normal Mode (0x0C11C=2), puntaje = 100
        let mut engine_normal = LeaderboardEngine::new(lboard).expect("tetrisp lboard válido");
        ram[0x0C11C] = 0;
        let _ = engine_normal.evaluate_frame(&ram);
        ram[0x0C11C] = 2;
        ram[0x0CC98..0x0CC9C].copy_from_slice(&100u32.to_le_bytes());
        let out = engine_normal.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 100);
        assert_eq!(out.triggered_score, None);

        // Game Over en Normal Mode: 0x0C11C=0 -> dispara SUB con 100
        ram[0x0C11C] = 0;
        let out = engine_normal.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(100));
    }

    #[test]
    fn parses_all_cps_family_leaderboard_expressions() {
        let defs = [
            "STA:0xHB274=1_0xH84D1=12::CAN:0=1::SUB:0xH84D1=16::VAL:A:b0x B374*10000_M:b0x B376",
            "STA:0xH8568=1::CAN:0=1::SUB:0xH8568=0::VAL:A:b0x 85EC*10000_M:b0x 85EE",
            "STA:0xHAC54=1::CAN:0=1::SUB:0xHAC54=0::VAL:A:b0x AC8C*10000_M:b0x AC8E",
            "STA:0xH8F22=1::CAN:0=1::SUB:0xH8F22=0::VAL:A:b0x 12C2*10000_M:b0x 12C4",
            "STA:0xH5AE1=1::CAN:0=1::SUB:0xH5AE1=0::VAL:A:b0x 5BAA*10000_M:b0x 5BAC",
            "STA:0xH8753=255_0xH86C8=1::CAN:0=1::SUB:0xH86C8=0::VAL:A:b0x 8748*10000_M:b0x 874A",
            "STA:0xHFDAE=2_0xH8155=1::CAN:0=1::SUB:0xHFDAE!=2::VAL:A:b0x 81B6*10000_M:b0x 81B8",
            "STA:0xH0036=1::CAN:0=1::SUB:0xH0036=0::VAL:A:b0xH0D70*1000000_A:b0xH0D71*10000_A:b0xH0D72*100_M:b0xH0D73",
            "STA:0xH004C=1::CAN:0=1::SUB:0xH004C=0::VAL:A:b0x 0206*10000_M:b0x 0208",
            "STA:0xH0C87=1::CAN:0=1::SUB:0xH0C87=0::VAL:A:b0x 2000*10000_M:b0x 2002",
            "STA:0xH7892=1_0xH000B=1::CAN:0=1::SUB:0xH000B=0::VAL:A:b0x 62CE*10000_M:b0x 62D0",
            "STA:0xH13595=1::CAN:0=1::SUB:0xH13595=0::VAL:A:b0x 135B2*10000_M:b0x 135B4",
            "STA:0xH834A=1::CAN:0=1::SUB:0xH834A=0::VAL:A:b0x 834C*10000_M:b0x 834E",
            "STA:0xH040D=1::CAN:0=1::SUB:0xH040D=0::VAL:b0x 3D04",
            "STA:0xH06CF=1_0xH02D4=1::CAN:0=1::SUB:0xH06CF=0::VAL:A:b0x 07F2*10000_M:b0x 07F4",
            "STA:0xH14E3B>0_0xH14E3B<=10_0xH1117E>0_0xH1117E<=100_0xH14DDA=1::CAN:0=1::SUB:0xH14E3B=0_0xH1117E=0::VAL:A:b0xH14E37*1000000_A:b0xH14E36*10000_A:b0xH14E35*100_M:b0xH14E34",
            "STA:0xH0026=1::CAN:0=1::SUB:0xH0026=0::VAL:A:b0xH03EC*100_M:b0xH03EB",
            "STA:0xH1050=1::CAN:0=1::SUB:0xH1050=0::VAL:A:b0xH11D4*100_M:b0xH11D5",
            "STA:0xH5B39=5::CAN:0=1::SUB:0xH5B39!=5::VAL:A:b0x 3214*10000_M:b0x 3216",
            "STA:0xHED5C=1::CAN:0=1::SUB:0xHED5C=0::VAL:A:b0xHF04C*1000000_A:b0xHF04D*10000_A:b0xHF04E*100_M:b0xHF04F",
            "STA:0xHDE8E=1::CAN:0=1::SUB:0xHDE8E=0::VAL:A:b0x 0810*10000_M:b0x 0812",
            "STA:0xH00B7=1_0xH00B0=1::CAN:0=1::SUB:0xH00B0=0::VAL:b0x 0104",
            "STA:0xH00B6=1_0xH00A0=1::CAN:0=1::SUB:0xH00A0=0::VAL:b0x 0104",
            "STA:0xH00DE=1::CAN:0=1::SUB:0xH00DE=2::VAL:A:b0x 00DA*10000_M:b0x 00DC",
            "STA:0xH26E4=1::CAN:0=1::SUB:0xH26E4=0::VAL:A:0x 7058*65536_M:0x 705A",
            "STA:0xH218E0>=1::CAN:0=1::SUB:0xH218E0=0::VAL:A:b0x 21884*100000_M:b0x 21886*10", // aburner2
            "STA:0xH001B=1::CAN:0=1::SUB:0xH001B=0::VAL:A:b0xH0033*100000_A:b0xH0032*1000_M:b0xH0035*10", // darkseal
            "STA:0xH0821=2_0xH08A3=48::CAN:0=1::SUB:0xH0821=0::VAL:Q:0xH08A1>9_Q:0xH08A2<=9_M:0xH08A2*10$Q:0xH08A0>9_Q:0xH08A1<=9_Q:0xH08A2<=9_A:0xH08A1*100_M:0xH08A2*10$Q:0xH08A0<=9_Q:0xH08A1<=9_Q:0xH08A2<=9_A:0xH089E*100000_A:0xH089F*10000_A:0xH08A0*1000_A:0xH08A1*100_M:0xH08A2*10", // nrallyx
            "STA:0xH0050=16::CAN:0=1::SUB:0xH0050!=16::VAL:A:b0xH0030*100000_A:b0xH0032*1000_M:b0xH0034*10", // prehisle
            "STA:0xH8140=1_0xH92DC>1::CAN:0=1::SUB:0xH8140=0::VAL:A:b0x 915C*10000_M:b0x 915E", // slammast
            "STA:0xH7F8B=1::CAN:0=1::SUB:0xH7F8B=0::VAL:A:b0x 7F8C*10000_M:b0x 7F8E", // wof
        ];
        for def in defs {
            LeaderboardEngine::new(def).unwrap_or_else(|e| panic!("Falló {def}: {e}"));
        }
    }

    #[test]
    fn robocop_lifecycle_stays_active_until_game_over() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH5B39=5::CAN:0=1::SUB:0xH5B39!=5::VAL:A:b0x 3214*10000_M:b0x 3216",
        )
        .unwrap();
        let mut ram = vec![0u8; 0x10000];

        // 1. Attract / Boot (0x5B39 = 47)
        ram[0x5B39] = 47;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);

        // 2. Start (0x5B39 = 5)
        ram[0x5B39] = 5;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);

        // 3. Combate con 3800 pts
        ram[0x3217] = 0x38;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 3800);

        // 4. Aunque 0x04A1 caiga a 0 en medio de la partida, el tracker sigue activo hasta 4900
        ram[0x04A1] = 0;
        ram[0x3217] = 0x49;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 4900);

        // 5. Game Over real (0x5B39 = 47)
        ram[0x5B39] = 47;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(4900));
    }

    #[test]
    fn evaluates_tetrisp2_lifecycle_leaderboard() {
        let lboard = "STA:0xH0A0FE=1::CAN:0=1::SUB:0xH0A0FE=0::VAL:A:0x 0A216*65536_M:0x 0A218";
        let mut engine = LeaderboardEngine::new(lboard).expect("tetrisp2 lboard válido");

        let mut ram = vec![0u8; 0x10000];
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, None);

        // Partida activa con puntaje < 65536 (100)
        ram[0x0A0FE] = 1;
        ram[0x0A216..0x0A218].copy_from_slice(&0u16.to_le_bytes());
        ram[0x0A218..0x0A21A].copy_from_slice(&100u16.to_le_bytes());
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 100);
        assert_eq!(out.triggered_score, None);

        // Puntaje >= 65536: 100100 (0x00018704) en u32_sw: 0x0001 en 0x0A216, 0x8704 en 0x0A218
        ram[0x0A216..0x0A218].copy_from_slice(&0x0001u16.to_le_bytes());
        ram[0x0A218..0x0A21A].copy_from_slice(&0x8704u16.to_le_bytes());
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 100100);
        assert_eq!(out.triggered_score, None);

        // Game Over: 0x0A0FE=0 -> dispara SUB con 100100
        ram[0x0A0FE] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(100100));
    }

    #[test]
    fn evaluates_next_batch_games_lifecycle_leaderboards() {
        // aburner2: u32_sw BCD * 10 (30590 -> 0x21886..0x21888 = [0x90, 0x05] = 0590, 0x21884 = [0x03, 0x00] = 3)
        {
            let mut engine = LeaderboardEngine::new(
                "STA:0xH218E0>=1::CAN:0=1::SUB:0xH218E0=0::VAL:A:b0x 21884*100000_M:b0x 21886*10",
            )
            .unwrap();
            let mut ram = vec![0u8; 0x30000];
            assert!(!engine.evaluate_frame(&ram).active);
            ram[0x218E0] = 3;
            ram[0x21886..0x21888].copy_from_slice(&[0x59, 0x30]);
            let out = engine.evaluate_frame(&ram);
            assert!(out.active);
            assert_eq!(out.current_score, 30590);
            ram[0x218E0] = 0;
            assert_eq!(engine.evaluate_frame(&ram).triggered_score, Some(30590));
        }

        // darkseal: word-swapped BCD (0x0033=100k, 0x0032=1k, 0x0035=10), 0x0000=0x80 (128) active
        {
            let mut engine = LeaderboardEngine::new(
                "STA:0xH0000=128::CAN:0=1::SUB:O:0xH0000=136_O:0xH0000=0_0xH0000=192::VAL:A:b0xH0033*100000_A:b0xH0032*1000_M:b0xH0035*10",
            )
            .unwrap();
            let mut ram = vec![0u8; 0x10000];
            assert!(!engine.evaluate_frame(&ram).active);
            ram[0x0000] = 0x20; // character select
            assert!(!engine.evaluate_frame(&ram).active);
            ram[0x0000] = 0x80; // active gameplay (any character, e.g. 0x001B=0 Knight)
            ram[0x0035] = 0x90;
            let out = engine.evaluate_frame(&ram);
            assert!(out.active);
            assert_eq!(out.current_score, 900);
            ram[0x0033] = 0x25;
            ram[0x0032] = 0x14;
            ram[0x0035] = 0x89;
            let out = engine.evaluate_frame(&ram);
            assert!(out.active);
            assert_eq!(out.current_score, 2_514_890);
            ram[0x0000] = 0x88; // Game Over
            assert_eq!(engine.evaluate_frame(&ram).triggered_score, Some(2_514_890));
        }

        // nrallyx: tilemap digits at 0x089E..0x08A2 (1400 -> 0x08A0=1, 0x08A1=4, 0x08A2=0, 0x08A3=48)
        {
            let mut engine = LeaderboardEngine::new(
                "STA:0xH0821=2_0xH08A3=48::CAN:0=1::SUB:0xH0821=0::VAL:Q:0xH08A1>9_Q:0xH08A2<=9_M:0xH08A2*10$Q:0xH08A0>9_Q:0xH08A1<=9_Q:0xH08A2<=9_A:0xH08A1*100_M:0xH08A2*10$Q:0xH08A0<=9_Q:0xH08A1<=9_Q:0xH08A2<=9_A:0xH089E*100000_A:0xH089F*10000_A:0xH08A0*1000_A:0xH08A1*100_M:0xH08A2*10",
            )
            .unwrap();
            let mut ram = vec![0u8; 0x2000];
            ram[0x089E..0x08A4].copy_from_slice(&[0x00, 0x00, 0x40, 0x40, 0x30, 0x30]);
            assert!(!engine.evaluate_frame(&ram).active);
            ram[0x0821] = 2;
            ram[0x08A0] = 1;
            ram[0x08A1] = 4;
            ram[0x08A2] = 0;
            let out = engine.evaluate_frame(&ram);
            assert!(out.active);
            assert_eq!(out.current_score, 1400);
            ram[0x0821] = 0;
            assert_eq!(engine.evaluate_frame(&ram).triggered_score, Some(1400));
        }

        // prehisle: spaced BCD at 0x0030, 0x0032, 0x0034 (2300 -> 0x0032=2, 0x0034=0x30)
        {
            let mut engine = LeaderboardEngine::new(
                "STA:0xH0050=16::CAN:0=1::SUB:0xH0050!=16::VAL:A:b0xH0030*100000_A:b0xH0032*1000_M:b0xH0034*10",
            )
            .unwrap();
            let mut ram = vec![0u8; 0x10000];
            assert!(!engine.evaluate_frame(&ram).active);
            ram[0x0050] = 16;
            ram[0x0032] = 0x02;
            ram[0x0034] = 0x30;
            let out = engine.evaluate_frame(&ram);
            assert!(out.active);
            assert_eq!(out.current_score, 2300);
            ram[0x0050] = 4;
            assert_eq!(engine.evaluate_frame(&ram).triggered_score, Some(2300));
        }

        // slammast, wof: bcd4_sw
        for (lboard, sta_fn, sub_fn, score_off, expected) in [
            (
                "STA:0xH8140=1_0xH92DC>1::CAN:0=1::SUB:0xH8140=0::VAL:A:b0x 915C*10000_M:b0x 915E",
                (|r: &mut Vec<u8>| {
                    r[0x8140] = 1;
                    r[0x92DC] = 3;
                }) as fn(&mut Vec<u8>),
                (|r: &mut Vec<u8>| r[0x8140] = 0) as fn(&mut Vec<u8>),
                0x915Cusize,
                1700u64,
            ),
            (
                "STA:0xH7F8B=1::CAN:0=1::SUB:0xH7F8B=0::VAL:A:b0x 7F8C*10000_M:b0x 7F8E",
                (|r: &mut Vec<u8>| r[0x7F8B] = 1) as fn(&mut Vec<u8>),
                (|r: &mut Vec<u8>| r[0x7F8B] = 0) as fn(&mut Vec<u8>),
                0x7F8Cusize,
                900u64,
            ),
        ] {
            let mut engine = LeaderboardEngine::new(lboard).unwrap();
            let mut ram = vec![0u8; 0x10000];
            assert!(!engine.evaluate_frame(&ram).active);
            sta_fn(&mut ram);
            let lo_bcd = (((expected / 10) % 10) << 4) | (expected % 10);
            let hi_bcd = (((expected / 1000) % 10) << 4) | ((expected / 100) % 10);
            ram[score_off + 2] = lo_bcd as u8;
            ram[score_off + 3] = hi_bcd as u8;
            let out = engine.evaluate_frame(&ram);
            assert!(out.active);
            assert_eq!(out.current_score, expected);
            sub_fn(&mut ram);
            assert_eq!(engine.evaluate_frame(&ram).triggered_score, Some(expected));
        }
    }

    #[test]
    fn evaluates_wof_lifecycle_with_high_score_and_654f_drop() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xH7F8B=1::CAN:0=1::SUB:0xH7F8B=0::VAL:A:b0x 7F8C*10000_M:b0x 7F8E",
        )
        .unwrap();
        let mut ram = vec![0u8; 0x10000];

        // 1. Boot / Attract mode: 0x7F8B = 0
        assert!(!engine.evaluate_frame(&ram).active);

        // 2. Partida activa: 0x7F8B = 1, puntaje 42,900
        ram[0x7F8B] = 1;
        ram[0x654F] = 16;
        ram[0x7F8C] = 0x04;
        ram[0x7F8D] = 0x00;
        ram[0x7F8E] = 0x00;
        ram[0x7F8F] = 0x29;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 42_900);

        // 3. 0x654F cae a 0 durante transición/oleada: el tracker sigue activo y actualiza a 88,650
        ram[0x654F] = 0;
        ram[0x7F8C] = 0x08;
        ram[0x7F8D] = 0x00;
        ram[0x7F8E] = 0x50;
        ram[0x7F8F] = 0x86;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 88_650);
        assert_eq!(out.triggered_score, None);

        // 4. Game Over real: 0x7F8B = 0
        ram[0x7F8B] = 0;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(88_650));
    }

    #[test]
    fn evaluates_mslug_lifecycle_with_mission_complete_and_game_over() {
        let mut engine = LeaderboardEngine::new(
            "STA:0xHFDAE=2_0xH8155=1::CAN:0=1::SUB:0xHFDAE!=2::VAL:A:b0x 81B6*10000_M:b0x 81B8",
        )
        .unwrap();
        let mut ram = vec![0u8; 0x10000];

        // 1. Boot / POST (0x55 en RAM) -> no debe activar
        ram[0xFDAE] = 0x55;
        ram[0x8155] = 0x55;
        assert!(!engine.evaluate_frame(&ram).active);

        // 2. Attract / Demo mode: 0x8155=1 pero BIOS_USER_MODE (0xFDAE)=1 -> no debe activar
        ram[0xFDAE] = 1;
        ram[0x8155] = 1;
        assert!(!engine.evaluate_frame(&ram).active);

        // 3. Partida activa: 0xFDAE=2 y 0x8155=1, puntaje 31,210 (0x0003 en 0x81B6, 0x1210 en 0x81B8)
        ram[0xFDAE] = 2;
        ram[0x6F9D] = 8;
        ram[0x81B6] = 0x03;
        ram[0x81B7] = 0x00;
        ram[0x81B8] = 0x10;
        ram[0x81B9] = 0x12;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 31_210);
        assert_eq!(out.triggered_score, None);

        // 4. MISSION 1 COMPLETE: 0x6F9D cae a 0 mientras suman +27,000 de bonus -> 58,210 (sigue activo)
        ram[0x6F9D] = 0;
        ram[0x81B6] = 0x05;
        ram[0x81B7] = 0x00;
        ram[0x81B8] = 0x10;
        ram[0x81B9] = 0x82;
        let out = engine.evaluate_frame(&ram);
        assert!(out.active);
        assert_eq!(out.current_score, 58_210);
        assert_eq!(out.triggered_score, None);

        // 5. Game Over: 0xFDAE cae a 1 antes de que 0x8155=0 borre el puntaje -> dispara SUB con 58,210
        ram[0xFDAE] = 1;
        let out = engine.evaluate_frame(&ram);
        assert!(!out.active);
        assert_eq!(out.triggered_score, Some(58_210));
    }
}
