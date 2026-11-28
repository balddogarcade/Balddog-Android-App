-- Habilitar Realtime para public.user_follows (notificaciones de nuevos seguidores en tiempo real)
do $$
begin
    if not exists (
        select 1
        from pg_publication_tables
        where pubname = 'supabase_realtime'
          and schemaname = 'public'
          and tablename = 'user_follows'
    ) then
        alter publication supabase_realtime add table public.user_follows;
    end if;
end $$;
