-- 069_revert_tetrisp_x2.sql
-- Revierte el multiplicador *2 en tetrisp mientras se identifica la dirección exacta que supera 20,100 puntos.

UPDATE public.games
SET score_config = '{"lboard": "STA:0xH0CCD4=1::CAN:0=1::SUB:0xH0CCD4=0::VAL:0xX0CC98", "verified": true, "max_valid_score": 99999999}'::jsonb
WHERE slug = 'tetrisp';
