CREATE OR REPLACE FUNCTION public.get_follow_list(
  p_user_id uuid,
  p_kind text
)
RETURNS TABLE (
  user_id uuid,
  username text,
  avatar_seed text,
  country_code text
)
LANGUAGE sql
SECURITY DEFINER
SET search_path = public
AS $$
  SELECT
    p.id AS user_id,
    p.username,
    p.avatar_seed,
    p.country_code
  FROM public.user_follows f
  JOIN public.profiles p
    ON p.id = CASE
      WHEN p_kind = 'followers' THEN f.follower_id
      ELSE f.following_id
    END
  WHERE
    (p_kind = 'followers' AND f.following_id = p_user_id)
    OR
    (p_kind = 'following' AND f.follower_id = p_user_id)
  ORDER BY f.created_at DESC;
$$;

GRANT EXECUTE ON FUNCTION public.get_follow_list(uuid, text) TO authenticated, anon;
NOTIFY pgrst, 'reload schema';
