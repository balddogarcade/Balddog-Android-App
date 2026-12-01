-- 071_fix_tetrisp_boot_ram_test.sql
-- Acota STA a 0xH0C11C>=2_0xH0C11C<=3 (2 = Normal Mode, 3 = Puzzle Mode) para evitar
-- falsos positivos durante el POST / test de RAM inicial (0x55 -> 0x55555555).

UPDATE public.games
SET score_config = '{"lboard": "STA:0xH0C11C>=2_0xH0C11C<=3::CAN:0=1::SUB:0xH0C11C=0::VAL:0xX0CC98", "verified": true, "max_valid_score": 99999999}'::jsonb
WHERE slug = 'tetrisp';
