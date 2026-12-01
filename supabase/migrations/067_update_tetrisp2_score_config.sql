UPDATE public.games
SET
  score_config = '{"lboard": "STA:0xH0A0FE=1::CAN:0=1::SUB:0xH0A0FE=0::VAL:0xX0A218", "verified": true, "max_valid_score": 99999999}'::jsonb,
  max_valid_score = 99999999
WHERE slug = 'tetrisp2';
