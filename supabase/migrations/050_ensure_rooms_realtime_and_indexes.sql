-- 050_ensure_rooms_realtime_and_indexes.sql
-- Ensure public.rooms is included in supabase_realtime publication for in-game
-- room lifecycle watchers (replacing 2s REST polling in GameActivity).

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_publication WHERE pubname = 'supabase_realtime') THEN
        IF NOT EXISTS (
            SELECT 1
            FROM pg_publication_tables
            WHERE pubname = 'supabase_realtime'
              AND schemaname = 'public'
              AND tablename = 'rooms'
        ) THEN
            ALTER PUBLICATION supabase_realtime ADD TABLE public.rooms;
        END IF;
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_rooms_status_private
    ON public.rooms (status, is_private)
    WHERE status = 'waiting';
