-- Fase 1: Corrige expresiones rcheevos con parpadeos en combate o activación en demos
-- para altbeast, ghouls, ddragon2, nbbatman y snowbros.

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH0C87=1::CAN:0=1::SUB:0xH0C87=0::VAL:A:b0x 2000*10000_M:b0x 2002',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'altbeast';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH06CF=1_0xH02D4=1::CAN:0=1::SUB:0xH06CF=0::VAL:A:b0x 07F2*10000_M:b0x 07F4',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'ghouls';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH0026=1::CAN:0=1::SUB:0xH0026=0::VAL:A:b0xH03EC*100_M:b0xH03EB',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'ddragon2';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH13595=1::CAN:0=1::SUB:0xH13595=0::VAL:A:b0x 135B2*10000_M:b0x 135B4',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'nbbatman';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH0036=1_0xH15A6=0::CAN:0=1::SUB:0xH0036=0::VAL:A:b0x 1580*10000_M:b0x 1582',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'snowbros';
