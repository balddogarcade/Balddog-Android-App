-- 070_fix_tetrisp_state_flag.sql
-- Reemplaza STA/SUB basado en 0xH0CCD4 (inestable en Puzzle Mode y siempre 0 en Normal Mode)
-- por 0xH0C11C>0 (0 en boot/attract/gameover, 2 en Normal Mode, 3 en Puzzle Mode).

UPDATE public.games
SET score_config = '{"lboard": "STA:0xH0C11C>0::CAN:0=1::SUB:0xH0C11C=0::VAL:0xX0CC98", "verified": true, "max_valid_score": 99999999}'::jsonb
WHERE slug = 'tetrisp';
