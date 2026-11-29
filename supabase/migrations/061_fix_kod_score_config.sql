-- Restore working active-game flag (0xH125A=1) for The King of Dragons (kod).
-- Verified in FBNeo RAM: 0x8F22 remains 0x00 during Stage 1 gameplay, whereas 0x125A
-- transitions from 0x00 (boot/title) to 0x01 (active gameplay).

UPDATE public.games
SET score_config = jsonb_build_object(
    'lboard', 'STA:0xH125A=1::CAN:0=1::SUB:0xH125A=0::VAL:A:b0x 12C2*10000_M:b0x 12C4',
    'max_valid_score', 99999999,
    'verified', true
)
WHERE slug = 'kod';
