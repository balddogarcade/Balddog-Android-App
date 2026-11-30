-- Migration: Public RPC to resolve supporter usernames without exposing profiles table
CREATE OR REPLACE FUNCTION public.get_supporter_usernames(p_usernames TEXT[])
RETURNS TABLE (username TEXT)
LANGUAGE sql
SECURITY DEFINER
SET search_path = public
AS $$
  SELECT p.username
  FROM public.profiles p
  WHERE p.username = ANY(p_usernames)
    AND p.is_supporter = TRUE;
$$;

GRANT EXECUTE ON FUNCTION public.get_supporter_usernames(TEXT[]) TO anon, authenticated;
