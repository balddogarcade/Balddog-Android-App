-- Permite al usuario autenticado eliminar a un seguidor de su propia lista de seguidores
create or replace function public.remove_follower(p_follower_id uuid)
returns boolean
language plpgsql
security definer
set search_path = public
as $$
declare
    v_uid uuid := auth.uid();
    v_deleted integer;
begin
    if v_uid is null then
        raise exception 'Not authenticated';
    end if;

    if p_follower_id is null or p_follower_id = v_uid then
        raise exception 'Invalid follower user';
    end if;

    delete from public.user_follows
    where follower_id = p_follower_id
      and following_id = v_uid;

    get diagnostics v_deleted = row_count;
    return v_deleted > 0;
end;
$$;

revoke all on function public.remove_follower(uuid) from public;
grant execute on function public.remove_follower(uuid) to authenticated;
