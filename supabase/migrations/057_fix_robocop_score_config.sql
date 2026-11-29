-- Corrige la expresión rcheevos de RoboCop (robocop, Data East).
-- El byte 0x04A1 previamente usado caía a 0 durante transiciones en medio de la partida
-- (congelando el puntaje antes del Game Over) y también se activaba en demos del attract mode.
-- El estado maestro 0x5B39 vale 47 en attract/demos/Game Over y 5 de forma continua
-- desde Start hasta el cierre real de la partida.
UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH5B39=5::CAN:0=1::SUB:0xH5B39!=5::VAL:A:b0x 3214*10000_M:b0x 3216',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'robocop';
