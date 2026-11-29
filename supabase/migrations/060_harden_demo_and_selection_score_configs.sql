-- Fase 3: Blinda STA contra activaciones en demos del attract mode
-- para ddtod, tmnt y tmnt2.

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH8753=255_0xH86C8=1::CAN:0=1::SUB:0xH86C8=0::VAL:A:b0x 8748*10000_M:b0x 874A',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'ddtod';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH00B6=1_0xH00A0=1::CAN:0=1::SUB:0xH00A0=0::VAL:b0x 0104',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'tmnt';

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH00B7=1_0xH00B0=1::CAN:0=1::SUB:0xH00B0=0::VAL:b0x 0104',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'tmnt2';
