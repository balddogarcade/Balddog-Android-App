-- 068_fix_tetrisp_lboard_score.sql
-- Corrige la expresión lboard de Tetris Plus (tetrisp): 0xX0CC98 almacena la mitad del puntaje mostrado en 1P SCORE.

UPDATE public.games
SET score_config = '{"lboard": "STA:0xH0CCD4=1::CAN:0=1::SUB:0xH0CCD4=0::VAL:0xX0CC98*2", "verified": true, "max_valid_score": 99999999}'::jsonb
WHERE slug = 'tetrisp';
