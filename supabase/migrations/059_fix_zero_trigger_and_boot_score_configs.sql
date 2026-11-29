-- Fase 2: Corrige triggers en 0 al cierre y falsas activaciones en boot/demos
-- para mslug, viostorm, kod, dbz2 y uccops.

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH6F9D=8::CAN:0=1::SUB:0xH6F9D!=8::VAL:A:b0x 81B6*10000_M:b0x 81B8',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'mslug';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xHDE8E=1::CAN:0=1::SUB:0xHDE8E=0::VAL:A:b0x 0810*10000_M:b0x 0812',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'viostorm';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH8F22=1::CAN:0=1::SUB:0xH8F22=0::VAL:A:b0x 12C2*10000_M:b0x 12C4',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'kod';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH7892=1_0xH000B=1::CAN:0=1::SUB:0xH000B=0::VAL:A:b0x 62CE*10000_M:b0x 62D0',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'dbz2';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH14E3B>0_0xH1117E>0_0xH218DE=128::CAN:0=1::SUB:0xH14E3B=0_0xH1117E=0::VAL:A:b0xH14E37*1000000_A:b0xH14E36*10000_A:b0xH14E35*100_M:b0xH14E34',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'uccops';
